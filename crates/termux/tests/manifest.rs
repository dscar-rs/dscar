//! Runs the built `dscar-termux-manifest`, whose output dsc discovers
//! `dscar-termux`'s types by.

#[test]
fn prints_its_manifest() {
    dscar_resource::assert_manifest!(env!("CARGO_BIN_EXE_dscar-termux-manifest"));
}
