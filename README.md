<!-- eslint-disable markdown/no-html -- GitHub swaps a logo for dark mode only through a picture element, which Markdown has no syntax for -->
<!-- markdownlint-disable-next-line MD041 -->
<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="assets/dscar-lockup-dark.svg">
    <img alt="dscar" src="assets/dscar-lockup.svg" width="373">
  </picture>
</p>
<!-- eslint-enable markdown/no-html -->

# dscar

> [A streetcar named desired state configuration](https://en.wikipedia.org/wiki/A_Streetcar_Named_Desire)

dscar (pronounced `/ˈdɪsk.ɑːr/`, like "disk-ar") is a set of resources for [Microsoft DSC v3](https://learn.microsoft.com/powershell/dsc/overview), each a self-contained binary that drives one tool or platform.

## Resources

### [dscar-claude-code](crates/claude-code/README.md)

| Resource                                                                 | Manages                                                          |
| :----------------------------------------------------------------------- | :--------------------------------------------------------------- |
| [`Dscar.ClaudeCode/Marketplace`](crates/claude-code/docs/marketplace.md) | A Claude Code plugin marketplace, added from GitHub or removed   |
| [`Dscar.ClaudeCode/McpServer`](crates/claude-code/docs/mcp-server.md)    | A Claude Code MCP server, registered as declared or unregistered |
| [`Dscar.ClaudeCode/Plugin`](crates/claude-code/docs/plugin.md)           | A Claude Code plugin, installed or uninstalled                   |

### [dscar-font](crates/font/README.md)

| Resource                                 | Manages                                  |
| :--------------------------------------- | :--------------------------------------- |
| [`Dscar/Font`](crates/font/docs/font.md) | A directory's fonts, available to the OS |

### [dscar-fs](crates/fs/README.md)

| Resource                                                         | Manages                                      |
| :--------------------------------------------------------------- | :------------------------------------------- |
| [`Dscar.FileSystem/FilePurge`](crates/fs/docs/file-purge.md)     | A directory free of files with one extension |
| [`Dscar.FileSystem/Symlink`](crates/fs/docs/symlink.md)          | One link pointing at a target                |
| [`Dscar.FileSystem/SymlinkList`](crates/fs/docs/symlink-list.md) | A directory of links into a source           |

### [dscar-mise](crates/mise/README.md)

| Resource                                                     | Manages                                           |
| :----------------------------------------------------------- | :------------------------------------------------ |
| [`Dscar.Mise/GlobalTools`](crates/mise/docs/global-tools.md) | Every tool the global mise config pins, installed |

### [dscar-pnpm](crates/pnpm/README.md)

| Resource                                                                  | Manages                                               |
| :------------------------------------------------------------------------ | :---------------------------------------------------- |
| [`Dscar.Pnpm/GlobalPackageList`](crates/pnpm/docs/global-package-list.md) | A list of pnpm global packages, each pinned or absent |

## Instance schemas

Each resource's manifest embeds the JSON schema of its instance, describing its properties and what `get` and `test` report. `dsc resource schema --resource <type>` prints it.

## Installing

### Via release archive

Each binary releases on its own, as `dscar-<name>@<version>`, with an archive per target: `dscar-<name>-<version>-<target>.tar.gz` (`.zip` on Windows), holding the binary and the `dscar-<name>.dsc.manifests.json` file dsc discovers its types by. Extract both into a directory on the `PATH` dsc searches. dsc reads a `.dsc.manifests.json` file from 3.2 on.

### Via cargo

`cargo install` builds the binaries without the manifest file, so write the one `dscar-<name>-manifest` prints next to the binary:

```sh
cargo install --git https://github.com/dscar-rs/dscar dscar-<name>
dscar-<name>-manifest > "$(dirname "$(command -v dscar-<name>)")/dscar-<name>.dsc.manifests.json"
```

## License

[MIT](LICENSE). The wordmark is set in [Inter](https://rsms.me/inter/), under the SIL Open Font License.
