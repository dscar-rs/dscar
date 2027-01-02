//! What the `Dscar.Termux/GlibcPatch` resource needs from outside the
//! process. The binary implements it with the binary's file, the
//! environment, the machine it was built for and `grun`; tests replace it.

use crate::glibc_patch::Interpreter;
use crate::glibc_patch::error::Error;
use std::path::{Path, PathBuf};

/// What the resource needs from outside the process.
pub trait Effects {
    /// The Termux prefix this process runs under.
    ///
    /// # Errors
    ///
    /// When the environment doesn't say.
    fn prefix(&self) -> Result<PathBuf, Error>;

    /// The machine, as Rust's `std::env::consts::ARCH` names it.
    fn arch(&self) -> &str;

    /// The interpreter the ELF binary at `path` names.
    ///
    /// # Errors
    ///
    /// When it can't be opened, or read as ELF.
    fn interpreter(&self, path: &Path) -> Result<Interpreter, Error>;

    /// Runs `grun -c` on the binary at `path`.
    ///
    /// # Errors
    ///
    /// When grun can't be run, or fails.
    fn grun(&self, path: &Path) -> Result<(), Error>;
}
