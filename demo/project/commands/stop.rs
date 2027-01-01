use ::feluqa::console::{CommandContext, CommandResult};

#[::feluqa::console::command(
    name = "stop",
    description = "Stop running local applications.",
    usage = "project stop [application-id ... | --all]"
)]
fn stop(context: &mut CommandContext<'_>) -> CommandResult {
    crate::project::run("stop", context)
}
