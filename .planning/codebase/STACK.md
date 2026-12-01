---
last_mapped_commit: 66561293781f0af24fea5203650ea4d5b7f68563
last_mapped_at: 2026-12-01
---
# Technology stack

## Build and entry point

`Cargo.toml` defines `slate-ui` 0.1.0, a single Rust 2018 binary. `cargo metadata --no-deps` lists `src/main.rs` as the only target. Component, application and renderer modules live inside that binary. A consumer crate currently has no library target to import.

## Runtime dependencies

| Responsibility | Crates and declared versions | Where they are used |
| --- | --- | --- |
| Desktop lifecycle and input | `winit` 0.30.5 | `src/application.rs` implements `ApplicationHandler` and associates native window IDs with window state. |
| Native rendering | `skia-safe` 0.80.1, `glutin` 0.32.1, `glutin-winit` 0.5.0, `gl` 0.14.0 | `src/renderers/skia/renderer.rs` creates the native window and GL context/surface, wraps the framebuffer for Skia, draws and presents. |
| Markup | `fast-xml` 0.23.1 | `src/sxml/parser.rs` reads XML events. Registration exists and component construction from markup is a stub. |
| Logging | `log` 0.4.22, `simple_logger` 5.0.0 | `src/main.rs` initializes logging. The application handler logs event and window activity. |

The manifest also declares `config` 0.14.1. The source has no application configuration loader using this crate.

## Features and reproducibility

`skia-gl` is the default backend. The module gates in `src/renderers.rs` mention `skia-d3d`, but the manifest declares no such feature. The executable selects `SkiaRenderer` explicitly. The existing `Renderer` and `RenderSurface` traits in `src/abstraction.rs` are the starting points for substituting a backend.

The checkout contains a local `Cargo.lock` ignored by `.gitignore`. A fresh clone resolves dependencies from the manifest. The repository has no toolchain pin. For the verified build environment and commands, see [Testing](TESTING.md).
