# 10. The PDF 2.0 namespace is `http://iso.org/pdf2/ssn`

File: `crates/krilla/src/serialize.rs`. Since `krilla-v0.8.2-reducto.1`.

Upstream: fixed in [pdf-writer #85](https://github.com/typst/pdf-writer/pull/85), which krilla `main` pins. Drop on a rebase past it.

## Bug

pdf-writer 0.15.0, which krilla 0.8.2 uses, writes the standard structure namespace for PDF 2.0
as `https://www.iso.org/pdf2/ssn`. ISO 32000-2, 14.8.6 names `http://iso.org/pdf2/ssn`.

## Patch

krilla writes the namespace name itself and no longer calls `pdf_2_ns()`.

## Repro

```sh
cd patches/repro && cargo run --release -- note
```

A tagged PDF 2.0 file:

| Build | Output |
|---|---|
| Upstream | `/NS (https://www.iso.org/pdf2/ssn)` |
| This fork | `/NS (http://iso.org/pdf2/ssn)` |
