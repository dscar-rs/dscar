//! `dscar-font`: the binary dsc runs for the `Dscar/Font` resource.

use dscar_font::live::Live;
use dscar_font::resource::Font;
use std::process::ExitCode;

fn main() -> ExitCode {
    dscar_resource::run!(dscar_resource::render_chain; &Font::new(Live))
}
