---
last_mapped_commit: 66561293781f0af24fea5203650ea4d5b7f68563
last_mapped_at: 2026-12-01
---
# External Integrations

| Boundary | Integration in the checkout |
| --- | --- |
| Desktop events | `src/application.rs` implements winit's `ApplicationHandler` and manages windows by winit `WindowId` and app-local handles. The render-surface factory accepts an `ActiveEventLoop`. These native types are already part of the window/surface boundary in `src/abstraction.rs`. |
| GPU presentation | The default `skia-gl` Cargo feature enables `skia-safe`, `glutin` and `glutin-winit`. In `src/renderers/skia/renderer.rs`, the backend creates the native window and GL context, tries GLES on context creation failure, wraps the framebuffer as a Skia surface, submits drawing and swaps buffers. `Renderer` exposes rectangle drawing and translation. |
| XML input | `SlateXmlParser::parse` in `src/sxml/parser.rs` takes an in-memory string and reads events using `fast-xml`. The sample views are local files in `src/samples/`. Their namespace strings serve as component identifiers. The parser has no schema-fetching or binding service. |
| Logging | `src/main.rs` initializes `simple_logger`. The application reports lifecycle events and startup failures through the `log` facade. |
| Build and CI | `Cargo.toml` declares the Rust 2018 binary package. `.github/workflows/rust.yml` runs `cargo build --verbose` and `cargo test --verbose` on Ubuntu for pushes and pull requests targeting `master`. These jobs use the default backend configuration. |

## Boundaries for planning

- `src/renderers.rs` mentions `skia-d3d` and the renderer contains disabled raster/PNG code. Only `skia-gl` is declared as a backend in `Cargo.toml`. A monitor-free test of an application author's view model or component needs a path that avoids native window and GL initialization.
- The binary currently registers `ScrollBar` and passes a Rust sample type to `App::set_window_content`. `AppWindow::set_window_content` ends at a placeholder in `src/window.rs`. Connecting a registered type, parsed view, window root and renderer is necessary for the working SXML example.
