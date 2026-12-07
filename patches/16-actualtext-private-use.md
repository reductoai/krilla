# 16. `map_every_glyph` drops private-use code points from `ActualText`

File: `crates/krilla/src/content.rs`. Since `krilla-v0.8.2-reducto.1`.

Upstream: part of issue [#449](https://github.com/LaurenzV/krilla/issues/449) (PDF/UA-2).

## Why

PDF/UA bars code points of the private use areas from `ActualText`. Word documents carry them:
a Symbol or Wingdings bullet is stored as U+F0B7. krilla copies the text of a span to
`ActualText` as it is.

## Patch

With `map_every_glyph` on, the code points U+E000 to U+F8FF, U+F0000 to U+FFFFD and U+100000 to
U+10FFFD are left out of `ActualText`. With it off nothing changes.

## Repro

```sh
cd patches/repro && cargo run --release -- pua
```

A span with the text U+F0B7 `a`:

| Build | `map_every_glyph` off | on |
|---|---|---|
| Upstream | `/ActualText <FEFFF0B70061>` | no such setting |
| This fork | `/ActualText <FEFFF0B70061>` | `/ActualText (a)` |
