# Changesets

A changeset declares a release: the crates a change releases, each with its
bump type, and a summary that `gtb version` writes into each crate's
`CHANGELOG.md`.

```markdown
---
'dscar-fs': minor
---

Add Dscar.FileSystem/FilePurge
```

A PR that changes a crate needs one, and CI enforces it. A change that
releases nothing takes an empty changeset, with no crates in its frontmatter:

```markdown
---
---

Update CI workflow
```

`changeset status` asserts only that _some_ changeset exists once a versioned
crate changed. It never checks that one covers the crate that changed, so read
the frontmatter against the diff yourself.

## One changeset per release, not per pull request

What earns a changeset entry is a change a user of a binary can observe. A
structural change observes as nothing (an extraction, a rename, a refactor
behind an unchanged interface), and so does a change to a library crate that
no binary's behavior reflects, so either takes an empty changeset.

A change spread over several PRs keeps **one** changeset and amends it, so the
changelog describes the feature rather than each step towards it. Both CI gates
accept an amendment: `changeset status` counts every changeset the PR adds or
modifies, and `gtb changeset check` reads every pending changeset. When a later
step releases another crate, add it to the frontmatter. Once a release consumes
the changeset, the next PR starts a fresh one.

Amending a changeset that the open "Version Packages" PR already consumed makes
that PR conflict, since its branch deletes the file the amendment modifies. The
next push to `main` regenerates and force-pushes the branch, which clears it.

## Changeset summary style

Write the summary for whoever upgrades the binary: what changed for them, and
what they have to do about it. A renamed type or a removed property is
breaking, so say how to update a configuration document.

- **Title**: one imperative line of at most 69 characters, so the
  `- <sha>: ` prefix changesets adds keeps it within 80 columns.
- **Body**: a blank line, then paragraphs hard-wrapped at 80 columns. Omit it
  when the title says everything.

Name the file after the change. Nothing reads the name, so it only has to
differ from the changesets already pending.

## Releasing a version

Merging changesets to `main` opens the "Version Packages" PR, which bumps each
crate and writes its changelog. Merging that PR tags each versioned binary
`<crate>@<version>` and releases it with an archive per target, which every CI
leg builds for its own platform.
