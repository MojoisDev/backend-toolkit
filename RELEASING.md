# Weekly release checklist

Releases are manual and happen once a week. Each tool is versioned and tagged on its own.

1. `git pull` and make sure CI is green on `main`.
2. Pick the tool (e.g. `tern`) and the next version (patch for fixes, minor for new features).
3. Bump `version` in the workspace `Cargo.toml` only if every tool ships together; otherwise set it in that crate's `Cargo.toml`.
4. Move the `## Unreleased` notes in `CHANGELOG.md` under `## tern X.Y.Z`.
5. Commit: `git commit -am "tern X.Y.Z"`.
6. Tag and push: `git tag tern-vX.Y.Z && git push --follow-tags`.
7. The Release workflow builds Linux and macOS binaries and publishes the GitHub release.

A week with nothing worth shipping is skipped, not padded.
