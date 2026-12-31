# dscar

DSC v3 resources as Rust binaries, one Cargo crate each. The pnpm root holds
only the build tooling; the crates need nothing from it to compile.

## Structure

```text
crates/<name>/   — One crate per directory, named dscar-<name> in its Cargo.toml
  README.md      — The crate's page for its users
.changeset/      — Pending releases; its README.md says when and how to write one
.config/         — Tool config the tools look for under .config/
CONTRIBUTING.md  — Setup, the mise tasks, and the hooks
```

## Generated files

`gtb sync` writes files from the workspace's packages and crates, and
`gtb verify` (run by the pre-commit hook and CI) names any that drift. Change
one by changing what it is generated from, then rerun `gtb sync`.
