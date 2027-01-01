# dscar-claude-code

[DSC v3] resources for Claude Code's user-scope plugin marketplaces, plugins
and MCP servers, bundled into one binary that runs each type under its own
subcommand.

| Type                                                  | Subcommand                      |
| ----------------------------------------------------- | ------------------------------- |
| [`Dscar.ClaudeCode/Marketplace`](docs/marketplace.md) | `dscar-claude-code marketplace` |
| [`Dscar.ClaudeCode/McpServer`](docs/mcp-server.md)    | `dscar-claude-code mcp-server`  |
| [`Dscar.ClaudeCode/Plugin`](docs/plugin.md)           | `dscar-claude-code plugin`      |

## Plugin store

`Dscar.ClaudeCode/Marketplace` and `Dscar.ClaudeCode/Plugin` read Claude's plugin store, `plugins` under `CLAUDE_CONFIG_DIR` (unless empty) or else `~/.claude`, since starting `claude` costs most of a second per instance. The format is Claude's own and undocumented, so where a file is missing, isn't JSON, or holds a shape the resource doesn't know, they read `claude`'s JSON listing instead. dsc runs `set` without `test` first on every apply, so `set` decides from the store too, and reads the listing only after running `claude`, so its check never depends on when Claude writes the store.

## Claude settings

Claude's settings declare marketplaces and plugins too: `extraKnownMarketplaces` holds a marketplace and `enabledPlugins` a plugin, and `claude plugin` edits them as it adds, removes, installs and uninstalls. Where something else also manages those settings, such as a dotfile manager, retire a marketplace or plugin in one change: drop it from the settings and set `_exist` false on its instance. If they disagree, the settings restore what the resource removed and the next apply removes it again.

## Platform behavior

Each type finds `claude` on PATH as `which` resolves it, so a `claude.exe` serves on Windows, and starts it in a process group of its own: on Android, `claude` can signal its whole group as it exits, which would take the resource and dsc with it.

[DSC v3]: https://learn.microsoft.com/powershell/dsc/overview
