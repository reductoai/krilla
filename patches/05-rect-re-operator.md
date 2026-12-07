# 5. A closed axis-aligned rectangle is written as `re`

File: `crates/krilla/src/content.rs`. Since `krilla-v0.8.2-reducto.1`.

Upstream: not a krilla bug. Not proposed.

## Why

PDFium snaps a filled `re` rectangle to whole pixels, and antialiases the same outline when it
is drawn with `m` and `l`. We compare our pages with Word's PDF as PDFium renders both, and
Word's hairline bands only match when ours are `re` too.

## Patch

`content_draw_path` writes `x y w h re` for a path that is exactly `M a, L b, L c, L d, L a, Z`
with axis-aligned sides. The width and height are rounded to four decimals. A four-point outline
(`M L L L Z`, what `PathBuilder::push_rect` builds) stays a path, so only a caller that asks for
it by adding the closing line gets `re`.

## Repro

```sh
cd patches/repro && cargo run --release -- rect
```

| Path | Upstream | This fork |
|---|---|---|
| `M L L L Z` | `m`, 3 `l` | `m`, 3 `l` |
| `M L L L L Z`, back to its start | `m`, 4 `l` | `10 20 30 40 re` |
