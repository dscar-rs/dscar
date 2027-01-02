# Dscar.Termux/GlibcPatch

Keeps a glibc binary, such as pkl's Linux build, patched to run on Termux: its ELF interpreter pointed at glibc-runner's loader, as `grun -c` leaves it.

## Example instance

```yaml
- name: pklGlibc
  type: Dscar.Termux/GlibcPatch
  dependsOn:
    - "[resourceId('Dscar.Termux/PackageList', 'glibcRunner')]"
  properties:
    path: "[path(envvar('HOME'), '.local', 'share', 'pkl', 'pkl')]"
```

An update replaces the patched binary with an unpatched one, so the instance declares `dependsOn` on the resource that installs the binary, as well as on glibc-runner, which ships `grun`.

## Instance properties

1. `path` (required) is the binary.

`get` and `test` report `interpreter`, the one the binary names now, so a `set` that patches it shows as a change.

## Glibc patch rules

1. `set` declares `implementsPretest`: it runs `grun -c` only when the interpreter is another.
1. The binary is in its desired state when its ELF interpreter is glibc-runner's loader under the Termux prefix, `$PREFIX/glibc/lib/ld-linux-aarch64.so.1`. `grun -c` sets the RPATH beside it, so the interpreter stands for both.
1. The prefix comes from `TERMUX__PREFIX`, or `PREFIX` where that's unset, and only aarch64's loader is known.
1. A statically linked binary names no interpreter, and is an error rather than something to patch.
1. There is no `_exist`: a patch can't be undone short of reinstalling the binary.
