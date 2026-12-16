//! Runtime shell: main loop, mode FSM, frame pacing.

#![forbid(unsafe_code)]

use anyhow::Result;

/// Top-level application shell.
///
/// This type is the entry point for the game runtime. It will own platform
/// initialization, the simulation host, and the frame loop.
#[derive(Debug, Default)]
pub struct App;

impl App {
    /// Creates a new application instance.
    #[must_use]
    pub const fn new() -> Self {
        Self
    }

    /// Runs the application.
    ///
    /// # Errors
    ///
    /// Returns an error if startup or the runtime loop fails.
    pub fn run(self) -> Result<()> {
        let _ = self;
        // TODO: initialize platform, load resources, create the sim host, and run the main loop.
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn new_app_runs_placeholder() {
        let app = App::new();
        app.run().expect("placeholder run should succeed");
    }
}
