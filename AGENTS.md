# dscar

DSC v3 resources as Rust binaries, one Cargo crate each. The pnpm root holds
only the build tooling; the crates need nothing from it to compile.

## Structure

```text
crates/<name>/   — One crate per directory, named dscar-<name> in its Cargo.toml
  README.md      — The crate's page for its users
  docs/<type>.md — A resource crate's page per type, in kebab case
.changeset/      — Pending releases; its README.md says when and how to write one
docs/            — Pages for facts true of every resource, linked from README.md
.config/         — Tool config the tools look for under .config/
CONTRIBUTING.md  — Setup, the mise tasks, and the hooks
```

## Generated files

`gtb sync` writes files from the workspace's packages and crates, and
`gtb verify` (run by the pre-commit hook and CI) names any that drift. Change
one by changing what it is generated from, then rerun `gtb sync`.

## Resource type names

A type is `Dscar.<System>/<Component>`, the system being what it manages,
such as `Dscar.Termux/Deb`, or `Dscar/<Name>` where no one system lies behind
it, such as `Dscar/Font`. A type whose instance holds several items is
`<Item>List`, such as `Dscar.Termux/PackageList`: one instance checks all
its items in one run of the tool behind them, where an instance per item
would start that tool for each.

## Resource docs

Each fact about a resource type has one home, so adding or renaming a type
touches each of these:

- `crates/<name>/docs/<type>.md` (`Dscar.FileSystem/SymlinkList` →
  `symlink-list.md`): the type's page, with an example instance and its
  behavior.
- `crates/<name>/README.md`: the binary. Each of its types with the subcommand
  that runs it, linked to its page.
- `README.md`: the index across binaries. A heading per crate in name order,
  linked to its README, over a row per type, linked to its page with what it
  manages. A fact true of every resource, such as installing or the instance
  schema, has its section here, or a page under `docs/` that the section links
  to, so a crate or type page adds none of its own.
