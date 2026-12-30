# dscar-resource

The command-line contract every dscar resource shares, so that a resource
crate writes only what its resource manages. [DSC v3] runs a command-based
resource once per instance and operation, passes the instance as JSON, and
reads the state the resource prints:

```text
<binary> get|test|set --input '<instance JSON>'
```

## Quick start

A resource crate's library defines the resource, `Font` here, and three files
run it, print its manifest and test that manifest:

```rust ignore
// src/main.rs, the binary dsc runs
fn main() -> ExitCode {
    dscar_resource::run!(dscar_resource::render_chain; &Font::new(Live))
}

// src/bin/dscar-font-manifest.rs
fn main() -> ExitCode {
    dscar_resource::manifest!("dscar-font"; Font<Live>)
}

// tests/manifest.rs
#[test]
fn prints_its_manifest() {
    dscar_resource::assert_manifest!(env!("CARGO_BIN_EXE_dscar-font-manifest"));
}
```

## Writing a resource

A resource implements `Resource` for an instance type and hands it to `run!`
from `main`. `run` parses the operation and the instance, calls the trait
method, and prints the state it returns. An error goes to stderr behind the
binary's name, worded by the renderer given first, and exits with code 1.
`render_chain` words an error and each of its sources, joined by a colon and a
space.

An instance declares `_exist` as a field of type `Exist`. `test` returns a
`Tested`, which `run` prints with `_inDesiredState` after the state's
properties. A resource reports progress and warnings to dsc through `Log`,
whose lines dsc relays at their level.

## Bundling several types into one binary

Given more than one resource, `run!` runs each type under a subcommand named
for the part of its type name after the `/`, in kebab case:
`Dscar.FileSystem/SymlinkList` runs as `dscar-fs symlink-list get --input …`.

## Resource manifest

`manifest!` prints the manifest dsc discovers a binary's resources by, from a
binary of its own. Nothing in it is written by hand:

- `type` and `description` come from `Resource::TYPE` and
  `Resource::DESCRIPTION`.
- `set`'s `handlesExist` and `implementsPretest` come from the trait's consts.
- `version` is the resource crate's.
- The embedded schema is generated from the instance type with `schemars`, so
  doc comments supply each property's description and serde's attributes its
  name and default.

The schemas of `_exist` and `_inDesiredState` refer to DSC's own and carry a
copy under `$defs`, because dsc can't yet resolve its canonical schemas
([PowerShell/DSC#1033](https://github.com/PowerShell/DSC/issues/1033)).

### Testing the manifest

The `testing` feature, for a resource crate's dev-dependencies, adds
`assert_manifest!`, which snapshots what a crate's `manifest!` binary prints.

[DSC v3]: https://learn.microsoft.com/powershell/dsc/overview
