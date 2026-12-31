# Dscar/Font

Makes the font files in a directory available to the OS: registered with the
user on Windows, or linked as the terminal's font on Termux. Another resource
puts the files in the directory.

## Example instance

```yaml
- name: monoFont
  type: Dscar/Font
  properties:
    path: "[path(envvar('HOME'), '.local', 'share', 'fonts', 'Mono')]"
    revision: "[reference(resourceId('Dscar/Download', 'monoFontFiles')).digest]"
    termuxFont: Mono-Regular.ttf
```

## Write rules

1. `set` declares `implementsPretest`.
1. `termuxFont` names a file directly in `path`, and is an error off Termux. `set` fails when the file is missing rather than link to nothing.
1. `get` and `test` only read: the registry on Windows, and the link and reload record on Termux.

## Windows registration

Each `.ttf`, `.ttc` and `.otf` file directly in `path` gets a value under `HKCU\Software\Microsoft\Windows NT\CurrentVersion\Fonts`, named for the file and its type, such as `Mono-Regular (TrueType)`, and holding the file's full path. A value of that name pointing elsewhere is repointed. A value under any other name is deleted when it points into `path`, as one for a font no longer there does, or at a copy of one of `path`'s fonts in the font folder `path` sits in, matched by file name, as one an earlier installer wrote there under the font's full name does. Values pointing anywhere else are left alone. Two fonts that would register under one name, such as `Mono.ttf` and `Mono.ttc`, fail the instance.

`test` compares the files with the registry itself, so no record is kept, and a `path` not created yet holds no fonts. A user with no Fonts key has no registrations. `set` unloads the fonts whose registrations it removes or repoints, loads each font it registers into the session with `AddFontResource`, and broadcasts `WM_FONTCHANGE` even when a step fails partway, so programs started afterwards can use them before the next sign-in.

## Termux reload record

`~/.termux/font.ttf` links to `termuxFont`, and `termux-reload-settings` makes open sessions read it. The reload leaves nothing behind to test, so after it succeeds `path` records, in `.font.termux`, the revision and font it reloaded. A reload is due when that record names another, and relinking removes it first, so a reload that fails is retried by the next `set`.
