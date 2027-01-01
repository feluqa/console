#![no_implicit_prelude]
#![deny(unused_must_use)]
#![deny(missing_docs)]
#![deny(unsafe_code)]

//! Integration tests for command discovery and
//! dispatch.

use ::std::borrow::ToOwned;
use ::std::string::String;
use ::std::{assert, assert_eq};
extern crate core;
extern crate feluqa_console as console;
extern crate std;
use console::{
    CommandContext, CommandRegistry, CommandResult,
    parse_in_context,
};

mod __feluqa_command_4_demo_greet {
    use super::{CommandContext, CommandResult};
    use ::std::result::Result::Ok;

    #[::console::command(
        name = "greet",
        description = "Greet a person.",
        aliases = ["hello"],
        context = "any"
    )]
    /// Append the greeting argument to the test host.
    fn greet(
        context: &mut CommandContext<'_>,
    ) -> CommandResult {
        use ::std::clone::Clone;
        use ::std::string::String;
        let name = context.arguments()[0].clone();
        context
            .host::<String>()
            .unwrap()
            .push_str(&name);
        Ok(())
    }
}

mod __feluqa_command_4_demo_hidden {
    use super::{CommandContext, CommandResult};
    use ::std::result::Result::Ok;

    #[::console::command(
        name = "internal",
        description = "Internal command.",
        hidden = true,
        context = "workspace"
    )]
    /// Register a hidden command for context tests.
    fn internal(
        _: &mut CommandContext<'_>,
    ) -> CommandResult {
        Ok(())
    }
}

#[test]
/// Verify alias resolution and handler dispatch.
fn registers_and_dispatches_alias() {
    let registry = CommandRegistry::discover().unwrap();
    let arguments =
        ["hello".to_owned(), "world".to_owned()];
    let parsed = parse_in_context(
        &registry, "demo", &arguments, "any",
    )
    .unwrap();
    let mut output = String::new();
    let mut context = CommandContext::new(
        "demo",
        parsed.arguments,
        &mut output,
    );
    (parsed
        .descriptor
        .handler)(&mut context)
    .unwrap();
    assert_eq!(output, "world");
}

#[test]
/// Verify profile, visibility and context filtering.
fn context_and_hidden_commands_are_respected() {
    let registry = CommandRegistry::discover().unwrap();
    assert_eq!(
        registry
            .commands("demo", false)
            .len(),
        1
    );
    assert_eq!(
        registry
            .commands("demo", true)
            .len(),
        2
    );
    assert!(
        registry
            .resolve_in_context(
                "demo", "internal", "any"
            )
            .is_err()
    );
    assert!(
        registry
            .resolve_in_context(
                "demo",
                "internal",
                "workspace"
            )
            .is_ok()
    );
    assert!(
        registry
            .commands("different", true)
            .is_empty()
    );
}
