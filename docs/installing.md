# Installing the dscar resources

## Via release archive

Each binary releases on its own, as `dscar-<name>@<version>`, with an archive per target: `dscar-<name>-<version>-<target>.tar.gz` (`.zip` on Windows), holding the binary and the `dscar-<name>.dsc.manifests.json` file dsc discovers its types by. Extract both into a directory on the `PATH` dsc searches. dsc reads a `.dsc.manifests.json` file from 3.2 on.

## Via mise

mise's `github` backend installs a release archive. Every binary releases from this one repository, so each takes an alias naming its tag prefix, which keeps the binaries apart:

```toml
[tool_alias]
dscar-<name> = "github:dscar-rs/dscar[version_prefix=dscar-<name>@]"

[tools]
dscar-<name> = "<version>"
```

mise's shims hold no manifest, so run dsc where the install directories themselves are on `PATH`: through `mise exec -- dsc …`, or in a shell mise activates.

### Updating mise pins with Renovate

Renovate's mise manager reads no `[tool_alias]`, so it leaves an aliased pin alone. An annotation above the pin hands it to a regex manager instead, which reads the `version` of its inline table and takes new versions from the `dscar-<name>@` tags:

```toml
[tools]
# renovate: datasource=github-releases depName=dscar-<name> packageName=dscar-rs/dscar extractVersion=^dscar-<name>@(?<version>.+)$
dscar-<name> = { version = "<version>" }
```

Point the manager's `managerFilePatterns` at the files holding the pins:

```json
{
  "customManagers": [
    {
      "customType": "regex",
      "managerFilePatterns": ["/(^|/)mise\\.toml$/"],
      "matchStrings": [
        "# renovate: datasource=(?<datasource>\\S+) depName=(?<depName>\\S+) packageName=(?<packageName>\\S+) extractVersion=(?<extractVersion>\\S+)\\s*\\n[^\\n]*\\bversion\\s*=\\s*\"(?<currentValue>[^\"]+)\""
      ]
    }
  ]
}
```

## Via cargo

`cargo install` builds the binaries without the manifest file, so write the one `dscar-<name>-manifest` prints next to the binary:

```sh
cargo install --git https://github.com/dscar-rs/dscar dscar-<name>
dscar-<name>-manifest > "$(dirname "$(command -v dscar-<name>)")/dscar-<name>.dsc.manifests.json"
```
