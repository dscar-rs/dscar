//! Why a `Dscar.ClaudeCode/McpServer` operation failed, as data, with each
//! message wording only its own part and leaving its cause to its source.

use crate::claude;
use std::io;
use std::path::PathBuf;

/// Why an operation failed.
#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum Error {
    /// The home directory, which holds Claude's config by default, couldn't
    /// be found.
    #[error("can't find the home directory")]
    NoHome,
    /// Claude's config at `path` couldn't be read.
    #[error("couldn't read {}", path.display())]
    ConfigUnreadable { path: PathBuf, source: io::Error },
    /// Claude's config isn't JSON.
    #[error("couldn't read Claude's config")]
    ConfigUnparsable { source: serde_json::Error },
    /// Running `claude` failed.
    #[error(transparent)]
    Claude(#[from] claude::Error),
    /// An instance keeps a server registered without defining it.
    #[error("a server to keep registered needs its definition")]
    NoDefinition,
    /// Claude doesn't hold server `name` as declared after `set` registered
    /// it.
    #[error("Claude doesn't hold {name} as declared after registering it")]
    NotHeldAsDeclared { name: String },
}

#[cfg(test)]
mod tests {
    use super::Error;

    #[test]
    fn words_a_config_it_could_not_read_with_its_path() {
        let error = Error::ConfigUnreadable {
            path: "/home/me/.claude.json".into(),
            source: std::io::Error::other("denied"),
        };
        assert_eq!(error.to_string(), "couldn't read /home/me/.claude.json");
    }

    #[test]
    fn words_no_home_directory() {
        assert_eq!(Error::NoHome.to_string(), "can't find the home directory");
    }

    #[test]
    fn words_a_server_without_a_definition() {
        assert_eq!(
            Error::NoDefinition.to_string(),
            "a server to keep registered needs its definition"
        );
    }

    #[test]
    fn words_a_server_claude_does_not_hold_as_declared() {
        let error = Error::NotHeldAsDeclared {
            name: "docs".to_owned(),
        };
        assert_eq!(
            error.to_string(),
            "Claude doesn't hold docs as declared after registering it"
        );
    }
}
