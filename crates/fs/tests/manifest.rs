//! Runs the built `dscar-fs-manifest`, whose output dsc discovers every bundled type by.

#[test]
fn prints_every_bundled_types_manifest() {
    dscar_resource::assert_manifest!(env!("CARGO_BIN_EXE_dscar-fs-manifest"));
}
