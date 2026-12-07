# 14. `Metadata::pdfua` claims a PDF/UA part and revision

Files: `crates/krilla/src/interchange/metadata.rs`, `crates/krilla/src/chunk_container.rs`. Since `krilla-v0.8.2-reducto.1`.

Upstream: `main` has a setting for `DisplayDocTitle` ([#462](https://github.com/LaurenzV/krilla/pull/462)). The PDF/UA-2 claim is part of issue [#449](https://github.com/LaurenzV/krilla/issues/449).

## Why

krilla writes the `pdfuaid` claim and `DisplayDocTitle` only under its PDF/UA-1 validator, and
has no validator for PDF/UA-2. We write PDF/UA-2 (PDF 2.0) and check the result with veraPDF.

## Patch

`Metadata::pdfua(part, rev)` writes `pdfuaid:part` and `pdfuaid:rev` to the XMP packet and sets
`/DisplayDocTitle true` in the viewer preferences. It checks nothing: the caller answers for the
claim.

## Repro

```sh
cd patches/repro && cargo run --release -- pdfua
```

| Build | Output |
|---|---|
| Upstream | no `pdfuaid`, no `DisplayDocTitle` (the method does not exist) |
| This fork | `pdfuaid:part` 2, `pdfuaid:rev` 2024, `/DisplayDocTitle true` |
