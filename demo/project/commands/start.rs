use ::feluqa::console::{CommandContext, CommandResult};

#[::feluqa::console::command(
    name = "start",
    description = "Start the last compiled local applications.",
    usage = "project start [application-id ... | --all]"
)]
fn start(context: &mut CommandContext<'_>) -> CommandResult {
    crate::project::run("start", context)
}
