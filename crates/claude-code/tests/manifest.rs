//! Runs the built `dscar-claude-code-manifest`, whose output dsc discovers
//! `dscar-claude-code`'s types by.

#[test]
fn prints_its_manifest() {
    dscar_resource::assert_manifest!(env!("CARGO_BIN_EXE_dscar-claude-code-manifest"));
}
