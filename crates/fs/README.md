# dscar-fs

[DSC v3] resources for symbolic links and files on disk, bundled into one
binary that runs each type under its own subcommand.

| Type                                                   | Subcommand              |
| ------------------------------------------------------ | ----------------------- |
| [`Dscar.FileSystem/FilePurge`](docs/file-purge.md)     | `dscar-fs file-purge`   |
| [`Dscar.FileSystem/Symlink`](docs/symlink.md)          | `dscar-fs symlink`      |
| [`Dscar.FileSystem/SymlinkList`](docs/symlink-list.md) | `dscar-fs symlink-list` |

## Platform behavior

The link resources manage links on Unix and Windows, and Windows creates
them without elevation only under Developer Mode. `Dscar.FileSystem/FilePurge`
uses only the standard library, so it behaves the same on every OS.

[DSC v3]: https://learn.microsoft.com/powershell/dsc/overview
