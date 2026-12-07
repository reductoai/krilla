# 4. The alpha plane is split into preallocated buffers

File: `crates/krilla/src/graphics/image.rs`. Since `krilla-v0.8.2-reducto.1`.

Upstream: not proposed.

## Why

An RGBA or gray-alpha bitmap is split into a colour plane and an alpha plane with one `push` per
pixel. The patch came with the change that moved picture encoding into our engine, which also
runs as WebAssembly.

## Patch

Both planes are allocated at their final size and filled through `chunks_exact_mut`. The bytes
written are the same.

## Repro

```sh
cd patches/repro && cargo run --release -- alpha
```

It embeds a 4000 x 4000 RGBA PNG and prints the size, a checksum and the time.

| Build | Output |
|---|---|
| Upstream | `64011937 bytes, checksum 4ba486d0f68bf5c6`, about 0.9 s |
| This fork | the same bytes and checksum, about 0.9 s |

On a native release build (macOS, arm64) the time does not change. The WebAssembly build was not
measured for this note.
