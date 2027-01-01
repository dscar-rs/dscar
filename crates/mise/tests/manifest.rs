//! Runs the built `dscar-mise-manifest`, whose output dsc discovers `dscar-mise` by.

#[test]
fn prints_its_manifest() {
    dscar_resource::assert_manifest!(env!("CARGO_BIN_EXE_dscar-mise-manifest"));
}
