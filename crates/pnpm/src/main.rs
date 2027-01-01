//! `dscar-pnpm`: the binary dsc runs for the `Dscar.Pnpm/GlobalPackageList`
//! resource.

use dscar_pnpm::live::Live;
use dscar_pnpm::resource::GlobalPackageList;
use std::process::ExitCode;

fn main() -> ExitCode {
    dscar_resource::run!(dscar_resource::render_chain; &GlobalPackageList::new(Live))
}
