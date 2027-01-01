//! Demonstrate an optional argument and alias.

use ::feluqa::console::{
    output, CommandContext, CommandResult,
};
use ::std::format;
use ::std::string::String;

#[::feluqa::console::command(
    name = "hello",
    description = "Greet a person",
    usage = "[name]",
    aliases = ["hi"],
    arguments = [("[name]", "Person to greet")],
    examples = ["Yassine"]
)]
/// Return a greeting as command data.
fn hello(
    context: &mut CommandContext<'_>,
) -> CommandResult {
    let name = context
        .arguments()
        .first()
        .map(String::as_str)
        .unwrap_or("world");
    output(&format!("Hello, {name}!"))
}
