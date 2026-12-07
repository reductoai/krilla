# 12. A `Note` is an `FENote` in PDF 2.0

File: `crates/krilla/src/interchange/tagging/mod.rs`. Since `krilla-v0.8.2-reducto.1`.

Upstream: listed in issue [#449](https://github.com/LaurenzV/krilla/issues/449) (PDF/UA-2).

## Why

The PDF 2.0 namespace has no `Note`; `FENote` takes its place. krilla 0.8.2 writes `Tag::Note`
as `/S /Note` with no namespace in every version, which is the PDF 1.7 element. PDF/UA-2
does not allow it (8.2.5.14), and we write PDF/UA-2.

## Patch

For PDF 2.0, `Tag::Note` is written as `FENote` in the PDF 2.0 namespace. Earlier versions
keep `Note`.

## Repro

```sh
cd patches/repro && cargo run --release -- note
```

```sh
cargo run --release -- note17   # the same tree as PDF 1.7
```

| Build | PDF 2.0 | PDF 1.7 |
|---|---|---|
| Upstream | `/S /Note` | `/S /Note` |
| This fork | `/S /FENote` with `/NS 3 0 R` | `/S /Note` |
