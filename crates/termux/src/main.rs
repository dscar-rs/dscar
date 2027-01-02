//! `dscar-termux`: the binary dsc runs for the Termux resources.

use dscar_termux::deb::resource::Deb;
use dscar_termux::glibc_patch::resource::GlibcPatch;
use dscar_termux::live::Live;
use dscar_termux::package_list::resource::PackageList;
use std::process::ExitCode;

fn main() -> ExitCode {
    dscar_resource::run!(
        dscar_resource::render_chain;
        &PackageList::new(Live),
        &Deb::new(Live),
        &GlibcPatch::new(Live),
    )
}
