# 6. An sbix glyph sits at its origin offset, bottom on the baseline

File: `crates/krilla/src/text/glyph/bitmap.rs`. Since `krilla-v0.8.2-reducto.1`.

Upstream: `main` rewrote sbix placement in [#433](https://github.com/LaurenzV/krilla/pull/433) with a rule of its own. A rebase onto it has to choose.

## Why

For an sbix strike krilla 0.8.2 uses the placement that fits the other bitmap formats and then
shifts the image down by 0.128 em, an estimate of what macOS does. Word for Mac's PDF export puts
Apple Color Emoji with the image's bottom on the baseline, moved by the strike's origin offset
only. We match Word.

## Patch

An sbix image is scaled by `upem / ppem` and translated by its origin offset in strike pixels,
with no further shift. The other bitmap formats keep upstream's placement.

## Repro

```sh
cd patches/repro && cargo run --release -- emoji "/System/Library/Fonts/Apple Color Emoji.ttc" 😀
```

macOS only, since it needs that font. The line to read is the image matrix in the Type 3 glyph
(800 units per em):

| Build | Output |
|---|---|
| Upstream | `800 0 0 800 0 -102.400024 cm` |
| This fork | `800 0 0 800 0 0 cm` |
