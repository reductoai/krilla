# 18. A repeated SVG image is encoded once

Files: `crates/krilla-svg/src/image.rs`, `crates/krilla-svg/src/lib.rs`. Since `krilla-v0.8.2-reducto.1`.

Upstream: closed the similar [#460](https://github.com/LaurenzV/krilla/pull/460): it wants this cache in the caller. Not proposed again.

## Why

krilla-svg builds a new `Image` every time it meets a raster image in a tree, and the image is
decoded and deflated again for each PDF. Our engine writes PDFs with the same pictures again and
again.

## Patch

A per-thread cache maps the image bytes to the `Image` built from them. A later draw of the same
bytes, in any tree and any document, reuses it. `krilla_svg::release_images()` drops the entries
whose bytes no tree holds any more. A caller has to call it: without the call an entry lives as
long as its thread.

## Repro

```sh
cd patches/repro && cargo run --release -- svgimage
```

Twenty PDFs of one SVG that holds a 2000 x 2000 PNG, on macOS arm64:

| Build | Output |
|---|---|
| Upstream | 649287100 bytes, 7.1 s |
| This fork | 649287100 bytes, 3.3 s |
