//! Why a `Dscar.ClaudeCode/Plugin` operation failed, as data, with each
//! message wording only its own part and leaving its cause to its source.

use crate::claude;

/// Why an operation failed.
#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum Error {
    /// Running `claude` failed.
    #[error(transparent)]
    Claude(#[from] claude::Error),
    /// `claude plugin list` printed something other than its JSON listing.
    #[error("couldn't read Claude's plugins")]
    ListingUnparsable { source: serde_json::Error },
    /// Claude doesn't list `plugin` after `set` installed it.
    #[error("Claude doesn't hold {plugin} as declared after installing it")]
    MissingAfterInstall { plugin: String },
    /// Claude still lists `plugin` after `set` uninstalled it.
    #[error("Claude doesn't hold {plugin} as declared after uninstalling it")]
    LeftAfterUninstall { plugin: String },
}

#[cfg(test)]
mod tests {
    use super::Error;

    #[test]
    fn words_a_plugin_left_after_uninstalling_it() {
        let error = Error::LeftAfterUninstall {
            plugin: "rust@lsps".to_owned(),
        };
        assert_eq!(
            error.to_string(),
            "Claude doesn't hold rust@lsps as declared after uninstalling it"
        );
    }
}
