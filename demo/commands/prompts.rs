//! Demonstrate the shared interactive components.

use ::feluqa::console::{
    Color, CommandContext, CommandResult, Confirm,
    Select, TextInput, blank_line, input, output, paint,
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
    let name = input(TextInput {
        label: "Product name",
        placeholder: Some("example"),
        default: None,
        required: true,
        hint: Some("Choose a unique product name."),
    })?;
    let targets = ["Web", "CLI"];
    let target = targets[input(Select {
        label: "Product target",
        options: &targets,
        disabled: &["Desktop (coming soon)"],
        default: 0,
        hint: Some("Choose the product platform."),
    })?];
    // Ordinary output closes the preceding sequence.
    blank_line();
    output(&paint(
        "Ready to create your product.",
        Color::Muted,
    ))?;
    let accepted = input(Confirm {
        label: "Create product?",
        default: true,
        hint: None,
    })?;
    output(&format!("{name}: {target}, {accepted}"))
}
