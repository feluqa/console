//! Demonstrate nested progress and failure outcomes.

use ::feluqa::console::{
    CommandContext, CommandResult, Error, Stepper,
};
use ::std::iter::Iterator;
use ::std::result::Result::{Err, Ok};

#[::feluqa::console::command(
    name = "steps",
    description = "Show nested progress reporting",
    usage = "[--fail] [--cancel]",
    options = [
        ("[--fail]", "Demonstrate failure"),
        ("[--cancel]", "Demonstrate cancellation")
    ]
)]
/// Run a harmless, deterministic example workflow.
fn steps(
    context: &mut CommandContext<'_>,
) -> CommandResult {
    let fail = context
        .arguments()
        .iter()
        .any(|arg| arg == "--fail");
    let cancel = context
        .arguments()
        .iter()
        .any(|arg| arg == "--cancel");
    let mut steps = Stepper::new(2)?;
    steps.step("Prepare", |step| {
        step.info("Checking local requirements");
        step.nested(2, |nested| {
            nested.step("Check configuration", |_| {
                Ok(())
            })?;
            nested.step("Check environment", |_| {
                if fail {
                    let error = Error::failure(
                        "Required tool was not found",
                    );
                    return Err(error.hint(
                        "Install the required tool and retry.",
                    ));
                }
                if cancel {
                    return Err(Error::cancelled("Cancelled"));
                }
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
