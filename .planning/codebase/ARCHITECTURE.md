---
last_mapped_commit: 66561293781f0af24fea5203650ea4d5b7f68563
last_mapped_at: 2026-12-01
---
# Architecture

## Application and window lifecycle

Slate UI is a single Rust binary. In `src/main.rs`, the demo registers `ScrollBar`, installs an initialization callback, and supplies a factory for `Box<dyn RenderSurface>`. In `src/application.rs`, `AppBuilder::run` moves the shared `SlateContext` and callbacks into `App` and enters winit's event loop.

The callback creates a native window and requests `MyWindow` as its content. `App::create_window` creates the surface, fills a new or vacant `AppWindow` slot, and immediately renders. The next call reaches the unfinished `AppWindow::set_window_content` in `src/window.rs`. This is the break between the hard-coded demo and the intended authoring workflow.

Each active slot holds a winit window ID, generation, surface, dimensions, and scale settings. The Skia backend owns the actual native window, GL context and GPU surface. `App::window_event` resolves the native ID by scanning the slots. Resize updates stored dimensions. Close drops the surface, and a subsequent destroy event clears the slot and can exit the event loop. Input and redraw events have empty handlers. `about_to_wait` calls render on every slot.

## Trait boundaries and drawing

| Contract | Current consumer and behavior |
|---|---|
| `Component` | `src/abstraction.rs` describes measure, arrange, and render, plus construction, child insertion and text assignment. `ScrollBar` implements layout and drawing. Its construction and content methods are stubs. |
| `Visual` and `Renderer` | `src/visuals/rectangle.rs` draws a rectangle through `&mut dyn Renderer`. The current renderer contract offers filled rectangles and translation. |
| `RenderSurface: Renderer` | A surface supplies its window ID, begins and ends a frame, and exposes a renderer. `src/renderers/skia/renderer.rs` implements it with Skia/OpenGL. |
| `Scalable` | `src/data/scale_scope.rs` converts pixel, unit and percentage lengths using the current extent and scale for each axis. |
| `ContextRegisterable` | The application builder calls a type's registration method. `ScrollBar` inserts its namespace and local name into the shared factory registry. |

`AppWindow::render` creates four scrollbars with different values, runs each through layout, and draws them directly. The scrollbars cache arrangement values for their draw call, but their instances are discarded at the end of each frame. The window has no field for a retained root component.

## SXML and MVVM

`src/sxml/parser.rs` stores constructors in a `BTreeMap` keyed by namespace and name. The parser is shaped to build a hierarchy with a stack of boxed components. Component lookup and construction are unfinished, and the window path never calls the parser. The SXML files under `src/samples/` describe a custom component, a bound text value and a button callback. The corresponding Rust code is empty or commented out. No property observation or command dispatch currently connects them.

## Design context

`ReadMe.md` describes stateful composition, primitive priority, measurement flowing up, arrangement flowing down, and pre-render/render/post-render hooks. The first sketch explores the relationship between visual components, containers, and backend drawing commands. The second explores a shared application context that dispatches native events to independently operating windows. These sources leave the storage and traversal representation open. The first milestone will exercise the boundaries with a working SXML example backed by public Rust traits.
