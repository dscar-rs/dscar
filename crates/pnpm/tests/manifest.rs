//! Runs the built `dscar-pnpm-manifest`, whose output dsc discovers `dscar-pnpm` by.

#[test]
fn prints_its_manifest() {
    dscar_resource::assert_manifest!(env!("CARGO_BIN_EXE_dscar-pnpm-manifest"));
}
