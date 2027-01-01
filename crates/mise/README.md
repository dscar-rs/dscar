# dscar-mise

A [DSC v3] resource that keeps every tool the global mise config pins
installed, so a pin a `conf.d` fragment adds, or a tool that goes missing, is
installed on the next apply. The binary runs
[`Dscar.Mise/GlobalTools`](docs/global-tools.md) itself, as `dscar-mise get`,
`test` or `set`.

## Platform behavior

It runs `mise` as PATH finds it, so it works on every OS mise runs on.

[DSC v3]: https://learn.microsoft.com/powershell/dsc/overview
