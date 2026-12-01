---
last_mapped_commit: 66561293781f0af24fea5203650ea4d5b7f68563
last_mapped_at: 2026-12-01
---
# Testing baseline

## Verified on 2026-12-01

The following checks ran against source commit `6656129` on Windows (`x86_64-pc-windows-msvc`, Rust 1.93.0-nightly) using the existing local lockfile.

| Command | Observed outcome |
| --- | --- |
| `cargo build --locked` | Default Skia/GL binary compiled with 75 warnings. |
| `cargo test --locked` | Six tests passed, zero failed. The test target compiled with 74 warnings. |
| `cargo check --locked --no-default-features` | Failed. `src/main.rs` and `src/application.rs` import `SkiaRenderer` unconditionally. `src/components/scrollbar.rs` imports `glutin` when that optional dependency is disabled. |

`src/color.rs` contains all six tests. They check extraction of red, green, blue and alpha channels and RGB conversions. The harness does not run `main` or create a window. On the normal startup path, successful window creation leads to `AppWindow::set_window_content`, whose body is `todo!()` in `src/window.rs`. A successful build or color test does not exercise that path.

## Continuous integration

`.github/workflows/rust.yml` defines an `ubuntu-latest` job for pushes and pull requests targeting `master`. It runs `cargo build --verbose` followed by `cargo test --verbose`, both with default features. The local verification above covers Windows. The workflow definition supplies no observed Linux result for this analysis.

## Coverage gaps relevant to the milestone

| Area | Behavior to exercise |
| --- | --- |
| Component layout and rendering | Record calls through a test renderer for nested components. Exercise non-square sizes, scaling, and resize to zero before a valid resize. |
| Window lifecycle | Route events to independent roots and handle an event for a closed window. Exercise missing surfaces and backend failures. |
| SXML | Parse a nested element and a self-closing leaf. Cover malformed markup, unknown components and rejected attributes or children. |
| MVVM | Drive a command on a view model in a headless test, then verify that the bound view reflects the change. |

There is no benchmark target or automated GUI test in this checkout. Rendering and usability claims need a representative working sample before comparisons are meaningful.
