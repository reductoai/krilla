# Patches

One file per change this fork carries on top of upstream: why, the patch, and a repro.
Each patch is one commit, so a rebase onto a new upstream tag carries it.

| # | Patch | Files | Since | Upstream |
|---|---|---|---|---|
| 1 | [A panic with pushes open aborts the process](01-surface-drop-panic.md) | `surface.rs` | `krilla-v0.8.2-reducto.1` | not reported |
| 2 | [A non-finite transform panics](02-non-finite-transform-bbox.md) | `graphics/graphics_state.rs` | `krilla-v0.8.2-reducto.1` | not reported |
| 3 | [An image that does not decode fails the whole document](03-image-decode-on-create.md) | `graphics/image.rs` | `krilla-v0.8.2-reducto.1` | by design |
| 4 | [The alpha plane is split into preallocated buffers](04-alpha-plane-split.md) | `graphics/image.rs` | `krilla-v0.8.2-reducto.1` | — |
| 5 | [A closed axis-aligned rectangle is written as `re`](05-rect-re-operator.md) | `content.rs` | `krilla-v0.8.2-reducto.1` | — |
| 6 | [An sbix glyph sits at its origin offset, bottom on the baseline](06-sbix-placement.md) | `text/glyph/bitmap.rs` | `krilla-v0.8.2-reducto.1` | differs on `main` ([#433](https://github.com/LaurenzV/krilla/pull/433)) |
| 7 | [A glyph's COLRv0 layers are preferred over COLRv1](07-colrv0-preferred.md) | `text/glyph/colr.rs` | `krilla-v0.8.2-reducto.1` | — |
| 8 | [A span over a whole run leaves its first glyph out of the CMAP](08-run-actualtext-cmap.md) | `text/group.rs` | `krilla-v0.8.2-reducto.1` | — |
| 9 | [An artifact's `BMC` is written once something paints inside it](09-lazy-artifact-bmc.md) | `content.rs` | `krilla-v0.8.2-reducto.1` | — |
| 10 | [The PDF 2.0 namespace is `http://iso.org/pdf2/ssn`](10-pdf2-namespace-uri.md) | `serialize.rs` | `krilla-v0.8.2-reducto.1` | fixed ([pdf-writer #85](https://github.com/typst/pdf-writer/pull/85)) |
| 11 | [The root `Document` element is in the PDF 2.0 namespace](11-pdf2-document-root-ns.md) | `interchange/tagging/mod.rs` | `krilla-v0.8.2-reducto.1` | fixed ([#450](https://github.com/LaurenzV/krilla/pull/450)) |
| 12 | [A `Note` is an `FENote` in PDF 2.0](12-fenote.md) | `interchange/tagging/mod.rs` | `krilla-v0.8.2-reducto.1` | issue [#449](https://github.com/LaurenzV/krilla/issues/449) |
| 13 | [`ListNumbering::Ordered` and `Unordered`](13-list-numbering.md) | `interchange/tagging/tag.rs`, `interchange/tagging/fmt.rs` | `krilla-v0.8.2-reducto.1` | issue [#449](https://github.com/LaurenzV/krilla/issues/449), left out |
| 14 | [`Metadata::pdfua` claims a PDF/UA part and revision](14-pdfua-claim.md) | `interchange/metadata.rs`, `chunk_container.rs` | `krilla-v0.8.2-reducto.1` | partly ([#462](https://github.com/LaurenzV/krilla/pull/462)), issue [#449](https://github.com/LaurenzV/krilla/issues/449) |
| 15 | [`map_every_glyph` maps each glyph to text with no validator](15-map-every-glyph.md) | `serialize.rs`, `content.rs` | `krilla-v0.8.2-reducto.1` | issue [#449](https://github.com/LaurenzV/krilla/issues/449) |
| 16 | [`map_every_glyph` drops private-use code points from `ActualText`](16-actualtext-private-use.md) | `content.rs` | `krilla-v0.8.2-reducto.1` | issue [#449](https://github.com/LaurenzV/krilla/issues/449) |
| 17 | [An SVG text span is drawn as one glyph run](17-svg-glyph-runs.md) | `krilla-svg/text.rs` | `krilla-v0.8.2-reducto.1` | PR [#455](https://github.com/LaurenzV/krilla/pull/455), open |
| 18 | [A repeated SVG image is encoded once](18-svg-image-cache.md) | `krilla-svg/image.rs`, `krilla-svg/lib.rs` | `krilla-v0.8.2-reducto.1` | [#460](https://github.com/LaurenzV/krilla/pull/460), closed |

Paths are under `crates/krilla/src/` unless they start with `krilla-svg/` (`crates/krilla-svg/src/`).
One more commit, `test: snapshots follow the patches`, updates upstream's snapshot references for
patches 8, 10 and 11.

## Repros

`patches/repro` is a small program with one subcommand per patch; each patch file names its own.

```sh
cd patches/repro && cargo run --release -- drop
```

For the unpatched result, run the same program against the upstream tag:

```sh
git worktree add ../krilla-upstream krilla-v0.8.2
cp -r patches ../krilla-upstream/ && cd ../krilla-upstream/patches/repro
cargo run --release --no-default-features -- drop
```

`--no-default-features` leaves out the calls to the API that patches 13 to 15 add.
