use ::feluqa::console::{CommandContext, CommandResult};

#[::feluqa::console::command(
    name = "update",
    description = "Update the selected projects to the latest Feluqa revision.",
    usage = "project update [application-id ... | --all]"
)]
fn update(context: &mut CommandContext<'_>) -> CommandResult {
    crate::project::run("update", context)
}
