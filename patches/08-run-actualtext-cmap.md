# 8. A span over a whole run leaves its first glyph out of the CMAP

File: `crates/krilla/src/text/group.rs`. Since `krilla-v0.8.2-reducto.1`.

Upstream: not proposed. It changes what upstream does for complex scripts; see below.

## Why

Cambria splits a precomposed letter such as ú into a base glyph and a mark. krilla wraps each
such cluster in its own `ActualText` span. The span ends at the zero-width mark, readers see a
gap before the next glyph and put a space there: `pdftotext` gave `ú častníci` for `účastníci`.

Our caller avoids this by giving every glyph of such a run the text range of the whole run, so
that krilla writes one `ActualText` span for the run. Upstream then maps the first glyph of the
span to the text of the whole run in the font's CMAP.

## Patch

When the next glyph has the same text range and the range holds more than one character, the
glyph gets no CMAP entry; `ActualText` carries the text. With codepoint mappings required (a
validator that asks for them, or [patch 15](15-map-every-glyph.md)) the entry is still written.

This also applies to a real cluster of several glyphs and several characters, such as a
Devanagari conjunct: its first glyph loses the entry that upstream gives it. A reader that
ignores `ActualText` then gets no text from the CMAP for that cluster. Upstream's `text_complex` snapshots
show the difference.

## Repro

```sh
cd patches/repro && cargo run --release -- run
```

Two glyphs that both claim the text `ab`:

| Build | CMAP | Content |
|---|---|---|
| Upstream | `<0001> <00610062>` | `/ActualText (ab)` |
| This fork | no entry | `/ActualText (ab)` |
| This fork, `map_every_glyph` | `<0001> <00610062>`, `<0002> <00610062>` | `/ActualText (ab)` |
