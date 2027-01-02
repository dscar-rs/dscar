# Dscar.Termux/PackageList

Keeps a list of Termux packages installed.

## Example instance

```yaml
- name: glibcRunner
  type: Dscar.Termux/PackageList
  dependsOn:
    - "[resourceId('Dscar.Termux/PackageList', 'glibcRepo')]"
  properties:
    packages:
      - glibc-runner
```

A package from another repository, such as `glibc-runner` from glibc-repo, needs an instance for that repository's package, such as `glibc-repo`, with `dependsOn` naming it.

## Instance properties

1. `packages` (required) is the list to keep installed.

`get` and `test` report `missing`, the packages of the list not installed now, so a `set` that installs them shows as a change.

## Package list rules

1. `set` declares `implementsPretest`: it runs `pkg` only when a package is missing.
1. One `dpkg-query` checks the whole list, and a package counts as installed only when dpkg reports it installed and configured. Starting a process costs most of a check, so a list per instance costs about what one package does, where an instance per package would cost that much each.
1. `set` installs only the missing packages, in one `pkg install -y`. It never upgrades a package already installed; `pkg upgrade` does that.
1. There is no `_exist`: removing a package another tool may still need is left to a person.
