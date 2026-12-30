//! `dscar-fs-manifest`: prints the manifests dsc discovers `dscar-fs`'s types
//! by, apart from `dscar-fs` so the schema generation stays out of the binary
//! dsc runs.

use dscar_fs::file_purge::resource::FilePurge;
use dscar_fs::live::Live;
use dscar_fs::symlink::resource::Symlink;
use dscar_fs::symlink_list::resource::SymlinkList;
use std::process::ExitCode;

fn main() -> ExitCode {
    dscar_resource::manifest!("dscar-fs"; Symlink<Live>, SymlinkList<Live>, FilePurge<Live>)
}
