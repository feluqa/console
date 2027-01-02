//! Console initialization and command dispatch.

use crate::{
    CommandContext, CommandDescriptor, CommandRegistry,
    CommandResult, ConsoleHostDescriptor, Error,
    ParsedCommand, Profile, Profiles, RegistryError,
    inventory, parse_in_context, terminal,
};
use crate::{alloc, std};
use ::alloc::string::{String, ToString};
use ::alloc::vec::Vec;
use ::core::any::Any;
use ::core::clone::Clone;
use ::core::convert::From;
use ::core::iter::{IntoIterator, Iterator};
use ::core::matches;
use ::core::option::Option::{self, None, Some};
use ::core::result::Result::{self, Err, Ok};

/// Batteries-included runner for a product's declared
/// console profiles.
///
/// Products keep host initialization and exit-status
/// policy in their own code, while this runner owns
/// argument conversion, profile selection, discovery,
/// generated help and command dispatch. Lower-level
/// functions remain public for products that need to
/// customize those steps.
pub struct MakeConsole {
    profiles: &'static [Profile],
}

impl MakeConsole {
    /// Configure the console from the product's profile
    /// declarations.
    pub const fn new(
        profiles: &'static [Profile],
    ) -> Self {
        Self { profiles }
    }

    /// Run this console from the current process
    /// arguments and executable name. The selected
    /// profile's host factory is resolved from the
    /// linked registry.
    pub fn run(&self) -> std::process::ExitCode {
        use std::ffi::OsString;
        use std::iter::Iterator;
        let mut arguments = std::env::args_os();
        let binary_name = arguments
            .next()
            .and_then(|path| {
                std::path::PathBuf::from(path)
                    .file_name()
                    .map(OsString::from)
            })
            .and_then(|name| {
                name.into_string()
                    .ok()
            })
            .unwrap_or_else(|| String::from("feluqa"));
        self.run_registered(&binary_name, arguments)
    }

    /// Run an explicitly named executable profile using
    /// linked host factories.
    pub fn run_registered<I>(
        &self,
        binary_name: &str,
        arguments: I,
    ) -> std::process::ExitCode
    where
        I: IntoIterator<Item = std::ffi::OsString>,
    {
        use std::ffi::OsString;
        use std::process::ExitCode;
        let arguments = match arguments
            .into_iter()
            .map(|argument: OsString| {
                argument.into_string().map_err(|_| {
                    String::from(
                        "command arguments must be valid UTF-8",
                    )
                })
            })
            .collect::<Result<Vec<String>, String>>()
        {
            Ok(arguments) => arguments,
            Err(error) => {
                terminal::error(&error);
                return ExitCode::from(2);
            }
        };
        let Launch {
            requested,
            interactive: interactive_requested,
            mode,
            words,
        } = match selected_profile(&arguments) {
            Ok(selected) => selected,
            Err(error) => {
                terminal::error(&error);
                return ExitCode::from(2);
            }
        };
        let _mode = terminal::use_mode(mode);
        let profiles =
            match Profiles::new(self.profiles) {
                Ok(profiles) => profiles,
                Err(error) => {
                    terminal::error(&alloc::format!(
                        "{error}"
                    ));
                    return ExitCode::FAILURE;
                }
            };
        let profile = match profiles.select(
            requested.as_deref(),
            Some(binary_name),
        ) {
            Ok(profile) => profile,
            Err(error) => {
                terminal::error(&alloc::format!(
                    "{error}"
                ));
                return ExitCode::from(2);
            }
        };
        let host_factory = inventory::iter::<
            ConsoleHostDescriptor,
        >()
        .find(|provider| {
            (provider.supports_profile)(profile.id)
        });
        let current = match std::env::current_dir() {
            Ok(directory) => directory,
            Err(error) => {
                terminal::error(&std::format!(
                    "could not read current directory: {error}"
                ));
                return ExitCode::FAILURE;
            }
        };
        let mut host: std::boxed::Box<dyn Any> =
            match host_factory {
                Some(provider) => {
                    match (provider.create)(&current) {
                        Ok(host) => host,
                        Err(error) => {
                            terminal::error(&error);
                            return ExitCode::FAILURE;
                        }
                    }
                }
                None => std::boxed::Box::new(()),
            };
        let active_context = host_factory
            .map(|provider| {
                (provider.command_context)(&*host)
            })
            .unwrap_or("outside");
        let notice =
            host_factory.and_then(|provider| {
                (provider.context_notice)(
                    &*host, profile.id,
                )
            });
        match dispatch(
            profile,
            interactive_requested,
            words,
            &mut *host,
            active_context,
            notice,
            false,
        ) {
            Ok(()) => host_factory
                .map(|provider| {
                    (provider.exit_code)(&*host)
                })
                .unwrap_or(ExitCode::SUCCESS),
            Err(error) => finish_console_error(&error),
        }
    }
}

/// Report a command failure and return its exit code.
fn finish_console_error(
    error: &Error,
) -> std::process::ExitCode {
    error.finish()
}

/// Resolve commands and handle help before dispatch.
fn dispatch(
    profile: &Profile,
    interactive_requested: bool,
    arguments: &[String],
    host: &mut dyn Any,
    command_context: &str,
    notice: Option<&'static str>,
    from_welcome: bool,
) -> CommandResult {
    let registry = CommandRegistry::discover()
        .map_err(|e| Error::failure(e.to_string()))?;
    if arguments.is_empty()
        && terminal::mode() == terminal::Mode::Agent
    {
        return match registry
            .print_agent_help(profile, command_context)
        {
            Ok(())
            | Err(RegistryError::OutputClosed) => {
                Ok(())
            }
            Err(error) => {
                Err(Error::failure(error.to_string()))
            }
        };
    }
    if arguments.is_empty()
        && !interactive_requested
        && terminal::interactive()
        && ::std::io::IsTerminal::is_terminal(
            &::std::io::stdout(),
        )
        && let Some(welcome) = &profile.welcome
    {
        if std::env::var("TERM")
            .is_ok_and(|term| term == "dumb")
        {
            return Err(Error::usage(
                "Interactive terminal required.",
            ));
        }
        let _screen = terminal::screen::open(welcome)?;
        loop {
            let words = welcome.choose(
                &registry,
                profile.id,
                command_context,
            )?;
            match dispatch(
                profile,
                false,
                &words,
                host,
                command_context,
                notice,
                true,
            ) {
                Ok(()) => {}
                Err(error)
                    if error.returns_to_menu() =>
                {
                    continue;
                }
                Err(error) => return Err(error),
            }
            if !terminal::screen::complete()? {
                return Ok(());
            }
        }
    }
    if interactive_requested && !terminal::interactive()
    {
        return Err(Error::usage(
            "Interactive terminal required.",
        )
        .hint("Pass command arguments explicitly."));
    }
    let help_at = arguments
        .iter()
        .take_while(|word| word.as_str() != "--")
        .position(|word| {
            matches!(word.as_str(), "--help" | "-h")
        });
    let explicit_help = arguments
        .first()
        .is_some_and(|word| word == "help")
        || help_at.is_some();
    if explicit_help
        || (arguments.is_empty()
            && !interactive_requested)
    {
        let topic = if arguments
            .first()
            .is_some_and(|word| word == "help")
        {
            arguments[1..]
                .iter()
                .filter(|word| word.as_str() != "--all")
                .map(String::as_str)
                .collect::<Vec<_>>()
                .join(" ")
        } else if let Some(index) = help_at {
            arguments[..index]
                .iter()
                .map(String::as_str)
                .collect::<Vec<_>>()
                .join(" ")
        } else {
            String::new()
        };
        let topic = if topic.is_empty() {
            None
        } else {
            Some(topic.as_str())
        };
        if arguments.is_empty()
            && !terminal::interactive()
        {
            registry
                .write_help(
                    &mut std::io::stderr().lock(),
                    profile,
                    None,
                    false,
                    command_context,
                )
                .map_err(|e| {
                    Error::failure(e.to_string())
                })?;
            return Err(Error::usage(""));
        }
        registry
            .print_profile_help(
                profile,
                topic,
                arguments
                    .iter()
                    .any(|word| word == "--all"),
                command_context,
                notice,
            )
            .map_err(|error| match error {
                RegistryError::UnknownCommand(
                    query,
                ) => unknown_command(
                    &registry,
                    profile,
                    command_context,
                    &query,
                ),
                other => {
                    Error::failure(other.to_string())
                }
            })?;
        return Ok(());
    }
    print_startup_notice(notice);
    let parsed = if interactive_requested
        && arguments.is_empty()
    {
        let commands = registry.commands_in_context(
            profile.id,
            false,
            command_context,
        );
        let selected = choose_command(
            &commands,
            "Select a command:",
        )?;
        ParsedCommand {
            descriptor: commands[selected],
            arguments,
        }
    } else {
        match parse_in_context(
            &registry,
            profile.id,
            arguments,
            command_context,
        ) {
            Ok(parsed) => parsed,
            Err(RegistryError::UnknownCommand(_)) => {
                let query = arguments.join(" ");
                return Err(unknown_command(
                    &registry,
                    profile,
                    command_context,
                    &query,
                ));
            }
            Err(error) => {
                return Err(Error::usage(
                    error.to_string(),
                ));
            }
        }
    };
    let forwarded: Vec<String> =
        if let Some(separator) = parsed
            .arguments
            .iter()
            .position(|word| word == "--")
        {
            parsed.arguments[..separator]
                .iter()
                .chain(
                    parsed.arguments[separator + 1..]
                        .iter(),
                )
                .cloned()
                .collect()
        } else {
            parsed
                .arguments
                .to_vec()
        };
    let mut context =
        CommandContext::new_in_context_with_notice(
            profile.id,
            command_context,
            notice,
            &forwarded,
            host,
        );
    context.from_welcome = from_welcome;
    context.validate_requirements(parsed.descriptor)?;
    terminal::screen::command(|| {
        (parsed
            .descriptor
            .handler)(&mut context)
    })
}

/// Prepare a usage diagnostic with nearby commands.
fn unknown_command(
    registry: &CommandRegistry,
    profile: &Profile,
    context: &str,
    query: &str,
) -> Error {
    let candidates = registry
        .suggestions(profile.id, context, query);
    let advice = if candidates.is_empty() {
        alloc::format!(
            "Run {} help to list commands.",
            profile.binary_name
        )
    } else {
        alloc::format!(
            "Did you mean {}? Run {} help to list commands.",
            candidates.join(", "),
            profile.binary_name
        )
    };
    Error::usage(alloc::format!(
        "Unknown command \"{query}\""
    ))
    .hint(advice)
}

/// Display the notice associated with the active
/// context.
fn print_startup_notice(notice: Option<&str>) {
    if let Some(notice) = notice {
        terminal::info(notice);
    }
}

/// Select a command through the interactive menu.
fn choose_command(
    commands: &[&'static CommandDescriptor],
    prompt: &str,
) -> Result<usize, Error> {
    if commands.is_empty() {
        return Err(Error::usage(
            "No commands are available in this context.",
        ));
    }
    let labels = commands
        .iter()
        .map(|command| {
            alloc::format!(
                "{} - {}",
                command.name,
                command.description
            )
        })
        .collect::<Vec<String>>();
    let options = labels
        .iter()
        .map(String::as_str)
        .collect::<Vec<_>>();
    terminal::input(terminal::Select {
        label: prompt,
        options: &options,
        disabled: &[],
        default: 0,
        hint: None,
    })
}

/// Parsed global launch options, separate from commands.
struct Launch<'a> {
    requested: Option<String>,
    interactive: bool,
    mode: terminal::Mode,
    words: &'a [String],
}

/// Extract the requested profile from process
/// arguments.
fn selected_profile(
    arguments: &[String],
) -> Result<Launch<'_>, String> {
    let mut index = 0;
    let mut selected = None;
    let mut interactive = false;
    let mut mode = terminal::Mode::Human;
    while let Some(argument) = arguments.get(index) {
        if let Some(value) =
            argument.strip_prefix("--profile=")
        {
            if value.is_empty() {
                return Err(String::from(
                    "`--profile=` needs a profile name",
                ));
            }
            selected = Some(value.to_string());
            index += 1;
        } else if argument == "--profile" {
            let value =
                arguments.get(index + 1).ok_or_else(|| {
                    String::from(
                        "`--profile` needs a profile name",
                    )
                })?;
            selected = Some(value.clone());
            index += 2;
        } else if argument == "--agent" {
            mode = terminal::Mode::Agent;
            index += 1;
        } else if argument == "--human" {
            mode = terminal::Mode::Human;
            index += 1;
        } else if matches!(
            argument.as_str(),
            "-i" | "--interactive"
        ) {
            interactive = true;
            index += 1;
        } else {
            break;
        }
    }
    Ok(Launch {
        requested: selected,
        interactive,
        mode,
        words: &arguments[index..],
    })
}
