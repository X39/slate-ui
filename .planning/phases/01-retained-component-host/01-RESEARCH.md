# Phase 1: Retained Component Host - Research

**Researched:** 2026-12-01
**Domain:** Retained Rust component tree, winit lifecycle, Skia/OpenGL surface ownership, and headless public-API verification
**Confidence:** HIGH

<user_constraints>
## User Constraints (from CONTEXT.md)

### Locked Decisions
### Public component contract
- D-01: The container measures, arranges and draws its own children. It can paint its background before its children and a border afterward. — **Reversibility:** costly — moving traversal into the host changes the implementation contract for external containers.

### Decided autonomously
- Use a recording renderer to observe nested draw order and primitive output.
- Exercise non-square dimensions to detect swapped layout axes.

### the agent's Discretion
No explicit discretion section appears in CONTEXT.md.

### Scope and Specifics
Mount an application-owned component in a single desktop window and test its layout and drawing headlessly.

Mount the external example's own root. Preserve it across redraw, resize and zero-size suspension.

### Deferred Ideas (OUT OF SCOPE)
SXML construction and MVVM belong to subsequent phases.
</user_constraints>

<phase_requirements>
## Phase Requirements

| ID | Description | Research Support |
|----|-------------|------------------|
| API-01 | An application target outside the library builds against its public API and mounts a component it implements itself, using only the traits needed for that component. | Introduce a library target, put the sample in a Cargo example target, and keep construction/SXML methods out of the Phase 1 component capability. |
| API-02 | A component author can verify measure, arrange and draw order for nested content with a recording renderer in a test that opens no native window. | Run tests in the example or a separate integration-test crate against a project-local recording renderer; assert the ordered rectangle stream and non-square geometry. |
| WIN-01 | A desktop application can mount its own root and see that content on the Skia surface. The root survives redraw and lays out correctly after a non-square resize. | Store one boxed root in the window slot, layout on positive-size changes, draw it only on `RedrawRequested`, and rebuild the size-bearing Skia target after backend resize. |
| WIN-02 | Closing a window, receiving a late event, or reusing its slot leaves other live content intact. A stale public handle cannot address the replacement window. | Resolve every public handle through both slot index and generation; make native late-event lookup non-fatal and add slot-reuse lifecycle tests. |
| WIN-03 | An application receives a diagnosable outcome for recoverable surface creation or presentation failures. Minimizing to zero drawable size and restoring the example has defined behavior. | Make create/resize/present fallible at the host boundary, preserve source errors, model zero size as suspension rather than failure, and inject a fake surface for deterministic error tests. |
</phase_requirements>

## Project Constraints (from AGENTS.md)

- Reuse the existing checkout. Creating a worktree or duplicate project directory requires explicit permission for that specific worktree or copy. [VERIFIED: AGENTS.md:1-5]
- Do not create or propose a Podman machine, VM, or equivalent environment unless the user explicitly instructs creation of that specific environment. [VERIFIED: AGENTS.md:3-5]
- Exercise public component traits from an application target outside the library. [VERIFIED: AGENTS.md:9-14]
- Keep view-model code usable in ordinary Rust tests and keep Skia, OS handles, and renderer lifetimes out of it. [VERIFIED: AGENTS.md:9-14 and .planning/PROJECT.md]
- Recoverable input, binding, and backend failures need actionable diagnostics; mounted content must be retained and idle/update work measured by the milestone. [VERIFIED: AGENTS.md:9-14]

## Summary

The phase should establish a real library boundary before adding more UI behavior. The current package has only a binary target, while the existing `Component` trait also requires SXML construction, text, and child-mutation methods. Its exact current contract includes `create_new_boxed`, `can_set_text`, `set_text`, `can_add_child`, `add_child`, `measure`, `arrange`, and `render`. [VERIFIED: src/abstraction.rs:58-68,98-98,119-119,136-136] Those SXML-facing members are outside Phase 1 and force an application-authored leaf to implement irrelevant methods. Make `src/lib.rs` the public boundary, leave the retained component capability focused on layout and drawing, and compile the application-owned sample as a Cargo example. Cargo documents that examples consume the package library's public API and that integration tests compile as separate crates with public-API access. [CITED: https://doc.rust-lang.org/cargo/reference/cargo-targets.html]

The retained host should be an event-driven state machine, not a reconstruction loop. The current window render path creates four new `ScrollBar` instances on every call and `about_to_wait` renders every slot. [VERIFIED: src/window.rs:71-122 and src/application.rs:407-412] Winit 0.30.5 explicitly says `about_to_wait` is not an ideal rendering driver and recommends rendering on `WindowEvent::RedrawRequested`; duplicate redraw requests are coalesced. [VERIFIED: local winit-0.30.5 registry source `src/application.rs`:117-123 and `src/event.rs`:430-437] Store `Option<Box<dyn Component>>` in the window slot, mount once, lay out after positive-size changes, request a redraw, and draw the same object on `RedrawRequested`.

Backend recovery needs to be part of the trait contract. The exact current surface methods are `start_rendering(&mut self)`, `renderer(&mut self) -> &mut dyn Renderer`, and `finish_rendering(&mut self)`, all infallible. [VERIFIED: src/abstraction.rs:8-17] Yet the Skia implementation ends presentation with `self.gl_surface.swap_buffers(&self.gl_context).unwrap();`. [VERIFIED: src/renderers/skia/renderer.rs:259-262] Glutin 0.32.1 declares `swap_buffers(...) -> Result<()>` and requires `NonZeroU32` dimensions for `resize`. [VERIFIED: local glutin-0.32.1 registry source `src/surface.rs`:56-60,78-92] Therefore zero width or height must suspend layout/presentation without calling backend resize, while a positive restore must resize the GL surface and recreate the size-bearing Skia wrapper before rendering. Skia's wrapper returns `Option<Surface>` when given a `BackendRenderTarget`, so wrapper recreation is also a fallible backend operation. [VERIFIED: local skia-safe-0.80.1 registry source `src/gpu/ganesh/surface_ganesh.rs`:105-125]

**Primary recommendation:** Create a public library plus example target, retain a boxed root per generation-checked window slot, drive frames from redraw events, and make surface create/resize/present return operation-tagged errors while treating zero size as a non-error suspended state.

## Architectural Responsibility Map

| Capability | Primary Tier | Secondary Tier | Rationale |
|------------|-------------|----------------|-----------|
| Application-owned component implementation | Example / consumer crate | Library public API | The consumer owns Root, Panel, and Zero; the library exposes only geometry, component, and renderer contracts. [VERIFIED: API-01 in .planning/REQUIREMENTS.md and Cargo target docs] |
| Child measure/arrange/draw traversal | Component tree | Host | D-01 assigns traversal and paint ordering to containers; the host invokes only the root. [VERIFIED: .planning/phases/01-retained-component-host/01-CONTEXT.md] |
| Root retention and window handles | Application host | Window slot registry | The host owns the mounted root and resolves opaque `(index, generation)` handles before mutation. The existing handle already contains those two fields but does not validate them. Exact definition: `pub struct AppWindowId { index: usize, pub generation: usize, }`. [VERIFIED: src/application.rs:153-156,267-270] |
| Native event routing | winit adapter | Retained window slot | Winit provides `WindowId` and lifecycle events; the adapter maps them to a live slot without exposing native IDs to components. [VERIFIED: src/application.rs:322-393] |
| Drawable resize and presentation | Skia/OpenGL surface | Host state machine | Glutin owns non-zero native buffer resize/present; Skia wraps the size-specific render target; the host decides suspension versus render. [VERIFIED: locked dependency sources cited above] |
| Headless draw verification | Cargo example/integration target | Recording renderer | A test-side renderer records public rectangle calls without creating a native window. [VERIFIED: API-02 and locked phase decision] |
| Diagnostic propagation | Host/backend boundary | Example main | Backend implementations preserve sources; the host adds the failed operation; the example prints the approved user-facing copy and exits cleanly. [VERIFIED: 01-UI-SPEC.md Copywriting Contract] |

## Standard Stack

### Core

| Library | Version | Published | Purpose | Why Standard |
|---------|---------|-----------|---------|--------------|
| Rust + Cargo | `rustc 1.93.0-nightly`, `cargo 1.93.0-nightly` in this environment | — | Library/example targets and built-in test harness | Reuse the verified project toolchain; do not make a toolchain upgrade part of Phase 1. [VERIFIED: local `rustc --version`, `cargo --version`] |
| `winit` | `0.30.5` | 2024-08-08 | Desktop event loop, client resize, redraw, close/destroy events | Locked project dependency; its 0.30 application model defines the correct lifecycle and redraw seam. [VERIFIED: Cargo.lock:2309-2313 and crates.io version API] |
| `glutin` | `0.32.1` | 2024-09-11 | OpenGL context, window surface resize, and buffer swap | Locked backend dependency already used by `SkiaRenderer`. [VERIFIED: Cargo.lock:654-658 and crates.io version API] |
| `glutin-winit` | `0.5.0` | 2024-06-08 | Winit/GL display construction bridge | Locked backend bridge already used in surface creation. [VERIFIED: Cargo.lock:679-683 and crates.io version API] |
| `skia-safe` | `0.80.1` | 2024-11-18 | Skia canvas and wrapped GL render target | Locked visible backend required by the milestone. [VERIFIED: Cargo.lock:1598-1602 and crates.io version API] |

### Supporting

| Library | Version | Purpose | When to Use |
|---------|---------|---------|-------------|
| Cargo example target | Built into Cargo | Compile and run the external application-owned sample against only public library items | Use for the visible retained counter and its component-contract tests. [CITED: https://doc.rust-lang.org/cargo/reference/cargo-targets.html] |
| Rust standard `Error` | Toolchain-provided | Typed operation error with `source()` chaining | Use for host/backend diagnostics; Phase 1 does not need a new error crate. [ASSUMED] |
| Project-local recording renderer | No package | Capture ordered logical rectangle operations | Use only in headless tests and example tests; keep it outside the production backend. [VERIFIED: locked phase decision] |

### Alternatives Considered

| Instead of | Could Use | Tradeoff |
|------------|-----------|----------|
| Cargo example target | New workspace consumer package | A workspace package proves a path dependency but adds manifest/repository structure without improving this phase's public-boundary proof; Cargo examples already use only the library public API. [CITED: https://doc.rust-lang.org/cargo/reference/cargo-targets.html] |
| Existing vector slots plus mandatory generation validation | New generational-arena dependency | A package could encode slot generations, but the current model already stores index and generation; central validation plus focused tests is smaller for one host registry. [VERIFIED: src/application.rs:153-170,225-260] |
| Typed in-project error enums | New error-derive dependency | A derive crate reduces boilerplate but is unnecessary for the three backend operations in scope. [ASSUMED] |

**Installation:** No new packages. Preserve the existing lockfile and versions. [VERIFIED: Cargo.toml:7-23 and Cargo.lock excerpts above]

## Package Legitimacy Audit

Not applicable: the recommended Phase 1 plan installs no external package. Existing locked crates were confirmed through `cargo tree --locked`, `cargo info`, the local registry sources, and the crates.io version API. [VERIFIED: commands run 2026-12-01]

## Architecture Patterns

### System Architecture Diagram

```text
Cargo example constructs Root once
          |
          v
App::create_window --------------------> surface create failure
          |                                      |
          v                                      v
opaque WindowHandle(index,generation)      HostError(CreateSurface, source)
          |
          v
App::mount(handle, Box<dyn Component>)
          |
          v
WindowSlot { generation, root, surface, size, state }
          |
          +-- public handle mutation --> validate index + generation
          |                                  | stale
          |                                  v
          |                             StaleHandle error
          |
winit WindowEvent::Resized(PhysicalSize<u32>)
          |
          +-- width == 0 || height == 0 --> SuspendedZeroSize
          |                                  (retain root, no resize/present)
          |
          +-- positive size --> surface.resize -> root.measure/arrange
          |                         | failure          |
          |                         v                  v
          |                  HostError(Resize, source) request_redraw
          |
winit WindowEvent::RedrawRequested
          |
          +-- suspended/closing/failed --> no-op
          |
          +-- drawable --> begin -> root.draw -> present
                                                 | failure
                                                 v
                                      HostError(Present, source)
```

The diagram is the recommended Phase 1 state flow. Its exact type and variant names are proposed, not existing API. [ASSUMED]

### Recommended Project Structure

```text
src/
├── lib.rs                    # public library boundary [ASSUMED]
├── abstraction.rs            # Component and Renderer capabilities [ASSUMED]
├── application.rs            # event adapter + public host API [ASSUMED]
├── window.rs                 # retained slot and lifecycle state [ASSUMED]
└── renderers/skia/renderer.rs# fallible GL/Skia surface [ASSUMED]
examples/
└── retained_counter/         # application-owned Root/Panel/Zero + visible main [ASSUMED]
tests/
└── retained_host.rs          # fake-surface lifecycle/error checks if not kept as unit tests [ASSUMED]
```

### Pattern 1: Public library plus consumer example

**What:** Add `src/lib.rs`, export the smallest stable modules, and make `src/main.rs` or the retained-counter example import `slate_ui::...` instead of redeclaring private modules. Cargo examples are application targets that can use the library's public API. [CITED: https://doc.rust-lang.org/cargo/reference/cargo-targets.html]

**When to use:** Use the example for both the visible counter and proof that application-owned components do not depend on private internals. Put headless `#[test]` cases in that target or a `tests/` target so the same component code is exercised without running `main`. [CITED: https://doc.rust-lang.org/cargo/reference/cargo-targets.html]

### Pattern 2: Separate retained component capability from future construction capability

**What:** The phase component trait should contain only layout and drawing. Move `create_new_boxed`, text assignment, child insertion, and registration behind later SXML-specific construction/factory contracts. The current trait's exact SXML-coupled methods are quoted here for the planner: `fn create_new_boxed() -> Box<dyn Component>`, `fn can_set_text(&self) -> bool`, `fn set_text(&mut self, text: String) -> Result<(), Box<dyn Error>>`, `fn can_add_child(&self) -> bool`, and `fn add_child(&mut self, child: Box<dyn Component>) -> Result<(), Box<dyn Error>>`. [VERIFIED: src/abstraction.rs:58-68]

**When to use:** Every external Root, Panel, and Zero implements the retained capability. Containers own and traverse their child boxes, exactly as D-01 requires. [VERIFIED: 01-CONTEXT.md]

**Recommended shape:** [ASSUMED]

```rust
// Proposed Phase 1 API; names are planner choices, not verified existing values. [ASSUMED]
pub trait Component {
    fn measure(&self, available: Size) -> Size;
    fn arrange(&mut self, bounds: Rect);
    fn draw(&self, renderer: &mut dyn Renderer);
}

pub trait Renderer {
    fn fill_rect(&mut self, rect: Rect, color: Color);
}
```

Use plain logical-pixel geometry in the public component/recording contract and perform drawable scaling inside the backend renderer once. This directly supports the UI specification's requirement that both renderers consume the same arranged geometry and conversion occur once. [VERIFIED: 01-UI-SPEC.md Layout and paint order]

### Pattern 3: Retained root and centralized handle resolution

**What:** A slot owns `root: Option<Box<dyn Component>>`; mounting replaces or sets it exactly once, while redraw only borrows it. Every method accepting a public handle must call one resolver that checks bounds, live state, and generation before returning the slot. [ASSUMED]

**Why now:** The current code constructs controls inside `render`, and `set_window_content` directly indexes `self.windows[app_window_id.index]` without checking the public `generation`. [VERIFIED: src/window.rs:71-121 and src/application.rs:267-270]

**Required state outcomes:** [ASSUMED]

| Operation | Success state | Recoverable failure state |
|-----------|---------------|---------------------------|
| Create surface | New live slot and fresh handle | No slot/handle allocated; caller still owns content not yet mounted |
| Mount root | Slot owns one root and requests redraw | Stale handle returns an error and does not touch any slot |
| Resize to zero | Same slot/root, `SuspendedZeroSize` | Not an error |
| Restore positive size | Surface resized/re-wrapped, same root re-laid out | Slot/root retained but rendering marked failed; operation and source returned |
| Present | Same live slot/root | Slot/root retained but rendering marked failed; operation and source returned; example reports and exits |
| Close/destroy | Slot moves through closing to vacant | Late native events are ignored/logged and cannot select a replacement slot |

### Pattern 4: Redraw-driven surface state machine

**What:** Create the first window/surface from `ApplicationHandler::resumed`, request redraw after mount and positive resize, and render only on `WindowEvent::RedrawRequested`. Winit recommends creation after the first `Resumed`, discourages rendering from `about_to_wait`, and documents request-driven redraw as the strongly encouraged path. [VERIFIED: local winit-0.30.5 registry source `src/application.rs`:25-31,117-123 and `src/window.rs`:569-600]

**When to use:** Always for the visible host. A zero-sized `PhysicalSize<u32>` updates state but must not be converted to `NonZeroU32`, passed to glutin resize, or presented. Positive restore executes resize before layout/draw. [VERIFIED: winit `src/event.rs`:160-161 and glutin `src/surface.rs`:78-92]

### Pattern 5: Operation-tagged backend errors with source chaining

**What:** Return a concrete host error that names create, resize/re-wrap, or present and exposes the backend error as `source()`. The approved copy requires the failed operation and backend reason. [VERIFIED: 01-UI-SPEC.md Copywriting Contract]

**Recommended shape:** [ASSUMED]

```rust
// Proposed names and variants. [ASSUMED]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BackendOperation {
    CreateSurface,
    ResizeSurface,
    PresentFrame,
}

#[derive(Debug)]
pub struct BackendError {
    pub operation: BackendOperation,
    source: Box<dyn std::error::Error + Send + Sync>,
}
```

The backend trait must expose failure at least from creation, positive resize/re-wrap, and presentation. Do not retain an infallible `finish_rendering` while calling a fallible `swap_buffers` underneath. [VERIFIED: src/abstraction.rs:8-17; src/renderers/skia/renderer.rs:259-262; glutin `src/surface.rs`:56-60]

### Anti-Patterns to Avoid

- **Host traversal of children:** Violates D-01 and makes external container semantics depend on host internals. [VERIFIED: 01-CONTEXT.md]
- **Rebuilding components in `render`:** Destroys root identity and later blocks bound state retention. The current scrollbar loop does this on every frame. [VERIFIED: src/window.rs:71-121]
- **Rendering from `about_to_wait`:** Produces work on unrelated wakeups and conflicts with winit guidance. [VERIFIED: src/application.rs:407-412 and winit `src/application.rs`:117-123]
- **Direct vector indexing from a public handle:** Bounds can panic and generation can be ignored, allowing a stale handle to reach a replacement. Current `set_window_content` directly indexes by `index`. [VERIFIED: src/application.rs:267-270]
- **Treating unknown native events as fatal:** The current `NotFound` branch stores an application error and exits. A late event must instead be harmless for WIN-02. [VERIFIED: src/application.rs:349-355 and WIN-02]
- **Passing zero to `NonZeroU32::new(...).unwrap()`:** The current surface creation does exactly this for width and height; minimizing can make zero a normal lifecycle state. [VERIFIED: src/renderers/skia/renderer.rs:166-171 and glutin resize signature]
- **Resizing GL without rebuilding the Skia wrapper:** The wrapped Skia surface was created from a backend target containing the original dimensions. [VERIFIED: src/renderers/skia/renderer.rs:217-235 and skia-safe wrapper source]
- **Axis reuse or swaps:** Current `scale_scope` passes height as width and width as height; `window_size_in_pixels` returns width twice. Exact expressions are `ScaleScope::new(self.window_height_px, self.window_width_px, ...)` and `Size::new_pixels(self.window_width_px, self.window_width_px)`. [VERIFIED: src/window.rs:49-60]
- **`expect`/`unwrap` on recoverable backend paths:** Current presentation unwraps, size conversion expects, GL procedure name creation unwraps, and `main` ends with `expect("UI application error")`. [VERIFIED: src/renderers/skia/renderer.rs:189-193,217-221,259-262 and src/main.rs:43-46]

## Don't Hand-Roll

| Problem | Don't Build | Use Instead | Why |
|---------|-------------|-------------|-----|
| External-consumer proof | Duplicate repository or copied project | Cargo library + example/integration target | Cargo guarantees the target sees only public library API; no copied checkout is needed. [CITED: https://doc.rust-lang.org/cargo/reference/cargo-targets.html] |
| Frame scheduling | Custom loop in `about_to_wait` | `request_redraw` + `RedrawRequested` | Winit integrates these events with the OS draw cycle and coalesces duplicates. [VERIFIED: winit-0.30.5 `src/window.rs`:569-600 and `src/event.rs`:430-437] |
| Recording backend | Pixel framebuffer or image diff harness | Small `Vec<DrawOp>` renderer | Phase 1 needs deterministic primitive order and geometry, not raster equivalence. [VERIFIED: locked phase decision and API-02] |
| Error formatting | String-only errors that discard cause | Concrete operation enum + standard `Error::source` | Caller needs the operation and backend reason independently. [VERIFIED: 01-UI-SPEC.md Copywriting Contract] |
| Stale-handle access | Ad hoc checks at each call site | One index+generation resolver | Central validation prevents an unchecked call site from reaching a reused slot. [VERIFIED: existing handle fields in src/application.rs:153-156] |

**Key insight:** The host should own lifecycle and scheduling, while the component tree owns composition and traversal. Keeping that boundary crisp satisfies the locked container decision and makes the same sample directly testable with a recording renderer.

## Common Pitfalls

### Pitfall 1: A library target exists, but the sample still uses private modules

**What goes wrong:** API-01 appears satisfied while `src/main.rs` continues declaring `mod abstraction;` and compiling inside the same binary crate. [VERIFIED: src/main.rs:7-16]

**How to avoid:** Export the intended modules from `src/lib.rs`; make the example use `use slate_ui::...`; add a check that compiles the example and a headless target with no default backend features. [ASSUMED]

**Warning signs:** The example imports `crate::...`, or moving it under `examples/` breaks due to private items.

### Pitfall 2: Generation exists but is decorative

**What goes wrong:** Slot reuse increments generation, but callers index directly and never compare it. This is the present state. [VERIFIED: src/application.rs:225-240,267-270]

**How to avoid:** Keep both handle fields private, make the handle copyable/opaque, and route mount/close/query through the central resolver. [ASSUMED]

**Warning signs:** Any `windows[handle.index]` outside the resolver, or tests that only check native `WindowId` routing.

### Pitfall 3: Zero size is handled after backend conversion

**What goes wrong:** `NonZeroU32::new(0).unwrap()` panics before the host can suspend. [VERIFIED: src/renderers/skia/renderer.rs:166-171]

**How to avoid:** Branch on the raw `PhysicalSize<u32>` first. Store zero size, retain root and surface, skip layout/draw/present, and run resize/re-wrap only after both restored dimensions are positive. [VERIFIED: WIN-03 and glutin `src/surface.rs`:78-92]

**Warning signs:** `NonZeroU32` creation in event routing or an error diagnostic on ordinary minimize.

### Pitfall 4: GL surface resize does not update Skia's size-bearing target

**What goes wrong:** Drawing continues against a wrapper constructed for the initial dimensions, causing wrong clipping, stale geometry, or backend failure after restore. The current renderer constructs its backend target once. [VERIFIED: src/renderers/skia/renderer.rs:166-235]

**How to avoid:** Put GL resize and Skia target recreation in one backend method that either commits the complete new drawable state or returns an error. [ASSUMED]

**Warning signs:** `gl_surface.resize(...)` appears without a nearby `make_gl(...)` and `wrap_backend_render_target(...)` replacement.

### Pitfall 5: Error propagation identifies only a generic failure

**What goes wrong:** `Box<dyn Error>` or a generic `Error` variant loses which host operation failed; `unwrap` bypasses the caller entirely. The existing `AppErrors` exact variants are `Error`, `WinitEventLoopError`, `MaxWindowCountReached`, `WindowEventIssuedButNoAssociatedWindowCouldBeFound`, and `RenderSurfaceCreationFailed`. [VERIFIED: src/application.rs:16-23]

**How to avoid:** Add stable operation context at the host boundary, preserve source chaining, and test the rendered diagnostic contains the operation and fake backend cause. [ASSUMED]

**Warning signs:** Assertions compare only `is_err()`, or backend errors are formatted into a string before reaching the host.

### Pitfall 6: Non-square tests assert only size, not coordinates and order

**What goes wrong:** Swapped width/height can survive if the test checks only that some rectangles were emitted. The current code contains two independent axis mistakes. [VERIFIED: src/window.rs:49-60]

**How to avoid:** Assert the full ordered `DrawOp` sequence for 480×320 and 320×480, including panel origin/extent, numeral strokes, and inset outline; add a narrow positive extent case. [VERIFIED: 01-UI-SPEC.md Layout and paint order]

## Code Examples

### Recording renderer contract test

```rust
// Proposed test API and names. Geometry expectations come from 01-UI-SPEC.md. [ASSUMED]
#[derive(Debug, PartialEq)]
enum DrawOp {
    FillRect { rect: Rect, color: Color },
}

#[derive(Default)]
struct RecordingRenderer(Vec<DrawOp>);

impl Renderer for RecordingRenderer {
    fn fill_rect(&mut self, rect: Rect, color: Color) {
        self.0.push(DrawOp::FillRect { rect, color });
    }
}

#[test]
fn portrait_layout_keeps_axes_and_nested_paint_order() {
    let mut root = CounterRoot::new();
    let viewport = Rect::new(0.0, 0.0, 320.0, 480.0);
    root.measure(viewport.size());
    root.arrange(viewport);

    let mut renderer = RecordingRenderer::default();
    root.draw(&mut renderer);

    // Assert, in order: root background, panel fill, four zero strokes,
    // then four inset outline sides. Assert panel x=24, y=160, w=272, h=160.
}
```

The portrait panel values `x=24`, `y=160`, `width=272`, and `height=160`, plus the required draw order, are verbatim acceptance values from the approved UI specification. [VERIFIED: .planning/phases/01-retained-component-host/01-UI-SPEC.md Layout and paint order]

### Winit event-driven redraw

```rust
// Pattern adapted to the project from winit 0.30.5 official API docs. [CITED: https://docs.rs/winit/0.30.5/winit/window/struct.Window.html#method.request_redraw]
match event {
    WindowEvent::Resized(size) => host.resize(window_id, size)?,
    WindowEvent::RedrawRequested => host.redraw(window_id)?,
    WindowEvent::CloseRequested => host.close(window_id),
    _ => {}
}
```

The exact winit event variants shown are present in the locked 0.30.5 source: `Resized(PhysicalSize<u32>)`, `CloseRequested`, and `RedrawRequested`. [VERIFIED: local winit-0.30.5 registry source `src/event.rs`:160-161,195-201,430-437]

### Positive-size backend resize guard

```rust
// Proposed project wrapper; NonZeroU32 requirement is verified in glutin 0.32.1. [ASSUMED]
fn resize_drawable(&mut self, width: u32, height: u32) -> Result<(), BackendError> {
    let (Some(width), Some(height)) = (NonZeroU32::new(width), NonZeroU32::new(height)) else {
        return Ok(()); // host records zero-size suspension and does not present
    };

    self.gl_surface.resize(&self.gl_context, width, height);
    self.rebuild_skia_surface(width.get(), height.get())?;
    Ok(())
}
```

## State of the Art

| Current Approach | Recommended Phase 1 Approach | Evidence | Impact |
|------------------|------------------------------|----------|--------|
| Create surface during `NewEvents(StartCause::Init)` callback | Initialize window/graphics after first `Resumed` | Winit 0.30.5 recommends creation after `Resumed`. [VERIFIED: winit `src/application.rs`:25-31] | Correct lifecycle seam and fewer platform assumptions. |
| Render every slot from `about_to_wait` | Request and service `RedrawRequested` | Winit says `about_to_wait` is not ideal for rendering. [VERIFIED: winit `src/application.rs`:117-123] | Bounded idle work and natural path toward PERF-01. |
| Recreate controls inside every frame | Retain one boxed application root per slot | Current reconstruction is visible in `AppWindow::render`. [VERIFIED: src/window.rs:71-121] | Preserves root identity across redraw, resize, and later MVVM updates. |
| Infallible `finish_rendering` plus `swap_buffers(...).unwrap()` | Fallible operation-tagged present | Glutin returns `Result<()>`. [VERIFIED: glutin `src/surface.rs`:56-60] | Recoverable presentation failure reaches the caller. |
| Width/height stored as `usize` and inconsistently mapped | Take winit `PhysicalSize<u32>`, branch zero, derive logical geometry deliberately | Winit resize payload is `PhysicalSize<u32>`; current axes are swapped/reused. [VERIFIED: winit `src/event.rs`:160-161 and src/window.rs:49-60] | Eliminates axis and zero-conversion panics. |

**Deprecated/outdated in this code path:**

- `HasRawWindowHandle` is deprecated in the current build in favor of `HasWindowHandle`; the local test run emitted the compiler deprecation warning at `src/renderers/skia/renderer.rs:24,137`. [VERIFIED: `cargo test --locked` output 2026-12-01]
- Rendering from `about_to_wait` conflicts with the locked winit 0.30.5 guidance. [VERIFIED: winit `src/application.rs`:117-123]

## Assumptions Log

| # | Claim | Section | Risk if Wrong |
|---|-------|---------|---------------|
| A1 | The recommended public geometry/API names (`Size`, `Rect`, `fill_rect`) and exact method signatures are planner choices. | Architecture Patterns / Code Examples | Naming may change, but the public-boundary and logical-geometry requirements remain. |
| A2 | The proposed file paths under `examples/` and `tests/` are the best organization. | Recommended Project Structure | Planner may choose example-local tests or integration tests; it must still prove public-only access and same component behavior. |
| A3 | A backend resize/present failure should retain the root, mark rendering failed, propagate the error, and let this sample exit cleanly. | Retained state outcomes | The UI spec locks clean sample exit but does not fully specify reusable-host recovery after the returned error. |
| A4 | No error-derive or slot-map package is needed for Phase 1. | Standard Stack / Alternatives | Boilerplate may grow, but introducing a package would require legitimacy review and is not justified by current scope. |
| A5 | The exact proposed error type and variants (`BackendOperation`, `CreateSurface`, `ResizeSurface`, `PresentFrame`) are suitable public names. | Backend errors | Public naming is costly to change; planner should confirm naming while preserving operation/source semantics. |

## Open Questions (RESOLVED)

Decision: resize or presentation failure is terminal for the supported sample, as approved in 01-UI-SPEC.md. Creation failure returns directly to the caller. The application can launch again to retry.

1. **Should a reusable host permit retry after resize/present failure, or is a terminal failed surface sufficient for v0.1?**
   - What we know: The approved sample reports create/present errors and exits cleanly; zero size is a separate recoverable suspension path. [VERIFIED: 01-UI-SPEC.md]
   - What's unclear: Whether the public library contract promises backend retry without recreating the window.
   - Recommendation: For Phase 1, retain the root, mark the surface failed, return the operation/source, and let the sample exit. Document retry as not promised; do not silently continue rendering. [ASSUMED]

Decision: keep recording tests with the visible example. Library unit tests cover slot and surface state.

2. **Where should the headless tests live while reusing exactly the visible example components?**
   - What we know: Cargo examples and integration tests both consume only public library API; integration tests are definitely separate crates. [CITED: https://doc.rust-lang.org/cargo/reference/cargo-targets.html]
   - What's unclear: Whether the team prefers tests inside an explicitly configured example target or a `tests/` crate sharing an example support module.
   - Recommendation: Prefer tests in the example target if that keeps one source of truth; otherwise path-share a component module into one integration test. Do not duplicate Root/Panel/Zero. [ASSUMED]

## Environment Availability

| Dependency | Required By | Available | Version | Fallback |
|------------|------------|-----------|---------|----------|
| Rust compiler | All implementation/tests | ✓ | `1.93.0-nightly (b33119ffd 2025-12-04)` | No phase-local fallback; preserve baseline. [VERIFIED: local command] |
| Cargo | Build/example/tests | ✓ | `1.93.0-nightly (bd979347d 2025-12-02)` | No phase-local fallback. [VERIFIED: local command] |
| Locked crates | Default build/test | ✓ | winit 0.30.5, glutin 0.32.1, glutin-winit 0.5.0, skia-safe 0.80.1 | Existing Cargo cache/lockfile. [VERIFIED: Cargo.lock line ranges above] |
| Windows Skia/OpenGL visible surface | Manual WIN-01/WIN-03 UAT | Not probed | — | Recording renderer and fake surface cover headless logic, but cannot prove visible output. [VERIFIED: no GUI launch performed during research] |
| Built-in Rust test harness | Validation | ✓ | Toolchain-provided | None needed. `cargo test --locked` passed 6 tests. [VERIFIED: local test run 2026-12-01] |

**Missing dependencies with no fallback:** None identified for implementation; visible Skia behavior still requires end-of-phase manual UAT on this machine. [VERIFIED: environment audit]

**Missing dependencies with fallback:** None. The unprobed native surface is an execution verification item, not a missing package. [VERIFIED: environment audit]

## Validation Architecture

### Test Framework

| Property | Value |
|----------|-------|
| Framework | Rust built-in `libtest` via Cargo [VERIFIED: current repository and Cargo docs] |
| Config file | `Cargo.toml`; no separate test config [VERIFIED: repository inventory] |
| Current quick run command | `cargo test --locked` (6 color tests pass; 74 warnings) [VERIFIED: local run 2026-12-01] |
| Phase quick run command | `cargo test --locked --no-default-features --example retained_counter` [ASSUMED] |
| Full suite command | `cargo test --locked --all-targets` [ASSUMED] |

The current package has only a binary target and no `tests/` or example target. [VERIFIED: `cargo metadata --locked --no-deps` and repository inventory] `cargo test --locked --no-default-features` is known to fail because backend imports are not feature-gated, so Wave 0 must create the library boundary and correct feature gates before the headless target can be a reliable fast check. [VERIFIED: .planning/codebase/TESTING.md and current source imports]

### Phase Requirements → Test Map

| Req ID | Behavior | Test Type | Automated Command | File Exists? |
|--------|----------|-----------|-------------------|-------------|
| API-01 | Consumer target implements/mounts application-owned components through public items only | compile + example test | `cargo check --locked --example retained_counter` | ❌ Wave 0 [ASSUMED] |
| API-02 | Measure/arrange and exact nested draw order at landscape, portrait, and narrow positive sizes | headless example/integration test | `cargo test --locked --no-default-features --example retained_counter` | ❌ Wave 0 [ASSUMED] |
| WIN-01 | Same root identity across redraw and non-square resize; visible Skia output | unit/integration + manual UAT | `cargo test --locked retained_root_survives_redraw_and_resize` | ❌ Wave 0 [ASSUMED] |
| WIN-02 | Close/late event/slot reuse isolation and stale handle rejection | host state unit tests | `cargo test --locked window_lifecycle` | ❌ Wave 0 [ASSUMED] |
| WIN-03 | Create/resize/present errors expose operation+cause; zero size suspends and restore resumes same root | fake-surface unit tests + manual minimize/restore | `cargo test --locked backend_failure` and `cargo test --locked zero_size` | ❌ Wave 0 [ASSUMED] |

### Sampling Rate

- **Per task commit:** Run the narrow example or lifecycle test target affected by the task; keep each under 30 seconds after initial dependency build. [ASSUMED]
- **Per wave merge:** `cargo test --locked --all-targets`. [ASSUMED]
- **Phase gate:** Full suite green, `cargo check --locked --no-default-features`, then manual launch at 480×320, 320×480, minimize, and restore before `$gsd-verify-work`. [VERIFIED: phase success criteria and UI specification; command/path details ASSUMED]

### Wave 0 Gaps

- [ ] `src/lib.rs` — establish the library target/public exports. [ASSUMED]
- [ ] `examples/retained_counter/` — application-owned Root/Panel/Zero and recording-renderer tests. [ASSUMED]
- [ ] Host lifecycle/fake-surface test module — cover generations, late events, zero size, and error propagation. [ASSUMED]
- [ ] Feature-gate Skia/GL imports so the public component example test runs with `--no-default-features`. [VERIFIED: current no-default gap in TESTING.md]
- [ ] Make CI run `cargo test --locked --all-targets` and a no-default-feature public API check if CI scope permits. Current CI runs only `cargo build --verbose` and `cargo test --verbose`. [VERIFIED: .github/workflows/rust.yml:13-17]

## Security Domain

OWASP ASVS is a web-application/web-service standard, while this phase is a local desktop renderer with no authentication, sessions, remote authorization, stored cryptography, or SXML input in scope. [CITED: https://asvs.owasp.org/ and VERIFIED: 01-CONTEXT.md] The useful Phase 1 controls are input/state validation, safe error handling, and guarding the unsafe/backend boundary.

### Applicable ASVS Categories

| ASVS Category | Applies | Standard Control |
|---------------|---------|-----------------|
| V2 Authentication | no | No identity or login surface in Phase 1. [VERIFIED: 01-CONTEXT.md] |
| V3 Session Management | no | No user/network session in Phase 1. [VERIFIED: 01-CONTEXT.md] |
| V4 Access Control | no | No authorization boundary; generation validation is lifecycle integrity, not user authorization. [VERIFIED: phase requirements] |
| V5 Validation, Sanitization and Encoding | yes | Validate handle generation/state and drawable dimensions before indexing or creating non-zero backend dimensions. [VERIFIED: WIN-02/WIN-03 and current panic sites] |
| V6 Stored Cryptography | no | No credentials, protected storage, or cryptographic operation in Phase 1. [VERIFIED: 01-CONTEXT.md] |
| V7 Error Handling and Logging | yes | Return operation-tagged errors with sources; log approved safe copy and exit cleanly for sample backend failures. [VERIFIED: 01-UI-SPEC.md] |

### Known Threat Patterns for Rust/Desktop Host

| Pattern | STRIDE | Standard Mitigation |
|---------|--------|---------------------|
| Stale handle selects a reused slot | Tampering | Opaque handle plus bounds/live/generation validation at every public entry point. [VERIFIED: WIN-02] |
| Zero or oversized dimensions reach panic-prone conversions | Denial of Service | Branch zero before `NonZeroU32`; use checked conversions for Skia `i32` dimensions; return errors instead of `expect`. [VERIFIED: current conversion sites and WIN-03] |
| Late native event terminates unrelated live content | Denial of Service | Treat missing/closing native IDs as ignored lifecycle noise; never index or exit solely from a late event. [VERIFIED: WIN-02 and current fatal branch] |
| Backend cause is swallowed or unwinds | Repudiation / Denial of Service | Preserve `Error::source`, tag the operation, test failure injection, and remove reachable unwraps on the supported path. [VERIFIED: WIN-03 and UI copy contract] |
| Invalid rectangle geometry reaches backend | Denial of Service | Clamp to available bounds, omit zero-area primitives, and test narrow positive sizes. [VERIFIED: 01-UI-SPEC.md Layout and paint order] |

## Sources

### Primary (HIGH confidence)

- `src/abstraction.rs`, `src/application.rs`, `src/window.rs`, `src/main.rs`, `src/renderers/skia/renderer.rs` — current contracts, lifecycle, handle, size, and panic sites opened with line numbers.
- `.planning/PROJECT.md`, `.planning/ROADMAP.md`, `.planning/REQUIREMENTS.md`, `01-CONTEXT.md`, and `01-UI-SPEC.md` — locked scope, acceptance behavior, and diagnostic copy.
- Locked local registry source for winit 0.30.5, glutin 0.32.1, and skia-safe 0.80.1 — exact API documentation used by this checkout.
- `Cargo.lock` and `Cargo.toml` — exact dependency versions and feature configuration.
- Local `cargo test --locked`, `cargo tree --locked`, `cargo metadata`, `rustc --version`, and `cargo --version` results from 2026-12-01.

### Secondary (MEDIUM confidence)

- https://doc.rust-lang.org/cargo/reference/cargo-targets.html — official Cargo target and integration-test behavior.
- https://docs.rs/winit/0.30.5/winit/application/trait.ApplicationHandler.html — published API documentation corresponding to locked winit.
- https://docs.rs/winit/0.30.5/winit/window/struct.Window.html#method.request_redraw — redraw contract.
- https://docs.rs/glutin/0.32.1/glutin/surface/trait.GlSurface.html — resize and presentation signatures.
- https://docs.rs/skia-safe/0.80.1/skia_safe/gpu/surfaces/fn.wrap_backend_render_target.html — fallible Skia surface wrapping.
- https://asvs.owasp.org/ — ASVS scope and current standard.
- crates.io version API — publish dates and registry confirmation for the locked backend crates.

### Tertiary (LOW confidence)

- None. Unlocked design names and policies are isolated in the Assumptions Log.

## Metadata

**Confidence breakdown:**

- Standard stack: HIGH — exact locked versions, local source, registry metadata, and current build/test output were inspected.
- Architecture: HIGH — recommendation follows locked phase decisions and corrects concrete current lifecycle/backend gaps with exact dependency APIs.
- Pitfalls: HIGH — each major pitfall is visible in current source or mandated by locked crate signatures.
- Public naming and failed-surface retry policy: LOW — intentionally marked `[ASSUMED]` for planner/user confirmation.

**Research date:** 2026-12-01
**Valid until:** 2026-12-31 for the locked dependency set; recheck if Cargo.lock changes.
