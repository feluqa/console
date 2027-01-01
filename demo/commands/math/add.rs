//! Demonstrate argument validation and numeric output.

use ::feluqa::console::{
    output, CommandContext, CommandResult, Error,
};
use ::std::format;
use ::std::result::Result::Err;

#[::feluqa::console::command(
    name = "add",
    description = "Add two integers",
    usage = "<left> <right>",
    arguments = [("<left>", "First integer"), ("<right>", "Second integer")],
    examples = ["1 2", "-3 10"]
)]
/// Validate two integers and return their sum.
fn add(
    context: &mut CommandContext<'_>,
) -> CommandResult {
    let [left, right] = context.arguments() else {
        return Err(Error::usage(
            "Expected two integers",
        )
        .hint("Run demo help add"));
    };
    let left = left
        .parse::<i64>()
        .map_err(|_| {
            Error::usage("Invalid first integer")
        })?;
    let right = right
        .parse::<i64>()
        .map_err(|_| {
            Error::usage("Invalid second integer")
        })?;
    let result = left
        .checked_add(right)
        .ok_or_else(|| {
            Error::failure("Integer overflow")
        })?;
    output(&format!("{left} + {right} = {result}"))
}
