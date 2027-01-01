//! Demonstrate a greeting with an optional argument and
//! alias.

use ::feluqa::console::{
    success, CommandContext, CommandResult,
};
use ::std::format;
use ::std::result::Result::Ok;
use ::std::string::String;

#[::feluqa::console::command(
    name = "hello",
    description = "Greet a person.",
    usage = "demo hello [name]",
    aliases = ["hi"]
)]
/// Report a greeting for the supplied name.
fn hello(
    context: &mut CommandContext<'_>,
) -> CommandResult {
    let name = context
        .arguments()
        .first()
        .map(String::as_str)
        .unwrap_or("world");
    success(&format!("Hello, {name}!"));
    Ok(())
}
