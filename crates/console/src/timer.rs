//! Monotonic timing for console tasks.

use crate::std;

/// Monotonic elapsed-time measurement for CLI tasks and
/// request instrumentation.
pub struct Timer(std::time::Instant);

impl Timer {
    /// Start measuring elapsed time.
    pub fn start() -> Self {
        Self(std::time::Instant::now())
    }

    /// Return the elapsed duration.
    pub fn elapsed(&self) -> std::time::Duration {
        self.0
            .elapsed()
    }

    /// Return the elapsed time in milliseconds.
    pub fn elapsed_millis(&self) -> u128 {
        self.elapsed()
            .as_millis()
    }
}
