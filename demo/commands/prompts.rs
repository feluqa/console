//! Demonstrate the shared interactive components.

use ::feluqa::console::{
    confirm, output, select_with_disabled, text,
    CommandContext, CommandResult,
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
    let targets = ["Web", "CLI"];
    let target = targets[select_with_disabled(
        "Product target",
        &targets,
        &["Desktop (coming soon)"],
        0,
    )?];
    let accepted = confirm("Create product?", true)?;
    output(&format!("{name}: {target}, {accepted}"))
}
