# 15. `map_every_glyph` maps each glyph to text with no validator

Files: `crates/krilla/src/serialize.rs`, `crates/krilla/src/content.rs`. Since `krilla-v0.8.2-reducto.1`.

Upstream: part of issue [#449](https://github.com/LaurenzV/krilla/issues/449) (PDF/UA-2).

## Why

PDF/UA asks that every glyph maps to Unicode. krilla does that when a validator requires
codepoint mappings (`requires_codepoint_mappings`). No validator covers PDF/UA-2, so a PDF/UA-2
writer cannot turn it on.

## Patch

`SerializeSettings::map_every_glyph`, off by default. When on, the glyph spanner behaves as it
does under such a validator: every glyph of a cluster gets a CMAP entry.

## Repro

```sh
cd patches/repro && cargo run --release -- run
```

Two glyphs of one cluster with the text `ab`, on this fork:

| `map_every_glyph` | CMAP |
|---|---|
| `false` | no entry (see [patch 8](08-run-actualtext-cmap.md)) |
| `true` | `<0001> <00610062>`, `<0002> <00610062>` |
