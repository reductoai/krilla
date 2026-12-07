# 7. A glyph's COLRv0 layers are preferred over COLRv1

File: `crates/krilla/src/text/glyph/colr.rs`. Since `krilla-v0.8.2-reducto.1`.

Upstream: not a krilla bug. Not proposed.

## Why

A face can carry both a COLRv0 and a COLRv1 description of a glyph: flat layers, and a paint
graph with gradients. krilla paints the COLRv1 one. Word paints the flat COLRv0 layers, and we
match Word.

## Patch

`colr.rs` asks skrifa for the glyph's COLRv0 form first and falls back to whatever the face has.
A face with only one of the two paints as before.

## Repro

```sh
cd patches/repro && cargo run --release -- emoji path/to/face.ttf 😀
```

Not run for this note: it needs a face with both descriptions of one glyph, and no font in
`assets/` has that. The command prints the paint operators of the glyph, which is where the two
builds should differ.
