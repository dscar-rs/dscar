//! `dscar-termux-manifest`: prints the manifests dsc discovers
//! `dscar-termux`'s types by, apart from `dscar-termux` so the schema
//! generation stays out of the binary dsc runs.

use dscar_termux::deb::resource::Deb;
use dscar_termux::glibc_patch::resource::GlibcPatch;
use dscar_termux::live::Live;
use dscar_termux::package_list::resource::PackageList;
use std::process::ExitCode;

fn main() -> ExitCode {
    dscar_resource::manifest!("dscar-termux"; PackageList<Live>, Deb<Live>, GlibcPatch<Live>)
}
