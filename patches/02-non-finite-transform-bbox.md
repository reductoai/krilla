# 2. A non-finite transform panics

File: `crates/krilla/src/graphics/graphics_state.rs`. Since `krilla-v0.8.2-reducto.1`.

Upstream: not reported. Reproduces on `main` at `b34af92`.

## Bug

`GraphicsStates::transform_bbox` unwraps `Rect::transform`, which returns `None` when the
result is not a valid rectangle. A matrix with a NaN or an infinite entry gets there. A zero
scale and a very large finite scale do not.

## Patch

It keeps the untransformed box instead. The box is then wrong for that content, so a caller
should still not pass such a matrix; the patch only turns the panic into a page that finishes.

## Repro

```sh
cd patches/repro && cargo run --release -- nan
```

It fills a rectangle under `Transform::from_row(NaN, 0, 0, 1, 0, 0)`.

| Build | Output |
|---|---|
| Upstream | `called Option::unwrap() on a None value` at `graphics_state.rs:249`, then the abort of [patch 1](01-surface-drop-panic.md) |
| This fork | `finished, 1528 bytes` |
