# Dscar.Mise/GlobalTools

Keeps every tool the global mise config pins installed. An instance takes no
properties, since the pins are the global config's, so one instance per
document covers every tool.

## Example instance

```yaml
- name: miseTools
  type: Dscar.Mise/GlobalTools
```

## Install rules

1. mise runs from the home directory, so only the global config is in scope. Inside a project it would pull that project's whole toolchain.
1. `mise ls --missing --json` decides both whether anything is missing and what, so a second command can't disagree with it.
1. `set` declares `implementsPretest`. It runs `mise install` only when the listing names a tool, then lists again, and fails naming any tool still missing, such as a pin `mise install` skips.
1. A listing that fails, such as on a config mise can't read, fails the operation rather than reporting a state.
1. There is no `_exist`: an unpinned tool's install stays until something prunes it.
