# Dscar.ClaudeCode/Plugin

Keeps one of Claude Code's plugins installed at user scope, or uninstalled.

## Example instance

```yaml
- name: vtslsPlugin
  type: Dscar.ClaudeCode/Plugin
  dependsOn:
    - "[resourceId('Dscar.ClaudeCode/Marketplace', 'lspsMarketplace')]"
  properties:
    plugin: vtsls@claude-code-lsps
```

A plugin from a marketplace other than Claude's official one needs that marketplace added first, so its instance declares `dependsOn` on the marketplace's.

## Instance properties

1. `plugin` (required) is the plugin, as `name@marketplace`.
1. `_exist` defaults to true. `false` keeps the plugin uninstalled.

## Plugin rules

1. `set` declares `handlesExist` and `implementsPretest`: it runs `claude` only when the plugin isn't held as declared. It reads `installed_plugins.json` from the [plugin store](../README.md#plugin-store), or `claude plugin list --json` where the file is in a format version other than 2.
1. A plugin is current when Claude lists it installed at user scope.
1. `set` runs `claude plugin install` or `claude plugin uninstall` at user scope. It doesn't pass `--yes`, so a plugin that runs a command its marketplace declares fails to install rather than being approved unseen.
1. Whether a plugin is enabled is left to Claude's settings.
1. A plugin no instance names stays as a person left it.

## Plugin limitations

A plugin installed at project scope reads as not installed, and installing it at user scope may then fail the check that follows.
