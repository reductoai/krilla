# 3. An image that does not decode fails the whole document

File: `crates/krilla/src/graphics/image.rs`. Since `krilla-v0.8.2-reducto.1`.

Upstream: by design: the decode is deferred so that it can run in parallel. Same on `main` at `b34af92`.

## Why

`Image::from_png` and its siblings read the header and defer the pixels. A file whose header
reads but whose pixels do not (a truncated PNG) is accepted, and the error comes from
`Document::finish`, which then returns no PDF. Our caller wants to leave out the one picture and
keep the document.

## Patch

`Image::from_*` waits for the decode and returns its error. The cost: with the `rayon` feature
on, images decode one at a time, where upstream decodes them in parallel.

## Repro

```sh
cd patches/repro && cargo run --release -- png
```

It cuts a PNG to two thirds of its bytes and draws it.

| Build | Output |
|---|---|
| Upstream | `from_png: Ok`, then `finish: Err(Image(.., "unexpected end of file"))` |
| This fork | `from_png: Err("unexpected end of file")` |
