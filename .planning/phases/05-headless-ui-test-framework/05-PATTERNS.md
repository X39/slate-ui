# Phase 5: Headless UI Test Framework - Pattern Map

**Mapped:** 2026-12-02  
**Files analyzed:** 7 planned new/modified files  
**Analogs found:** 6 / 7

## File Classification

| New/Modified File | Role | Data Flow | Closest Analog | Match Quality |
|---|---|---|---|---|
| `Cargo.toml` | config | transform | `Cargo.toml` | exact |
| `src/lib.rs` | config | request-response | `src/lib.rs` | exact |
| `src/headless.rs` (new public fixture/recording renderer) | service | event-driven | `src/application/work_counts.rs` | data-flow match |
| `examples/retained_counter/bound_counter.sxml` | config | transform | existing counter document | exact |
| `examples/retained_counter/view.rs` | component | event-driven | `examples/retained_counter/view.rs` | exact |
| `tests/headless_counter.rs` (new consumer acceptance test) | test | event-driven | `src/application/work_counts.rs` | data-flow match |
| `.github/workflows/rust.yml` | config | batch | `.github/workflows/rust.yml` | exact |

`src/headless.rs` and `tests/headless_counter.rs` are inferred from D-01/D-02 and TEST-01--03; their exact names remain planner discretion. Keep the fixture public only behind the new non-default feature.

## Pattern Assignments

### `Cargo.toml` (config, transform)

**Analog:** `Cargo.toml`

**Feature-gating pattern** (lines 8-19):
```toml
[[bin]]
name = "slate-ui"
path = "src/main.rs"
required-features = ["skia-gl"]

[features]
default = ["skia-gl"]
skia-gl = ["skia-safe", "skia-safe/default", "skia-safe/gl", "glutin", "glutin-winit", "glutin-winit/default"]
```

Add a separate, non-default feature for the headless fixture; do not make it depend on `skia-gl` or optional graphics crates.

---

### `src/lib.rs` (config/public API, request-response)

**Analog:** `src/lib.rs`

**Public module boundary pattern** (lines 1-22):
```rust
pub mod abstraction;
pub mod components;
pub mod data;
pub mod mvvm;
pub mod sxml;
pub use mvvm::{Command, DisplayProperty, Member, Observable, Subscription, ViewModel};

#[cfg(feature = "skia-gl")]
pub mod application;
#[cfg(feature = "skia-gl")]
pub mod renderers;
#[cfg(feature = "skia-gl")]
pub mod window;

pub use abstraction::{Component, DeclarativeComponent, Renderer, SurfaceError, SurfaceOperation};
pub use abstraction::PointerEvent;
```

Expose the fixture module with the new feature gate in this same style. Its public API must depend only on the existing public traits and SXML context, not on `application`/`window` (currently graphics-gated).

---

### `src/headless.rs` (new fixture and recording renderer, service/event-driven)

**Primary analog:** `src/application/work_counts.rs`

**Deterministic pending-work pump** (lines 41-56):
```rust
let mut settle = |app: &mut App| {
    for _ in 0..16 {
        app.prepare_to_wait();
        for event in wakes.take() {
            app.binding_wake(event);
        }
        let requested = capture.redraw_requests.get();
        if delivered == requested {
            return;
        }
        delivered = requested;
        app.handle_window_event(id, WindowEvent::RedrawRequested).unwrap();
    }
    panic!("redraw loop did not settle");
};
```

The public fixture should turn this into an explicit `advance` operation that reports frames produced, preserving the bounded-settle diagnostic rather than silently looping.

**Observer/invalidating mount pattern** (from `src/window.rs`, lines 86-115):
```rust
let dirty = Rc::new(Cell::new(!self.is_live()));
let invalidate: Rc<dyn Fn()> = {
    let dirty = dirty.clone();
    Rc::new(move || {
        if !dirty.replace(true) {
            wake(identity.clone())
        }
    })
};
let subscriptions = view.subscribe(invalidate);
self.mounted = Some(Mount { root: view.root, observers });
self.layout_root();
self.request_redraw();
```

Retain subscriptions with the mounted root. A model write must coalesce to pending work and cause layout before the next render.

**Recording-renderer coordinate translation** (from `examples/retained_counter.rs`, lines 49-75; source is tracked):
```rust
let x: f32 = scale.to_pixels_horizontal(x);
let y: f32 = scale.to_pixels_vertical(y);
self.operations.push(DrawOp {
    x: self.offset_x + x,
    y: self.offset_y + y,
    width,
    height,
    color: fill,
});
```

Keep raw operations and a latest frame. Match the counter renderer's translate stack (`examples/retained_counter.rs`, lines 89-102) so text and rectangle geometry is in global logical coordinates.

---

### `examples/retained_counter/bound_counter.sxml` and `examples/retained_counter/view.rs` (component/event-driven)

**Analog:** `examples/retained_counter/view.rs`

**Production pointer forwarding with local coordinates** (lines 372-375):
```rust
fn pointer(&mut self, event: PointerEvent) -> bool {
    self.panel
        .pointer(event.relative_to(self.panel_x, self.panel_y))
}
```

**Render/translation pairing** (lines 406-428):
```rust
renderer.translate(scale, Length::Units(self.panel_x), Length::Units(self.panel_y));
self.panel.render(renderer, scale);
renderer.translate(scale, Length::Units(-self.panel_x), Length::Units(-self.panel_y));
```

Add the stable explicit name using the existing SXML property parsing/consumption convention. The name must be consumed by construction; `Element::finish` rejects unconsumed properties as `unknown property` (`src/sxml/parser.rs`, lines 124-152). Use the name to resolve arranged logical bounds, then dispatch `PointerEvent` through this root forwarding path.

**Cancellation semantics** (from `src/components/button.rs`, lines 81-103):
```rust
PointerEvent::PrimaryUp(x, y) => {
    let activate = self.armed && self.contains(x, y);
    self.armed = false;
    self.pressed = false;
    if activate { self.command.invoke() }
}
PointerEvent::Cancel => {
    self.armed = false;
    self.pressed = false;
}
```

Use this production behavior for the cancelled gesture assertion; do not introduce a test-only activation path.

---

### `tests/headless_counter.rs` (new consumer integration test, event-driven)

**Primary analog:** `src/application/work_counts.rs`

**Idle and external-write assertions** (lines 96-114):
```rust
for _ in 0..64 { settle(&mut app); }
assert_eq!(delta("idle"), [0; 7]);
model.value.set(0);
settle(&mut app);
assert_eq!(delta("equal write"), [0; 7]);
model.value.set(value);
settle(&mut app);
assert!(capture.paint.borrow().contains(&values.last().unwrap().to_string()));
```

Translate this to fixture-level assertions: initial advance renders once; a later idle advance produces zero frames; an external observable write advances exactly the pending render and exposes the latest text.

**Atomic rejected replacement pattern** (from `src/application.rs`, lines 264-299):
```rust
let window = self.resolve_mut(handle, AppWindow::is_operable)?;
window.cancel_pointer();
let view = registry.load_bound(source_name, xml, model).map_err(AppError::Sxml)?;
window.mount_bound(view, move |mount| { sender(BindingWake { window: handle, mount }) });
```

Because construction precedes `mount_bound`, a parse/binding error preserves the prior root. The acceptance test should assert the error, then advance/click the existing counter to prove it still renders and accepts input.

---

### `.github/workflows/rust.yml` (config/batch)

**Analog:** `.github/workflows/rust.yml`

**Headless public-boundary command** (lines 15-18):
```yaml
- name: Run all target tests
  run: cargo test --locked --all-targets --verbose
- name: Check public headless boundary
  run: cargo check --locked --no-default-features --lib --example retained_counter
```

Extend this existing no-default-features job with the ordinary consumer test enabling only the new fixture feature. Preserve the full default-feature test command separately.

## Shared Patterns

### Retained bindings and work coalescing

**Source:** `src/window.rs`, lines 94-126 and 308-360

Only schedule a wake on a clean-to-dirty transition. Before drawing a dirty mounted root, lay it out; surface failures detach observers and return `SurfaceError`. The headless adapter should preserve this sequencing and return errors rather than hide them.

### Geometry and recording

**Source:** `examples/retained_counter.rs`, lines 223-238 and 471-488

The counter's established test sequence is: construct SXML, derive `ScaleScope`, measure, arrange, render into a new recorder, then inspect recorded text/rectangles. The fixture generalizes it by retaining each produced recording as the latest frame while preserving raw draw records.

### Consumer-facing diagnostics

**Source:** `src/sxml/parser.rs`, lines 331-373

`SlateContext::load_bound` preserves source name, line, column, construct, and reason in `SxmlError`. Fixture mounting/replacement should propagate those values; tests should assert failures without converting them into panics.

## No Analog Found

| File | Role | Data Flow | Reason |
|---|---|---|---|
| `src/headless.rs` | service | event-driven | Existing deterministic host is private, graphics-gated application test support; no public, feature-gated fixture exists. |

## Metadata

**Analog search scope:** `src/`, `examples/retained_counter/`, `tests/`, `.github/workflows/`, Cargo manifest  
**Files scanned:** 14  
**Pattern extraction date:** 2026-12-02
