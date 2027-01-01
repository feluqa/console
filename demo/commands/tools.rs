//! Demonstrate a command-scoped Git requirement.

use ::feluqa::console::{
    CommandContext, CommandResult,
};

#[::feluqa::console::command(
    name = "tools",
    description = "Run git status",
    aliases = ["tool"],
    require_bin = ["git"]
)]
/// Run Git in the current project.
fn tools(
    context: &mut CommandContext<'_>,
) -> CommandResult {
    // Console checks Git and runs it directly.
    context.run_command("git -h")
}
