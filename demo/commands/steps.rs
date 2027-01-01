//! Demonstrate nested progress with ASCII status lines.

use ::feluqa::console::{
    CommandContext, CommandResult, Stepper,
};
use ::std::result::Result::Ok;

#[::feluqa::console::command(
    name = "steps",
    description = "Show nested progress reporting."
)]
/// Run a harmless example workflow.
fn steps(_: &mut CommandContext<'_>) -> CommandResult {
    let mut steps = Stepper::new(2)?;
    steps.step("Prepare", |step| {
        step.info("Checking local requirements");
        step.nested(2, |nested| {
            nested
                .step("Check configuration", |_| {
                    Ok(())
                })?;
            nested.step("Check environment", |_| {
                Ok(())
            })?;
            Ok(())
        })
    })?;
    steps.step("Complete", |step| {
        step.info("All checks completed");
        Ok(())
    })?;
    steps.finish()
}
