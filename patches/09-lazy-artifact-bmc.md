# 9. An artifact's `BMC` is written once something paints inside it

File: `crates/krilla/src/content.rs`. Since `krilla-v0.8.2-reducto.1`.

Upstream: not a bug: an empty pair is valid. Not proposed.

## Why

`start_tagged(ContentTag::Artifact(..))` writes `/Artifact BMC` at once. A caller that opens an
artifact around something that turns out to draw nothing leaves an empty `BMC`/`EMC` pair in the
content stream.

## Patch

A `BMC` (marked content with no property list) is held back until the first operator that
follows it. If none does, `end_marked_content` writes nothing. Every write to the content stream
goes through `ContentBuilder::out`, which emits the pending `BMC` first. Marked content with
properties (`BDC`) is written at once, as before.

## Repro

```sh
cd patches/repro && cargo run --release -- artifact
```

An artifact that is opened and closed with nothing inside, then a path:

| Build | Output |
|---|---|
| Upstream | `/Artifact BMC`, `EMC` |
| This fork | neither |
