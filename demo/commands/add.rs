//! Demonstrate argument validation and numeric output.

use ::feluqa::console::{
    info, CommandContext, CommandResult,
};
use ::std::format;
use ::std::result::Result::{Err, Ok};
use ::std::string::ToString;

#[::feluqa::console::command(
    name = "add",
    description = "Add two integers.",
    usage = "demo add <left> <right>"
)]
/// Validate two integer arguments and report their sum.
fn add(
    context: &mut CommandContext<'_>,
) -> CommandResult {
    let [left, right] = context.arguments() else {
        return Err("Expected two integers: demo add <left> <right>".to_string());
    };
    let left = left
        .parse::<i64>()
        .map_err(|_| {
            "Invalid first integer".to_string()
        })?;
    let right = right
        .parse::<i64>()
        .map_err(|_| {
            "Invalid second integer".to_string()
        })?;
    let result = left
        .checked_add(right)
        .ok_or("Integer overflow")?;
    info(&format!("{left} + {right} = {result}"));
    Ok(())
}
