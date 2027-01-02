//! The resources' effects as the binary carries them out: dpkg, apt, pkg
//! and grun as PATH finds them, the binaries a patch reads, the Termux
//! prefix from the environment, and progress on stderr where dsc reads it.

use crate::{deb, glibc_patch, package_list};
use dscar_resource::Log;
use std::ffi::OsString;
use std::fs::File;
use std::io;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

const LOG: Log = Log::new(env!("CARGO_PKG_NAME"));

/// The effects `dscar-termux` runs its resources with.
pub struct Live;

/// What `command` printed, kept off this process's stdout, which dsc reads
/// as the result.
fn run(command: &mut Command) -> io::Result<Output> {
    command.output()
}

/// What `dpkg-query` prints about `packages` in `format`.
fn dpkg_query<S: AsRef<std::ffi::OsStr>>(format: &str, packages: &[S]) -> io::Result<String> {
    let output = run(Command::new("dpkg-query")
        .arg("-W")
        .arg(format!("-f={format}"))
        .args(packages))?;
    Ok(String::from_utf8_lossy(&output.stdout).into_owned())
}

/// What `output` printed to its stderr, as an error message carries it.
fn printed(output: &Output) -> String {
    String::from_utf8_lossy(&output.stderr).trim().to_owned()
}

impl package_list::effects::Effects for Live {
    fn query(&self, packages: &[String]) -> Result<String, package_list::error::Error> {
        dpkg_query(package_list::QUERY_FORMAT, packages).map_err(|source| {
            package_list::error::Error::ToolUnrunnable {
                tool: "dpkg-query",
                source,
            }
        })
    }

    fn pkg(&self, args: &[String]) -> Result<(), package_list::error::Error> {
        let output = run(Command::new("pkg").args(args)).map_err(|source| {
            package_list::error::Error::ToolUnrunnable {
                tool: "pkg",
                source,
            }
        })?;
        if output.status.success() {
            Ok(())
        } else {
            Err(package_list::error::Error::PkgFailed {
                args: args.to_vec(),
                printed: printed(&output),
            })
        }
    }

    fn report(&self, event: package_list::event::Event) {
        LOG.info(&event.to_string());
    }
}

impl deb::effects::Effects for Live {
    fn query(&self, package: &str) -> Result<String, deb::error::Error> {
        dpkg_query(deb::QUERY_FORMAT, &[package]).map_err(|source| {
            deb::error::Error::ToolUnrunnable {
                tool: "dpkg-query",
                source,
            }
        })
    }

    /* dsc gives apt-get no terminal, so it's told not to ask. */
    fn apt_get(&self, args: &[OsString]) -> Result<(), deb::error::Error> {
        let output = run(Command::new("apt-get")
            .args(args)
            .env("DEBIAN_FRONTEND", "noninteractive"))
        .map_err(|source| deb::error::Error::ToolUnrunnable {
            tool: "apt-get",
            source,
        })?;
        if output.status.success() {
            Ok(())
        } else {
            Err(deb::error::Error::AptGetFailed {
                args: args.to_vec(),
                printed: printed(&output),
            })
        }
    }
}

impl glibc_patch::effects::Effects for Live {
    fn prefix(&self) -> Result<PathBuf, glibc_patch::error::Error> {
        std::env::var_os("TERMUX__PREFIX")
            .or_else(|| std::env::var_os("PREFIX"))
            .map(PathBuf::from)
            .ok_or(glibc_patch::error::Error::NoPrefix)
    }

    fn arch(&self) -> &str {
        std::env::consts::ARCH
    }

    fn interpreter(
        &self,
        path: &Path,
    ) -> Result<glibc_patch::Interpreter, glibc_patch::error::Error> {
        let file = File::open(path).map_err(|source| glibc_patch::error::Error::Unopenable {
            path: path.to_owned(),
            source,
        })?;
        glibc_patch::interpreter(file).map_err(|why| glibc_patch::error::Error::Unreadable {
            path: path.to_owned(),
            why,
        })
    }

    fn grun(&self, path: &Path) -> Result<(), glibc_patch::error::Error> {
        let output = run(Command::new("grun").arg("-c").arg(path))
            .map_err(|source| glibc_patch::error::Error::GrunUnrunnable { source })?;
        if output.status.success() {
            Ok(())
        } else {
            Err(glibc_patch::error::Error::GrunFailed {
                printed: printed(&output),
            })
        }
    }
}
