//! What the `Dscar.ClaudeCode/Marketplace` resource needs from outside the
//! process. The binary implements it with Claude's plugin store and `claude`;
//! tests replace it.

use crate::marketplace::error::Error;

/// What the resource needs from outside the process.
pub trait Effects {
    /// The contents of `known_marketplaces.json` in Claude's plugin store, or
    /// `None` when it can't be read, which leaves the resource to ask
    /// `claude`.
    fn known_marketplaces(&self) -> Option<String>;

    /// Runs `claude` with `args` and returns what it printed.
    ///
    /// # Errors
    ///
    /// When it can't be found or run, or fails.
    fn claude(&self, args: &[String]) -> Result<String, Error>;
}
