use ::feluqa::console::{CommandContext, CommandResult};

#[::feluqa::console::command(
    name = "status",
    description = "Show the state of local applications.",
    usage = "project status"
)]
fn status(context: &mut CommandContext<'_>) -> CommandResult {
    crate::project::run("status", context)
}
