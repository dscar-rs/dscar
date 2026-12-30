//! `dscar-fs`: the binary dsc runs for the filesystem resources.

use dscar_fs::file_purge::resource::FilePurge;
use dscar_fs::live::Live;
use dscar_fs::symlink::resource::Symlink;
use dscar_fs::symlink_list::resource::SymlinkList;
use std::process::ExitCode;

fn main() -> ExitCode {
    dscar_resource::run!(
        dscar_resource::render_chain;
        &Symlink::new(Live),
        &SymlinkList::new(Live),
        &FilePurge::new(Live),
    )
}
