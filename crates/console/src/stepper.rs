//! Nested progress steps for terminal workflows.

use crate::terminal::{Color, paint};
use ::std::borrow::ToOwned;
use ::std::format;
use ::std::ops::FnOnce;
use ::std::result::Result;
use ::std::result::Result::{Err, Ok};
use ::std::string::String;
use ::std::{eprintln, println};

/// A numbered sequence of operations.
pub struct Stepper {
    total: usize,
    current: usize,
    depth: usize,
    failed: bool,
}

/// The context of a running step.
pub struct Step {
    depth: usize,
}

impl Stepper {
    /// Create a sequence with a positive step count.
    pub fn new(total: usize) -> Result<Self, String> {
        Self::at(total, 0)
    }

    /// Create a sequence at a specified nesting level.
    fn at(
        total: usize,
        depth: usize,
    ) -> Result<Self, String> {
        if total == 0 {
            return Err(
                "A stepper needs at least one step."
                    .to_owned(),
            );
        }
        Ok(Self {
            total,
            current: 0,
            depth,
            failed: false,
        })
    }

    /// Execute the next step and report its outcome.
    pub fn step<T, F>(
        &mut self,
        label: &str,
        operation: F,
    ) -> Result<T, String>
    where
        F: FnOnce(&mut Step) -> Result<T, String>,
    {
        if self.current >= self.total {
            return Err(
                "The stepper is complete.".to_owned()
            );
        }
        if self.failed {
            return Err(
                "A previous step failed.".to_owned()
            );
        }
        self.current += 1;
        let indent = "  ".repeat(self.depth);
        let index = format!(
            "[{}/{}]",
            self.current, self.total
        );
        println!(
            "{indent}{} {label}",
            paint(&index, Color::Accent)
        );
        let mut context = Step {
            depth: self.depth + 1,
        };
        match operation(&mut context) {
            Ok(value) => {
                println!(
                    "{}{} {label}",
                    "  ".repeat(context.depth),
                    paint("[OK]", Color::Green)
                );
                Ok(value)
            }
            Err(error) => {
                self.failed = true;
                eprintln!(
                    "{}{} {label}: {error}",
                    "  ".repeat(context.depth),
                    paint("[ERROR]", Color::Red)
                );
                Err(error)
            }
        }
    }

    /// Check that every declared step succeeded.
    pub fn finish(&self) -> Result<(), String> {
        if self.failed || self.current != self.total {
            return Err(
                "Not all steps completed successfully."
                    .to_owned(),
            );
        }
        Ok(())
    }
}

impl Step {
    /// Write an indented informational message.
    pub fn info(&self, message: &str) {
        println!(
            "{}{}  {message}",
            "  ".repeat(self.depth),
            paint("[i]", Color::Cyan)
        );
    }

    /// Write an indented warning to standard error.
    pub fn warning(&self, message: &str) {
        eprintln!(
            "{}{}  {message}",
            "  ".repeat(self.depth),
            paint("[!]", Color::Yellow)
        );
    }

    /// Run and validate a nested sequence of steps.
    pub fn nested<T, F>(
        &self,
        total: usize,
        operation: F,
    ) -> Result<T, String>
    where
        F: FnOnce(&mut Stepper) -> Result<T, String>,
    {
        let mut steps = Stepper::at(total, self.depth)?;
        let value = operation(&mut steps)?;
        steps.finish()?;
        Ok(value)
    }
}

#[cfg(test)]
mod tests {
    use super::Stepper;
    use ::std::borrow::ToOwned;
    use ::std::result::Result::{Err, Ok};

    /// Verify success and explicit completion.
    #[test]
    fn completes_nested_steps() {
        let mut steps = Stepper::new(1).unwrap();
        steps
            .step("Parent", |step| {
                step.nested(2, |children| {
                    children.step("One", |_| Ok(()))?;
                    children.step("Two", |_| Ok(()))?;
                    Ok(())
                })
            })
            .unwrap();
        steps
            .finish()
            .unwrap();
    }

    /// Reject incomplete or failed sequences.
    #[test]
    fn rejects_incomplete_steps() {
        let mut steps = Stepper::new(2).unwrap();
        ::std::assert!(
            steps
                .finish()
                .is_err()
        );
        ::std::assert!(
            steps
                .step("Fail", |_| Err::<(), _>(
                    "failure".to_owned()
                ))
                .is_err()
        );
        ::std::assert!(
            steps
                .finish()
                .is_err()
        );
    }
}
