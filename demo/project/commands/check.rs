use ::feluqa::console::{CommandContext, CommandResult};

#[::feluqa::console::command(
    name = "check",
    description = "Check selected applications with locked dependencies.",
    usage = "project check [application-id ... | --all]"
)]
fn check(context: &mut CommandContext<'_>) -> CommandResult {
    crate::project::run("check", context)
}
