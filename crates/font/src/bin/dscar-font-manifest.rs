//! `dscar-font-manifest`: prints the manifest dsc discovers `dscar-font` by,
//! apart from `dscar-font` so the schema generation stays out of the binary
//! dsc runs.

use dscar_font::live::Live;
use dscar_font::resource::Font;
use std::process::ExitCode;

fn main() -> ExitCode {
    dscar_resource::manifest!("dscar-font"; Font<Live>)
}
