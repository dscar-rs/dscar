//! The resources' effects as the binary carries them out: Claude's files
//! where `CLAUDE_CONFIG_DIR` or the home directory puts them, and `claude` as
//! PATH finds it.

use crate::mcp_server::config_file;
use crate::store::plugins_dir;
use crate::{claude, marketplace, mcp_server, plugin};
use std::path::PathBuf;

/// The effects `dscar-claude-code` runs its resources with.
pub struct Live;

/// `CLAUDE_CONFIG_DIR`, where it's set.
fn config_dir() -> Option<PathBuf> {
    std::env::var_os("CLAUDE_CONFIG_DIR").map(PathBuf::from)
}

/// The contents of `file` in this user's plugin store, or `None` when it
/// can't be read, which leaves the caller to ask `claude`.
fn store_file(file: &str) -> Option<String> {
    let home = std::env::home_dir()?;
    std::fs::read_to_string(plugins_dir(config_dir().as_deref(), &home).join(file)).ok()
}

impl marketplace::effects::Effects for Live {
    fn known_marketplaces(&self) -> Option<String> {
        store_file("known_marketplaces.json")
    }

    fn claude(&self, args: &[String]) -> Result<String, marketplace::error::Error> {
        Ok(claude::run(args)?)
    }
}

impl plugin::effects::Effects for Live {
    fn installed_plugins(&self) -> Option<String> {
        store_file("installed_plugins.json")
    }

    fn claude(&self, args: &[String]) -> Result<String, plugin::error::Error> {
        Ok(claude::run(args)?)
    }
}

impl mcp_server::effects::Effects for Live {
    fn config(&self) -> Result<Option<String>, mcp_server::error::Error> {
        let home = std::env::home_dir().ok_or(mcp_server::error::Error::NoHome)?;
        let path = config_file(config_dir().as_deref(), &home);
        match std::fs::read_to_string(&path) {
            Ok(contents) => Ok(Some(contents)),
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(None),
            Err(source) => Err(mcp_server::error::Error::ConfigUnreadable { path, source }),
        }
    }

    fn claude(&self, args: &[String]) -> Result<(), mcp_server::error::Error> {
        claude::run(args)?;
        Ok(())
    }
}
