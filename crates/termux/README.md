# dscar-termux

[DSC v3] resources for Termux's packages and the glibc binaries it runs
through glibc-runner, bundled into one binary that runs each type under its
own subcommand.

| Type                                               | Subcommand                  |
| -------------------------------------------------- | --------------------------- |
| [`Dscar.Termux/Deb`](docs/deb.md)                  | `dscar-termux deb`          |
| [`Dscar.Termux/GlibcPatch`](docs/glibc-patch.md)   | `dscar-termux glibc-patch`  |
| [`Dscar.Termux/PackageList`](docs/package-list.md) | `dscar-termux package-list` |

## Platform behavior

Each type runs Termux's own tools, `dpkg-query`, `pkg`, `apt-get` and `grun`, as PATH finds them, so the binary is of use on Termux alone. Its release builds for `aarch64-linux-android`.

[DSC v3]: https://learn.microsoft.com/powershell/dsc/overview
