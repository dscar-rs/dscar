//! The resources' effects as the binaries carry them out: the file system,
//! links on disk, and warnings on stderr where dsc reads them.

use crate::symlink::{Error, Found};
use crate::symlink_list::Warning;
use crate::{file_purge, symlink, symlink_list};
use dscar_resource::Log;
use std::fs;
use std::io::{self, ErrorKind};
use std::path::Path;

// The crate's name is the binary dsc runs, which every line names.
const LOG: Log = Log::new(env!("CARGO_PKG_NAME"));

/// The resources' effects on the live system.
pub struct Live;

impl symlink::effects::Effects for Live {
    fn find(&self, path: &Path) -> Result<Found, Error> {
        dscar_symlink::find(path)
    }

    fn create(&self, path: &Path, target: &Path) -> Result<(), Error> {
        dscar_symlink::create(path, target)
    }

    fn remove(&self, path: &Path) -> Result<(), Error> {
        dscar_symlink::remove(path)
    }
}

impl symlink_list::effects::Effects for Live {
    fn entries(&self, dir: &Path) -> Result<Vec<String>, Error> {
        let entries = match fs::read_dir(dir) {
            Ok(entries) => entries,
            Err(error) if error.kind() == ErrorKind::NotFound => return Ok(Vec::new()),
            Err(source) => {
                return Err(Error::Unreadable {
                    path: dir.to_owned(),
                    source,
                });
            }
        };
        entries
            .map(|entry| {
                entry
                    .map(|entry| entry.file_name().to_string_lossy().into_owned())
                    .map_err(|source| Error::Unreadable {
                        path: dir.to_owned(),
                        source,
                    })
            })
            .collect()
    }

    fn is_dir(&self, path: &Path) -> bool {
        path.is_dir()
    }

    fn is_file(&self, path: &Path) -> bool {
        path.is_file()
    }

    fn warn(&self, warning: &Warning) {
        LOG.warn(&warning.to_string());
    }
}

impl file_purge::effects::Effects for Live {
    fn matching(
        &self,
        directory: &Path,
        extension: &str,
    ) -> Result<Vec<String>, file_purge::error::Error> {
        file_purge::matching(directory, extension)
    }

    fn remove(&self, path: &Path) -> io::Result<()> {
        fs::remove_file(path)
    }

    fn warn(&self, warning: &file_purge::Warning) {
        LOG.warn(&warning.to_string());
    }
}
