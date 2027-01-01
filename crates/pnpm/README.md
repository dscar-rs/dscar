# dscar-pnpm

A [DSC v3] resource that keeps a list of pnpm global packages installed at
pinned versions, or uninstalled. The binary runs
[`Dscar.Pnpm/GlobalPackageList`](docs/global-package-list.md) itself, as
`dscar-pnpm get`, `test` or `set`.

## Platform behavior

It finds `pnpm` on PATH as `which` resolves it, so a `pnpm.cmd` serves on
Windows, and it runs wherever pnpm does.

[DSC v3]: https://learn.microsoft.com/powershell/dsc/overview
