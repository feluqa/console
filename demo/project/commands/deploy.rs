use ::feluqa::console::{CommandContext, CommandResult};

#[::feluqa::console::command(
    name = "deploy",
    description = "Build and start selected local applications.",
    usage = "project deploy [application-id ... | --all]"
)]
fn deploy(context: &mut CommandContext<'_>) -> CommandResult {
    crate::project::run("deploy", context)
}
