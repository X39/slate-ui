---
last_mapped_commit: 66561293781f0af24fea5203650ea4d5b7f68563
last_mapped_at: 2026-12-01
---
# Repository structure

The package root is `Cargo.toml`. Cargo discovers `src/main.rs` as the executable. Module declarations and re-exports live in sibling files such as `src/components.rs`. There is currently no `src/lib.rs` entry point for downstream crates.

| Path | Responsibility |
|---|---|
| `ReadMe.md` | Pre-alpha project intent and proposed component composition and rendering order. |
| `src/main.rs` | Demo bootstrap, logger, scrollbar registration, window content request, Skia surface factory. |
| `src/application.rs` | Application builder, shared context, event-loop integration, window slots, IDs, lifecycle and errors. |
| `src/window.rs` | Per-window size, scale settings, render surface and hard-coded demo drawing. Window content attachment is a stub. |
| `src/abstraction.rs` | Definitions for component, visual, renderer, render surface and registration traits. |
| `src/data/`, `src/color.rs` | Lengths, sizes, rectangles, orientation, scale conversions, and color values. Color unit tests live alongside the implementation. |
| `src/components/scrollbar.rs` | Registered control with implemented layout and rectangle-based drawing. |
| `src/components/button.rs` | Exploratory button using an older component signature. Its module declaration is commented out in `src/components.rs`. |
| `src/visuals/rectangle.rs` | Drawable rectangle primitive. Distinct from the geometry value in `src/data/rectangle.rs`. |
| `src/renderers/skia/renderer.rs` | Skia drawing, winit window creation through glutin, GL/Skia context setup, presentation. Feature selection begins in `src/renderers.rs`. |
| `src/sxml/parser.rs` | Namespace/name registry, factory closures and unfinished XML-to-component parsing. |
| `src/samples/MyWindow.{rs,sxml}`, `src/samples/MyComponent.{rs,sxml}` | Paired authoring sketches. The Rust demo names `MyWindow`, but neither SXML file is loaded by the current demo. |
| `.github/workflows/rust.yml` | Linux build and test commands on pushes and pull requests targeting `master`. |

For the first SXML milestone, the shortest path to trace is the sample markup, the registry and parser, window content attachment, and the `Component` and `Renderer` contracts. Changes to the native presentation layer belong under `src/renderers/`. A downstream-consumable API will also need a Cargo library entry point.
