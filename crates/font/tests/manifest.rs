//! Runs the built `dscar-font-manifest`, whose output dsc discovers `dscar-font` by.

#[test]
fn prints_its_manifest() {
    dscar_resource::assert_manifest!(env!("CARGO_BIN_EXE_dscar-font-manifest"));
}
