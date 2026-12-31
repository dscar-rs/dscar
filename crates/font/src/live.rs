//! The resource's effects as the binary carries them out: the OS it was built
//! for, the registry on Windows, and Termux's home and reload command.

use crate::effects::{Effects, Platform};
use crate::error::Error;
use crate::registry::Changes;
#[cfg(windows)]
use crate::windows;
use std::path::{Path, PathBuf};
use std::process::Command;

/// The effects `dscar-font` runs `Font` with.
pub struct Live;

impl Effects for Live {
    fn platform(&self) -> Platform {
        if cfg!(windows) {
            Platform::Windows
        } else if cfg!(target_os = "android") {
            Platform::Termux
        } else {
            Platform::Other
        }
    }

    #[cfg(windows)]
    fn changes(&self, dir: &Path) -> Result<Changes, Error> {
        windows::changes(dir)
    }

    #[cfg(not(windows))]
    fn changes(&self, _dir: &Path) -> Result<Changes, Error> {
        Err(Error::RegistrationOffWindows)
    }

    #[cfg(windows)]
    fn register(&self, changes: &Changes) -> Result<(), Error> {
        windows::register(changes)
    }

    #[cfg(not(windows))]
    fn register(&self, _changes: &Changes) -> Result<(), Error> {
        Err(Error::RegistrationOffWindows)
    }

    fn font_file(&self) -> Result<PathBuf, Error> {
        std::env::var_os("HOME")
            .map(|home| PathBuf::from(home).join(".termux/font.ttf"))
            .ok_or(Error::NoHome)
    }

    fn reload(&self) -> Result<(), Error> {
        let status = Command::new("termux-reload-settings")
            .status()
            .map_err(|source| Error::ReloadUnrunnable { source })?;
        if status.success() {
            Ok(())
        } else {
            Err(Error::ReloadFailed { status })
        }
    }
}
