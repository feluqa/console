use ::feluqa::console::{CommandContext, CommandResult};

#[::feluqa::console::command(
    name = "build",
    description = "Build selected applications sequentially.",
    usage = "project build [application-id ... | --all]"
)]
fn build(context: &mut CommandContext<'_>) -> CommandResult {
    crate::project::run("build", context)
}
