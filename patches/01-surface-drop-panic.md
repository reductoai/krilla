# 1. A panic with pushes open aborts the process

File: `crates/krilla/src/surface.rs`. Since `krilla-v0.8.2-reducto.1`.

Upstream: not reported. Reproduces on `main` at `b34af92`.

## Bug

`Surface`'s `Drop` asserts that every push was popped and that no marked content is open. When
the caller's code, or krilla's, panics between a push and its pop, the surface drops during the
unwind and the assert panics again. Rust aborts on a panic inside a destructor that runs for an
unwind, so `catch_unwind` never returns and a host that isolates one document per call loses the
whole process.

## Patch

The three asserts run only when `std::thread::panicking()` is false. A forgotten `pop` still
panics as before.

## Repro

```sh
cd patches/repro && cargo run --release -- drop
```

It opens a surface, calls `push_transform` and panics inside `catch_unwind`.

| Build | Output |
|---|---|
| Upstream | `panic in a destructor during cleanup`, exit 134 |
| This fork | `caught: true`, exit 0 |
