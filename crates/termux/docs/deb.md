# Dscar.Termux/Deb

Keeps one package installed from a local `.deb` at a pinned version, for a package no repository carries, such as a project's release asset.

## Example instance

```yaml
- name: claudeCodeTermux
  type: Dscar.Termux/Deb
  dependsOn:
    - "[resourceId('Dscar.Termux/PackageList', 'glibcRunner')]"
  properties:
    package: claude-code-termux
    version: '2.1.0'
    path: /data/data/com.termux/files/usr/tmp/claude-code-termux.deb
```

Another resource puts the `.deb` at `path`, so the instance declares `dependsOn` on that one too.

## Instance properties

1. `package` (required) is the package the `.deb` installs, as dpkg names it.
1. `version` (required) is the version the `.deb` installs, as dpkg reports it.
1. `path` (required) is the `.deb`, as an absolute path, since apt-get would read the working directory into a relative one.

`get` and `test` report `installed`, the version dpkg reports now, and leave it out when the package isn't installed and configured. A held package counts as installed. Neither reads the `.deb`, so they work before it is downloaded.

## Deb rules

1. `set` declares `implementsPretest`: it runs apt only when the installed version differs.
1. `set` runs `apt-get update`, then `apt-get install -y --allow-downgrades` on the `.deb`, so apt resolves the package's dependencies from the configured repositories. The update keeps a dependency's listed version one the mirror still serves, since nothing else refreshes the lists once every dependency is installed.
1. A conffile edited by hand keeps the edit (`--force-confold`), since dpkg's prompt about it would otherwise stop the install with nobody to answer it.
1. A dependency from another repository, such as `glibc-runner` from glibc-repo, needs a [`Dscar.Termux/PackageList`](package-list.md) instance for it, with `dependsOn` naming that instance.
1. A `.deb` whose version isn't `version` fails `set` once apt has run, so a pin that disagrees with its `.deb` fails the first apply instead of reinstalling on every one.
1. There is no `_exist`: removing a package is left to a person.
