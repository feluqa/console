use ::feluqa::console::{CommandContext, CommandResult};

#[::feluqa::console::command(
    name = "list",
    description = "List application IDs, ports and status.",
    usage = "project list"
)]
fn list(context: &mut CommandContext<'_>) -> CommandResult {
    crate::project::run("list", context)
}
