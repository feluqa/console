//! Demonstrate the shared interactive components.

use ::feluqa::console::{
    CommandContext, CommandResult, Color,
    blank_line, confirm, output, paint,
    select_with_disabled, text,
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
    // Ordinary output closes the preceding sequence.
    blank_line();
    output(&paint(
        "Ready to create your product.",
        Color::Muted,
    ))?;
    let accepted = confirm("Create product?", true)?;
    output(&format!("{name}: {target}, {accepted}"))
}
