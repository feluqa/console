//! Nested, append-only progress reporting.

use crate::error::{Error, Kind};
use crate::terminal::{Color, paint_error};
use ::std::clone::Clone;
use ::std::eprintln;
use ::std::format;
use ::std::ops::FnOnce;
use ::std::option::Option::{self, None, Some};
use ::std::result::Result;
use ::std::result::Result::{Err, Ok};
use ::std::string::String;
use ::std::time::Instant;

/// A numbered sequence of operations.
pub struct Stepper {
    total: usize,
    current: usize,
    completed: usize,
    depth: usize,
    started: Instant,
    failure: Option<Error>,
}

/// The context of a running step.
pub struct Step {
    depth: usize,
    failure: Option<Error>,
}

impl Stepper {
    /// Create a sequence with a positive step count.
    pub fn new(total: usize) -> Result<Self, Error> {
        Self::at(total, 0)
    }

    /// Initialize a sequence at a nesting level.
    fn at(
        total: usize,
        depth: usize,
    ) -> Result<Self, Error> {
        if total == 0 {
            return Err(Error::usage(
                "A stepper needs at least one step.",
            ));
        }
        Ok(Self {
            total,
            current: 0,
            completed: 0,
            depth,
            started: Instant::now(),
            failure: None,
        })
    }

    /// Execute the next step and report the outcome.
    pub fn step<T, F>(
        &mut self,
        label: &str,
        operation: F,
    ) -> Result<T, Error>
    where
        F: FnOnce(&mut Step) -> Result<T, Error>,
    {
        if let Some(error) = &self.failure {
            return Err(error.clone());
        }
        if self.current >= self.total {
            return Err(Error::usage(
                "The stepper is complete.",
            ));
        }
        if self.depth == 0 && self.current != 0 {
            eprintln!();
        }
        self.current += 1;
        let indent = "  ".repeat(self.depth);
        let index = format!(
            "[{}/{}]",
            self.current, self.total
        );
        eprintln!(
            "{indent}{} {label}",
            paint_error(&index, Color::Accent)
        );
        let started = Instant::now();
        let mut context = Step {
            depth: self.depth + 1,
            failure: None,
        };
        let outcome = operation(&mut context);
        // A swallowed nested failure still fails its parent.
        let outcome = match context.failure {
            Some(error) => Err(error),
            None => outcome,
        };
        let elapsed = if self.depth == 0 {
            format!(
                " ({:.1}s)",
                started
                    .elapsed()
                    .as_secs_f64()
            )
        } else {
            String::new()
        };
        match outcome {
            Ok(value) => {
                self.completed += 1;
                eprintln!(
                    "{indent}{} {}/{} {label}{elapsed}",
                    paint_error("[OK]", Color::Green),
                    self.current,
                    self.total
                );
                Ok(value)
            }
            Err(error) => {
                let (mark, color) = if error.kind()
                    == Kind::Cancelled
                {
                    ("[--]", Color::Yellow)
                } else {
                    ("[X]", Color::Red)
                };
                eprintln!(
                    "{indent}{}{}{}/{} {label}{elapsed}",
                    paint_error(mark, color),
                    " ".repeat(
                        5usize
                            .saturating_sub(mark.len())
                    ),
                    self.current,
                    self.total
                );
                let error = error.enclosing(label);
                let error = if self.depth == 0
                    && self.total >= 2
                {
                    let failed = if error.kind()
                        == Kind::Cancelled
                    {
                        "cancelled"
                    } else {
                        "failed"
                    };
                    error.summary(format!("{} completed, 1 {failed}, {} not run ({:.1}s)", self.completed, self.total - self.current, self.started.elapsed().as_secs_f64()))
                } else {
                    error
                };
                self.failure = Some(error.clone());
                Err(error)
            }
        }
    }

    /// Validate the sequence and summarize root success.
    pub fn finish(&self) -> Result<(), Error> {
        if let Some(error) = &self.failure {
            return Err(error.clone());
        }
        if self.completed != self.total {
            return Err(Error::failure(
                "Not all steps completed successfully.",
            ));
        }
        if self.depth == 0 && self.total >= 2 {
            eprintln!(
                "\n{} {} of {} steps completed ({:.1}s)",
                paint_error("[OK]", Color::Green),
                self.completed,
                self.total,
                self.started
                    .elapsed()
                    .as_secs_f64()
            );
        }
        Ok(())
    }
}

impl Step {
    /// Write an indented informational message.
    pub fn info(&self, message: &str) {
        eprintln!(
            "{}{}  {message}",
            "  ".repeat(self.depth),
            paint_error("[i]", Color::Cyan)
        );
    }
    /// Write an indented warning.
    pub fn warning(&self, message: &str) {
        eprintln!(
            "{}{}  {message}",
            "  ".repeat(self.depth),
            paint_error("[!]", Color::Yellow)
        );
    }
    /// Run and validate an enclosed step sequence.
    pub fn nested<T, F>(
        &mut self,
        total: usize,
        operation: F,
    ) -> Result<T, Error>
    where
        F: FnOnce(&mut Stepper) -> Result<T, Error>,
    {
        if let Some(error) = &self.failure {
            return Err(error.clone());
        }
        let outcome = (|| {
            let mut steps =
                Stepper::at(total, self.depth)?;
            match operation(&mut steps) {
                Ok(value) => {
                    steps.finish()?;
                    Ok(value)
                }
                Err(error) => Err(error),
            }
        })();
        if let Err(error) = &outcome {
            self.failure = Some(error.clone());
        }
        outcome
    }
}

#[cfg(test)]
mod tests {
    use super::Stepper;
    use crate::error::{Error, Kind};
    use ::std::result::Result::{Err, Ok};

    /// A complete nested sequence succeeds.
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
    /// A discarded child failure cannot produce OK.
    #[test]
    fn rejects_swallowed_failure() {
        let mut steps = Stepper::new(2).unwrap();
        let outcome = steps.step("Parent", |step| {
            let _ = step.nested(1, |child| {
                child.step("Fail", |_| {
                    Err::<(), _>(Error::failure(
                        "failure",
                    ))
                })
            });
            Ok(())
        });
        ::std::assert!(outcome.is_err());
        ::std::assert!(
            steps
                .finish()
                .is_err()
        );
    }
    /// Cooperative cancellation propagates to parents.
    #[test]
    fn propagates_cancelled() {
        let mut steps = Stepper::new(1).unwrap();
        let outcome = steps.step("Parent", |step| {
            step.nested(1, |child| {
                child.step("Confirm", |_| {
                    Err::<(), _>(Error::cancelled(
                        "Cancelled",
                    ))
                })
            })
        });
        ::std::assert_eq!(
            outcome
                .unwrap_err()
                .kind(),
            Kind::Cancelled
        );
    }
}
