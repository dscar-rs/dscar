//! The resource's effects as the binary carries them out: pnpm as PATH finds
//! it, and progress on stderr where dsc reads it.

use crate::effects::Effects;
use crate::error::Error;
use crate::event::Event;
use crate::search_path;
use dscar_resource::Log;
use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::process::Command;

const LOG: Log = Log::new(env!("CARGO_PKG_NAME"));

/// The effects `dscar-pnpm` runs `GlobalPackageList` with.
pub struct Live;

impl Live {
    /// A pnpm command, with `home` in its environment when given. pnpm is
    /// found through PATH as `which` resolves it, so a `pnpm.cmd` or
    /// `pnpm.exe` serves on Windows.
    fn command(home: Option<&str>) -> Result<Command, Error> {
        let inherited: Vec<PathBuf> =
            std::env::split_paths(&std::env::var_os("PATH").unwrap_or_default()).collect();
        let search = search_path(home.map(Path::new), &inherited);
        let path: OsString = std::env::join_paths(&search)
            .map_err(|source| Error::SearchPathUnjoinable { source })?;
        let cwd = std::env::current_dir()
            .map_err(|source| Error::WorkingDirectoryUnreadable { source })?;
        let program = which::which_in("pnpm", Some(&path), cwd)
            .map_err(|source| Error::PnpmMissing { source })?;
        let mut command = Command::new(program);
        if let Some(home) = home {
            command.env("PNPM_HOME", home).env("PATH", &path);
        }
        Ok(command)
    }
}

impl Effects for Live {
    /* pnpm's output is captured, so it stays off this process's stdout,
     * which dsc reads as the result. */
    fn pnpm(&self, home: Option<&str>, args: &[String]) -> Result<String, Error> {
        let output = Self::command(home)?
            .args(args)
            .output()
            .map_err(|source| Error::PnpmUnrunnable { source })?;
        if output.status.success() {
            Ok(String::from_utf8_lossy(&output.stdout).into_owned())
        } else {
            Err(Error::PnpmFailed {
                args: args.to_vec(),
                printed: String::from_utf8_lossy(&output.stderr).trim().to_owned(),
            })
        }
    }

    fn report(&self, event: Event) {
        LOG.info(&event.to_string());
    }
}
