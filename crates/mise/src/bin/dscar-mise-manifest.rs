//! `dscar-mise-manifest`: prints the manifest dsc discovers `dscar-mise` by,
//! apart from `dscar-mise` so the schema generation stays out of the binary
//! dsc runs.

use dscar_mise::live::Live;
use dscar_mise::resource::GlobalTools;
use std::process::ExitCode;

fn main() -> ExitCode {
    dscar_resource::manifest!("dscar-mise"; GlobalTools<Live>)
}
