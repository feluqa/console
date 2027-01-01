//! Demonstrate the shared interactive components.

use ::feluqa::console::{
    confirm, output, select, text, CommandContext,
    CommandResult,
};
use ::std::format;
use ::std::option::Option::{None, Some};

#[::feluqa::console::command(
    name = "prompts",
    description = "Try input, select and confirmation"
)]
/// Demonstrate all three interactive prompt components.
fn prompts(
    _: &mut CommandContext<'_>,
) -> CommandResult {
    let name = text(
        "Product name",
        Some("example"),
        None,
        true,
    )?;
    let targets = ["Web", "CLI", "Desktop"];
    let target =
        targets[select("Product target", &targets, 0)?];
    let accepted = confirm("Create product?", true)?;
    output(&format!("{name}: {target}, {accepted}"))
}
