# Dscar.ClaudeCode/Marketplace

Keeps one of Claude Code's plugin marketplaces added at user scope from a GitHub repository, or removed.

## Example instance

```yaml
- name: lspsMarketplace
  type: Dscar.ClaudeCode/Marketplace
  properties:
    name: claude-code-lsps
    repo: Piebald-AI/claude-code-lsps
```

## Instance properties

1. `name` (required) is the name the marketplace's own manifest gives it, which Claude lists it under.
1. `repo` is the GitHub repository it's added from, as `owner/repo`. It's required unless `_exist` is false.
1. `_exist` defaults to true. `false` keeps the marketplace removed, and ignores `repo`.

## Marketplace rules

1. `set` declares `handlesExist` and `implementsPretest`: it runs `claude` only when the marketplace isn't held as declared. It reads `known_marketplaces.json` from the [plugin store](../README.md#plugin-store), or `claude plugin marketplace list --json` where the entry asked for is in a shape it doesn't know.
1. A marketplace is current when Claude lists it under `name`, added from `repo`. GitHub ignores case in repository names, so a `repo` that differs only in case still matches.
1. `set` runs `claude plugin marketplace add` or `claude plugin marketplace remove` at user scope. It fails when `add` lists the marketplace under a name other than `name`.
1. `set` won't replace a marketplace added from another source: it fails, naming that source. Claude uninstalls a marketplace's plugins when it's removed, including plugins no instance declares, so the switch is left to a person.
1. A marketplace no instance names stays as a person left it.

## Marketplace limitations

The listing doesn't say which settings scope declares a marketplace, so one a project declares in the directory dsc runs from counts as added.
