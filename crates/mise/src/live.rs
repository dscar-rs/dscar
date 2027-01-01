//! The resource's effects as the binary carries them out: mise as PATH finds
//! it, run from the home directory, and progress on stderr where dsc reads it.

use crate::effects::Effects;
use crate::error::Error;
use crate::event::Event;
use dscar_resource::Log;
use std::process::{Command, Output};

const LOG: Log = Log::new(env!("CARGO_PKG_NAME"));

/// Runs mise from the home directory with `args`, keeping its output off this
/// process's stdout, which dsc reads as the result. From home, only the global
/// config is in scope, as a project's would pull its whole toolchain.
fn mise(args: &[&str]) -> Result<Output, Error> {
    let home = std::env::home_dir().ok_or(Error::NoHome)?;
    Command::new("mise")
        .arg("-C")
        .arg(home)
        .args(args)
        .output()
        .map_err(|source| Error::MiseUnrunnable { source })
}

/// `output`'s stderr, trimmed, for an error to carry.
fn stderr(output: &Output) -> String {
    String::from_utf8_lossy(&output.stderr).trim().to_owned()
}

/// The effects `dscar-mise` runs `GlobalTools` with.
pub struct Live;

impl Effects for Live {
    fn list(&self) -> Result<String, Error> {
        let listing = mise(&["ls", "--missing", "--json"])?;
        if listing.status.success() {
            Ok(String::from_utf8_lossy(&listing.stdout).into_owned())
        } else {
            Err(Error::ListFailed {
                printed: stderr(&listing),
            })
        }
    }

    fn install(&self) -> Result<(), Error> {
        let install = mise(&["install"])?;
        if install.status.success() {
            Ok(())
        } else {
            Err(Error::InstallFailed {
                printed: stderr(&install),
            })
        }
    }

    fn report(&self, event: Event) {
        LOG.info(&event.to_string());
    }
}
