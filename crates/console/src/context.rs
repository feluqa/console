//! Command metadata, state and execution helpers.

use crate::{
    Error, executable, inventory, shlex, terminal,
};
use crate::{alloc, core, std};
use ::alloc::string::{String, ToString};
use ::alloc::vec::Vec;
use ::core::any::Any;
use ::core::clone::Clone;
use ::core::cmp::Ord;
use ::core::convert::From;
use ::core::fmt;
use ::core::iter::{IntoIterator, Iterator};
use ::core::matches;
use ::core::option::Option::{self, None, Some};
use ::core::result::Result::{self, Err, Ok};
use ::core::{write, writeln};

/// Result returned by a command handler.
pub type CommandResult = Result<(), Error>;

/// Arguments passed to a compiled console command.
pub struct CommandContext<'a> {
    profile: &'a str,
    command_context: &'a str,
    context_notice: Option<&'static str>,
    arguments: &'a [String],
    host: &'a mut dyn Any,
    executables:
        Vec<(&'static str, std::path::PathBuf)>,
}

impl<'a> CommandContext<'a> {
    /// Create a context for a product-specific command
    /// host.
    pub fn new(
        profile: &'a str,
        arguments: &'a [String],
        host: &'a mut dyn Any,
    ) -> Self {
        Self::new_in_context(
            profile, "any", arguments, host,
        )
    }

    /// Create a command context with the product's
    /// detected execution context.
    pub fn new_in_context(
        profile: &'a str,
        command_context: &'a str,
        arguments: &'a [String],
        host: &'a mut dyn Any,
    ) -> Self {
        Self::new_in_context_with_notice(
            profile,
            command_context,
            None,
            arguments,
            host,
        )
    }

    /// Create a command context with product-defined
    /// context information.
    pub fn new_in_context_with_notice(
        profile: &'a str,
        command_context: &'a str,
        context_notice: Option<&'static str>,
        arguments: &'a [String],
        host: &'a mut dyn Any,
    ) -> Self {
        Self {
            profile,
            command_context,
            context_notice,
            arguments,
            host,
            executables: Vec::new(),
        }
    }

    /// Selected console profile.
    pub fn profile(&self) -> &str {
        self.profile
    }

    /// Product-defined context label, such as `global`,
    /// `workspace` or `app`.
    pub fn command_context(&self) -> &str {
        self.command_context
    }

    /// Product-defined notice for this profile and
    /// context, when configured.
    pub fn context_notice(
        &self,
    ) -> Option<&'static str> {
        self.context_notice
    }

    /// Positional arguments and options after the
    /// command path.
    pub fn arguments(&self) -> &[String] {
        self.arguments
    }

    /// Read a required positional argument or prompt
    /// for it in an interactive terminal.
    pub fn argument_or_prompt(
        &self,
        index: usize,
        label: &str,
        placeholder: Option<&str>,
        usage: &str,
    ) -> Result<String, Error> {
        if let Some(value) = self
            .arguments
            .get(index)
        {
            return Ok(value.clone());
        }
        if terminal::interactive() {
            terminal::warning(&alloc::format!(
                "Missing {label}. Enter it now, or rerun the command with the value provided."
            ));
            terminal::text(
                label,
                placeholder,
                None,
                true,
            )
        } else {
            Err(Error::usage(usage))
        }
    }

    /// Locate a binary required by this command.
    fn locate_binary(
        &self,
        name: &str,
    ) -> Result<&std::path::Path, Error> {
        // Return the path validated before dispatch.
        // An undeclared name is a command usage error.
        self.executables
            .iter()
            .find(|(key, _)| *key == name)
            .map(|(_, path)| path.as_path())
            .ok_or_else(|| Error::usage(alloc::format!(
                "Binary '{name}' is not declared in require_bin"
            )))
    }

    /// Run a declared binary with a quoted command string.
    /// No shell, expansion or pipeline is involved.
    /// Use `run_binary` for dynamic arguments.
    pub fn run_command(
        &self,
        command: &str,
    ) -> CommandResult {
        let words =
            shlex::split(command).ok_or_else(|| {
                Error::usage("Invalid command quoting")
            })?;
        let Some((binary, arguments)) =
            words.split_first()
        else {
            return Err(Error::usage("Empty command"));
        };
        self.run_binary(binary, arguments)
    }

    /// Execute a declared binary with separate arguments.
    /// Preserve child streams and report a failed exit.
    pub fn run_binary<
        S: core::convert::AsRef<std::ffi::OsStr>,
    >(
        &self,
        binary: &str,
        arguments: &[S],
    ) -> CommandResult {
        let status = std::process::Command::new(
            self.locate_binary(binary)?,
        )
        .args(arguments)
        .status()
        .map_err(|error| {
            Error::failure(alloc::format!(
                "Could not run {binary}: {error}"
            ))
        })?;
        if status.success() {
            Ok(())
        } else {
            Err(Error::failure(alloc::format!(
                "{binary} exited with {status}"
            )))
        }
    }

    /// Validate external requirements before dispatch.
    pub(crate) fn validate_requirements(
        &mut self,
        descriptor: &CommandDescriptor,
    ) -> CommandResult {
        self.executables = executable::check(
            descriptor.name,
            descriptor.require_bin,
        )?;
        Ok(())
    }

    /// Access product-specific state installed by the
    /// host application.
    pub fn host<T: Any>(&mut self) -> Option<&mut T> {
        self.host
            .downcast_mut::<T>()
    }
}

/// Metadata and handler registered by
/// `#[feluqa_console::command]`.
pub struct CommandDescriptor {
    /// Canonical command path, with spaces between
    /// family words.
    pub name: &'static str,
    /// Short help description.
    pub description: &'static str,
    /// Optional complete usage string.
    pub usage: Option<&'static str>,
    /// Alternate command paths.
    pub aliases: &'static [&'static str],
    /// Argument names and help descriptions.
    pub arguments:
        &'static [(&'static str, &'static str)],
    /// Options and their help descriptions.
    pub options:
        &'static [(&'static str, &'static str)],
    /// Example argument strings.
    pub examples: &'static [&'static str],
    /// External executables required at dispatch time.
    pub require_bin: &'static [&'static str],
    /// Compiled module path, which identifies the
    /// owning profile directory.
    pub module_path: &'static str,
    /// Product-defined execution context label, such as
    /// `global`, `workspace`, or `app`.
    pub context: &'static str,
    /// Omit this command from ordinary help while
    /// keeping it callable.
    pub hidden: bool,
    /// Compiled command implementation.
    pub handler: for<'a> fn(
        &mut CommandContext<'a>,
    ) -> CommandResult,
}

inventory::collect!(CommandDescriptor);
