# 13. `ListNumbering::Ordered` and `Unordered`

Files: `crates/krilla/src/interchange/tagging/tag.rs`, `crates/krilla/src/interchange/tagging/fmt.rs`. Since `krilla-v0.8.2-reducto.1`.

Upstream: issue [#449](https://github.com/LaurenzV/krilla/issues/449) (PDF/UA-2) names these values and leaves them out of its branch.

## Why

PDF 2.0 adds two values to a list's `ListNumbering` attribute, for a list that is ordered or
unordered with no stated label style. pdf-writer has both. krilla 0.8.2 does not expose them, so
a caller has to name a style (`Disc`, `Decimal`) that it may not know.

## Patch

Two variants on `ListNumbering`, passed through to pdf-writer. There is no version check: a
caller that writes PDF 1.7 must not use them.

## Repro

```sh
cd patches/repro && cargo run --release -- list
```

| Build | Output |
|---|---|
| Upstream | does not compile with `ListNumbering::Ordered`; the repro falls back to `None` |
| This fork | `/ListNumbering /Ordered` |
