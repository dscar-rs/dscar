# Contributing to dscar

## Development setup

[mise] pins every tool the repo builds with, for contributors and CI alike,
in `.config/mise.toml`. Install mise, then trust the config and bootstrap:

```sh
mise trust
mise install
mise run bootstrap
```

`mise install` verifies each download against `.config/mise.lock` and
installs the [hk] git hooks. `mise run bootstrap` installs the pnpm root,
which holds only the build tooling. The crates need nothing from it to
compile.

### Termux

Termux builds the crates with its own `rust` package (`pkg install rust`),
since rustup has no Android host. Install any other tool `mise install` can't
fetch on Android outside mise too, and list each in your global mise config's
`disable_tools`, beside `rust`.

## Building and testing

The aggregates are mise tasks that run turbo, which caches each task:

| Command             | Runs                               |
| :------------------ | :--------------------------------- |
| `mise run check`    | every lint and test, with coverage |
| `mise run build`    | `check`, then packing the crates   |
| `mise run build:ci` | what each CI leg runs              |

## Pre-commit hooks

The hk hooks fix what they can in the files you commit and fail the commit
when they changed anything, so review the fixes, stage them and commit again.
`mise run hk:base` runs them over everything changed from `origin/main`, and
`mise run hk:all` over every file.

## Changesets

Each binary releases on its own, from a [changeset] naming its crate and the
bump, and CI requires one in every pull request that changes a crate.
[`.changeset/README.md`](.changeset/README.md) covers when a change needs one,
how to write it, and how a release happens.

[changeset]: https://github.com/changesets/changesets
[hk]: https://hk.jdx.dev
[mise]: https://mise.jdx.dev
