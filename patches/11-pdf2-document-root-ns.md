# 11. The root `Document` element is in the PDF 2.0 namespace

File: `crates/krilla/src/interchange/tagging/mod.rs`. Since `krilla-v0.8.2-reducto.1`.

Upstream: fixed on `main` by [#450](https://github.com/LaurenzV/krilla/pull/450). Drop on a rebase past it.

## Bug

In a PDF 2.0 file krilla 0.8.2 writes the root structure element as `/S /Document` with no
`/NS`. An element with no namespace belongs to the PDF 1.7 one. PDF/UA-2 asks for the root
`Document` of the PDF 2.0 namespace (8.2.5.2).

## Patch

For PDF 2.0 the root is written with `kind_2(StructRole2::Document, ssn)`. Earlier versions are
unchanged.

## Repro

```sh
cd patches/repro && cargo run --release -- note
```

| Build | Output |
|---|---|
| Upstream | `/S /Document` |
| This fork | `/S /Document` with `/NS 3 0 R` |
