# Dscar.Pnpm/GlobalPackageList

Keeps a list of pnpm global packages installed at pinned versions, or
uninstalled.

## Example instance

```yaml
- name: pnpmGlobals
  type: Dscar.Pnpm/GlobalPackageList
  properties:
    config:
      permissions:
        '@playwright/cli':
          skills: true
    packages:
      - name: '@playwright/cli'
        version: 0.2.0
      - name: typescript
        version: 6.0.0
```

## Instance properties

1. `packages` (required) is the list, each a `name`, with the `version` to hold it at unless `_exist` is false.
1. `_exist` defaults to true. `false` keeps every package of the list uninstalled, so each is named without a version.
1. `config` is the object pnpm keeps as `globalPackagesConfig`. An instance with `_exist: false` takes none.
1. `pnpmfile` is the global pnpmfile each install wires in through `--config.global-pnpmfile`. An instance with `_exist: false` takes none.
1. `pnpmHome` is handed to pnpm as `PNPM_HOME`, with its `bin` directory last on PATH, which `pnpm add -g` refuses to run without; last, so a stray pnpm in that `bin` can't win over the one the inherited PATH finds. Leave it out only where that directory is already on the PATH the resource inherits. It moves the packages, not `config`, which pnpm keeps in its own config directory.

`get` and `test` report `outdated`, the packages not at their pinned version now, and `configured`, whether pnpm holds `config`, so a `set` that changes either shows as a change. Where `_exist` is false they report `present`, the packages installed now, and `_exist` false only once none is. `test` adds `_inDesiredState`.

Whether a package needs a `version` depends on `_exist`, which the schema leaves to the binary: dsc validates the state the resource reports too, and an instance with `_exist: false` whose packages are still installed reports `_exist` true with no versions.

## Package rules

1. `set` declares `handlesExist` and `implementsPretest`: it runs `pnpm add` only when a package is missing or at another version, and `pnpm remove` only when a package of an instance with `_exist: false` is installed.
1. One `pnpm ls -g` checks the whole list, so a list per instance costs about what one package does.
1. A version is matched exactly, as pnpm reports it installed. The resource takes no ranges or `github:` specs.
1. `set` writes `config` first, whole, because it holds the build permissions an install checks, and pnpm refuses a dotted key path in `config set`.
1. `set` then installs only the outdated packages, in one `pnpm add -g`.
1. Where `_exist` is false, `set` removes the packages installed, in one `pnpm remove -g`.
1. A global no instance names stays as a person left it.
