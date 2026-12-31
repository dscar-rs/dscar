# dscar-font

A [DSC v3] resource that makes the font files in a directory available to the
OS, where putting them there isn't enough. The binary runs
[`Dscar/Font`](docs/font.md) itself, as `dscar-font get`, `test` or `set`.

## Platform behavior

Windows loads only the fonts registered with the user, so `dscar-font`
registers each one there, and Termux renders only `~/.termux/font.ttf`, so it
links that to the font an instance names. Linux and macOS need no instance:
fontconfig and CoreText find fonts in their directories themselves, and
`dscar-font` has nothing to do there.

[DSC v3]: https://learn.microsoft.com/powershell/dsc/overview
