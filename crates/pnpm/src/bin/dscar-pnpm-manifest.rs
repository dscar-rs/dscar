//! `dscar-pnpm-manifest`: prints the manifest dsc discovers `dscar-pnpm` by,
//! apart from `dscar-pnpm` so the schema generation stays out of the binary
//! dsc runs.

use dscar_pnpm::live::Live;
use dscar_pnpm::resource::GlobalPackageList;
use std::process::ExitCode;

fn main() -> ExitCode {
    dscar_resource::manifest!("dscar-pnpm"; GlobalPackageList<Live>)
}
