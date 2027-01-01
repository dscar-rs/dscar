//! `dscar-mise`: the binary dsc runs for the `Dscar.Mise/GlobalTools` resource.

use dscar_mise::live::Live;
use dscar_mise::resource::GlobalTools;
use std::process::ExitCode;

fn main() -> ExitCode {
    dscar_resource::run!(dscar_resource::render_chain; &GlobalTools::new(Live))
}
