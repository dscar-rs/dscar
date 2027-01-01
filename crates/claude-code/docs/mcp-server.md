# Dscar.ClaudeCode/McpServer

Keeps one of Claude Code's user-scope MCP servers registered as declared, or unregistered.

## Example instance

```yaml
- name: microsoftLearnMcp
  type: Dscar.ClaudeCode/McpServer
  properties:
    name: microsoft-learn
    server:
      type: http
      url: https://learn.microsoft.com/api/mcp
```

## Instance properties

1. `name` (required) is the name Claude registers the server under.
1. `server` is the definition `claude mcp add-json` takes, such as `{"type": "http", "url": …}` or `{"type": "stdio", "command": …}`. It's required unless `_exist` is false.
1. `_exist` defaults to true. `false` keeps the server unregistered, and ignores `server`.

`get` and `test` report `server` as Claude holds it, and `_exist` false while it holds none under `name`. `test` adds `_inDesiredState`.

## Registration rules

1. `set` declares `handlesExist` and `implementsPretest`: it runs `claude` only when the server isn't held as declared.
1. `get` and `test` read `mcpServers` from `.claude.json` in `CLAUDE_CONFIG_DIR`, or in the home directory where that's unset, rather than run `claude mcp get`, which connects to the server to check its health.
1. A registered server is current when it holds every key of `server` at the same value. Claude fills in keys an instance can leave out, such as an empty `args` for a stdio server, so those don't count against it.
1. `set` replaces a server held otherwise through `claude mcp remove`, then `claude mcp add-json`, since `add-json` refuses a name already registered.
1. A server no instance names stays as a person left it.
