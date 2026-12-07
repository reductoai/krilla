# Reducto fork of krilla

This is [LaurenzV/krilla](https://github.com/LaurenzV/krilla) with the changes below, for the PDF
export of [@reductoai/docx](https://www.npmjs.com/package/@reductoai/docx). Upstream is
MIT OR Apache-2.0; so is this fork. Each change is one commit on top of an upstream tag, so a
rebase onto a new tag carries it.

Most of the changes are not fixes to krilla. They make its output match what Microsoft Word
writes, or let us write PDF/UA-2 before krilla has a validator for it. The few that are plain
fixes say so in their file, with their state upstream.

## Branches and releases

- `main` follows upstream. `reducto` is the upstream tag plus the patches.
- Tag `krilla-v<upstream version>-reducto.<n>` on the rebased branch. Nothing is published to
  crates.io; a consumer takes the tag through Cargo:

  ```toml
  [patch.crates-io]
  krilla = { git = "https://github.com/reductoai/krilla", tag = "krilla-v0.8.2-reducto.1" }
  krilla-svg = { git = "https://github.com/reductoai/krilla", tag = "krilla-v0.8.2-reducto.1" }
  ```

- `cargo test -p tests` passes on the branch. The rendered references of the `visreg` feature
  are not regenerated, and upstream's CI workflow is not run here.

## Changes

One file per patch in [`patches/`](patches/README.md): why, the patch and a minimal repro.
A new patch adds its file and a row there.
