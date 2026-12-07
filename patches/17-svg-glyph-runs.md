# 17. An SVG text span is drawn as one glyph run

File: `crates/krilla-svg/src/text.rs`. Since `krilla-v0.8.2-reducto.1`.

Upstream: PR [#455](https://github.com/LaurenzV/krilla/pull/455) does this for solid fills and is open. Drop when a rebase brings it in and it covers our files.

## Why

krilla-svg draws every glyph of an SVG `<text>` with a `draw_glyphs` call of its own, so each
glyph is a text object with its own matrix. A PDF viewer then places each glyph on the pixel grid
by itself and the spacing inside a word comes out uneven. The file is larger too.

## Patch

Consecutive glyphs of a span that share a font and the linear part of their transform form one
run. The run is drawn with one `draw_glyphs` call under one transform, and each glyph's advance
is the distance to the next glyph's origin. Fill, stroke and paint order are handled per run as
they were per glyph.

## Repro

```sh
cd patches/repro && cargo run --release -- svgtext
```

The text `Hello` in one `<text>` element:

| Build | Output |
|---|---|
| Upstream | 5 `BT` blocks, one `Tj` each |
| This fork | 1 `BT` block, one `TJ` with the five glyphs |
