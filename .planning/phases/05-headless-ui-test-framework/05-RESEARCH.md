# Phase 5: Headless UI Test Framework - Research

**Researched:** 2026-12-02
**Domain:** Retained UI lifecycle extraction, deterministic headless scheduling, and render recording
**Confidence:** HIGH

<user_constraints>
## User Constraints (from CONTEXT.md)

### Locked Decisions

## Consumer API

- **D-01.** Lead with one fixture for the usual mount, drive, and inspect workflow. Support customization and lower-level access where they serve a concrete test need. The guide starts with the headless counter integration test and links to the existing plain Rust view-model tests. Those tests call the command directly and inspect model state.
- **D-02.** Gate the public fixture and recording renderer behind a non-default Cargo feature in `slate-ui`. Document enabling it on the consumer's dev-dependency and verify that the normal release build excludes test support. Reuse production behavior beneath that feature boundary.

## Input and pending work

- **D-03.** Give the increment button a stable explicit SXML control name. A named click resolves the control's layout bounds and sends logical pointer events through production routing. Expose individual logical pointer events for cancellation, hit testing, and other routing assertions.
- **D-04.** Advance pending UI work explicitly after an input action or external model write. Report the number of frames produced by each advance so a subsequent idle advance can be checked for zero frames.

## Render assertions

- **D-05.** Retain the latest recorded frame and expose frame counts, rendered text, and logical geometry. Keep raw draw records available for specialized assertions. Tests that need intermediate states can advance and inspect each step.
- **D-06.** Return inspectable values for ordinary Rust assertions and provide focused assertion helpers that summarize the latest frame on failure.
- **D-07.** Check usable bounds, expected relative order, and viewport containment in the counter test. Leave exact logical coordinates available for targeted layout regressions.

### the agent's Discretion

The user delegated Cargo packaging and update timing. D-02 and D-04 record the chosen behavior. Planning can settle the feature name, fixture signatures, setup defaults, and naming syntax within the agreed behavior.

### Deferred Ideas (OUT OF SCOPE)

- General control event bubbling where production routing does not already provide it.
</user_constraints>

<phase_requirements>
## Phase Requirements

| ID | Description | Research Support |
|----|-------------|------------------|
| TEST-01 | A consumer can mount a real SXML view and Rust view model in an ordinary Cargo test without opening a native window. | Move the retained mount core below the current `skia-gl` boundary and expose only the fixture/recorder behind a non-default feature. [VERIFIED: .planning/REQUIREMENTS.md:11-11; src/lib.rs:13-18] |
| TEST-02 | A test can send logical pointer input through the production handlers, advance pending work explicitly, and inspect rendered text, geometry, and frame counts. | Share `Component::pointer`, layout, binding invalidation, and render traversal; add a deterministic scheduler and translation-aware recorder. [VERIFIED: .planning/REQUIREMENTS.md:12-12; src/abstraction.rs:113-168; src/window.rs:86-174] |
| TEST-03 | Counter tests verify that a click increments once, a cancelled gesture does nothing, a model write updates the view, idle work produces no extra frames, and an invalid replacement leaves the current view usable. | Reuse the counter assets and preserve mount identity, dirty coalescing, pointer cancellation, and validate-before-mount ordering. [VERIFIED: .planning/REQUIREMENTS.md:13-13; src/window.rs:86-132; src/application.rs:264-299] |
</phase_requirements>

## Summary

Extract the graphics-neutral retained behavior embedded in `AppWindow` into one crate-internal host compiled regardless of `skia-gl`. The host should own the mounted root, binding subscriptions, mount identity, dirty state, layout, logical pointer dispatch, and render traversal. `AppWindow` remains the native adapter: it owns `WindowId`, `RenderSurface`, surface state, pixel cursor conversion, resize/present errors, and preserves its current native redraw request points. The feature-gated headless fixture wraps the same host with an in-memory wake queue, a coalesced pending-frame flag, and a recording renderer. [VERIFIED: src/window.rs:16-174,253-360; src/lib.rs:13-18]

This is a close fit because production already separates validated `BoundView` construction from subscription, uses an `Arc` identity to reject stale wakes, and lays out dirty content before rendering. Application tests already model a wake queue and redraw delivery; the example recorder already accumulates translations and captures rectangles/text. Productize those mechanisms rather than introduce a parallel mount, binding, or input path. [VERIFIED: src/sxml/parser.rs:222-235; src/window.rs:86-127,308-360; src/application/work_counts.rs:27-117; examples/retained_counter.rs:19-90]

Add an optional production-readable `Name` property to `Button`, plus a feature-gated default-no-op renderer hook that reports named local arranged bounds. The recorder applies accumulated translations and stores logical global bounds. This avoids inferring identity from label text or paint colors and leaves the same SXML loadable when test support is disabled. [VERIFIED: src/components/button.rs:21-56,64-105; src/sxml/parser.rs:124-153; examples/retained_counter/view.rs:406-428]

**Primary recommendation:** Implement one shared internal retained host, one feature-gated public headless adapter, and one translation-aware named-bounds hook; keep native wake/resize/presentation policy in `AppWindow`. [VERIFIED: .planning/phases/05-headless-ui-test-framework/05-CONTEXT.md:14-30,50-59]

## Architectural Responsibility Map

| Capability | Primary Tier | Secondary Tier | Rationale |
|------------|--------------|----------------|-----------|
| SXML parsing and binding resolution | Framework core | Consumer model | `SlateContext::load_bound` validates the document and returns an unattached `BoundView`. [VERIFIED: src/sxml/parser.rs:331-360] |
| Retained mount, subscription lifetime, dirty layout, logical pointer dispatch | Framework core | — | Native and headless consumers must share these production semantics. [VERIFIED: src/window.rs:16-132,308-354] |
| Native wake, cursor conversion, resize, presentation | Native window adapter | Framework core | `AppWindow` owns surface/window state and translates native events into host operations. [VERIFIED: src/window.rs:27-74,135-174,244-360] |
| Explicit advancement and frame coalescing | Headless test adapter | Framework core | Test-owned scheduling replaces event-loop delivery while invoking the same host. [VERIFIED: src/application/work_counts.rs:32-57] |
| Draw and named-bound capture | Recording renderer | Component traversal | The renderer sees primitive calls and translation deltas without exposing the tree. [VERIFIED: src/abstraction.rs:94-135; examples/retained_counter.rs:19-90] |
| Counter acceptance | Consumer integration target | Public test-support API | Real example assets provide SXML, model, metrics, layout, and pointer behavior. [VERIFIED: examples/retained_counter/bound_counter.sxml:1-9; examples/retained_counter/model.rs:4-27; examples/retained_counter/view.rs:291-368] |

## Project Constraints (from AGENTS.md)

- Reuse this checkout; no worktree, duplicate project directory, Podman machine, VM, or equivalent environment. [VERIFIED: AGENTS.md:3-7]
- Use Rust tests and a recording renderer for unattended pointer, layout, and model verification; do not run the native Windows suite without agreed cases and timing. [VERIFIED: AGENTS.md:9-11]
- Exercise public traits externally, keep the model usable in ordinary Rust tests, return actionable errors, retain the mounted view, and measure idle/update work. [VERIFIED: AGENTS.md:14-20]

## Standard Stack

### Core

| Library / boundary | Version | Purpose | Why Standard |
|--------------------|---------|---------|--------------|
| `slate-ui` | `0.1.0` | Production SXML, component, MVVM, layout, pointer behavior | Test the actual framework, not a surrogate. [VERIFIED: Cargo.toml:1-5; src/lib.rs:4-23] |
| `SlateContext` + `BoundView` | Current source | Validate/build a bound tree, then attach observations at mount | This ordering supports atomic rejected replacement. [VERIFIED: src/sxml/parser.rs:222-235,255-360] |
| `Component` + `Renderer` + `PointerEvent` | Current source | Production layout/render/input contracts | The counter and native host already use them. [VERIFIED: src/abstraction.rs:94-168,166-238] |
| Rust standard library | Toolchain standard library | Deterministic same-thread queue, dirty state, identity | Current invalidation uses `Rc<Cell<_>>` and `Arc`. [VERIFIED: src/window.rs:14-20,86-127] |

### Supporting

| Library / boundary | Version | Purpose | When to Use |
|--------------------|---------|---------|-------------|
| Existing `Observable` / `Subscription` | Current source | External writes and detach-on-replacement | Keep subscription ownership in the shared host. [VERIFIED: src/sxml/parser.rs:222-235; src/window.rs:16-24,86-115] |
| Retained counter assets | Current source | Consumer acceptance | Include the same document, model, factories, and deterministic metrics from the integration target. [VERIFIED: examples/retained_counter/bound_counter.sxml:1-9; examples/retained_counter/model.rs:4-27; examples/retained_counter/view.rs:291-368] |
| Existing CI commands | Locked Cargo build | Default safety and feature-off boundary | Extend; do not replace the default all-target test. [VERIFIED: .github/workflows/rust.yml:13-18] |

### Alternatives Considered

| Instead of | Could Use | Tradeoff |
|------------|-----------|----------|
| Graphics-neutral retained host | Un-gate `AppWindow`/`RenderSurface` and provide a fake surface | Mechanically reuses more code, but carries `WindowId`, surface failure state, physical cursor conversion, and native redraw policy into the public headless path; these types are currently `skia-gl`-gated. Retain fake surfaces for native adapter unit tests only. [VERIFIED: src/lib.rs:13-18; src/window.rs:27-74; src/abstraction.rs:6-39] |

**Installation:** No new external crate is required. Add one empty non-default Cargo feature and compile the public testing module only when enabled. [VERIFIED: Cargo.toml:12-28; .planning/phases/05-headless-ui-test-framework/05-CONTEXT.md:14-15]

**Feature packaging:** Prefer the name `test-support`, document it on the consumer dev-dependency, and keep it out of `default`. Cargo defaults are enabled unless disabled and feature sets are additive, so use separate invocations for feature-on acceptance and feature-off release checks. [CITED: https://doc.rust-lang.org/cargo/reference/features.html]

**Version verification:** `cargo metadata --locked --no-deps --format-version 1` confirmed one `slate-ui 0.1.0` workspace package with default `skia-gl`; no new registry package is recommended. [VERIFIED: cargo metadata output, 2026-12-02; Cargo.toml:1-28]

## Package Legitimacy Audit

No package installation is proposed, so the legitimacy gate is not applicable. [VERIFIED: no external packages proposed]

**Packages removed due to `[SLOP]` verdict:** none. [VERIFIED: no external packages proposed]

**Packages flagged as suspicious `[SUS]`:** none. [VERIFIED: no external packages proposed]

## Architecture Patterns

### System Architecture Diagram

```text
Consumer Cargo test
  │ real SXML + real model + deterministic metrics
  ▼
Feature-gated Headless Fixture ── load/replace ──► SlateContext::load_bound
  │                                                │ success: BoundView
  │                                                └ error: retain old mount
  ▼
Shared Retained Host (private, graphics-neutral)
  ├─ mount identity + subscriptions + dirty bit
  ├─ measure → arrange
  ├─ logical PointerEvent → Component::pointer
  └─ render → &mut dyn Renderer
                 ▼
          Recording Renderer
          ordered records + logical text/rectangles
          translations + named arranged bounds

Native AppWindow uses the same host:
native event/wake → cursor conversion → host → request_redraw
RedrawRequested → host render → native surface present
```

The adapters share retained semantics but own different scheduling/output policies. [VERIFIED: src/application.rs:279-305,339-380; src/window.rs:86-174,308-360]

### Recommended Project Structure

```text
src/
├── view_host.rs            # private graphics-neutral retained mount core
├── testing.rs              # public feature-gated fixture, recorder, records, helpers
├── window.rs               # native adapter and surface state
├── abstraction.rs          # existing contracts + feature-gated renderer hook
└── components/button.rs    # optional Name + arranged-bounds report
tests/
└── headless_counter.rs     # ordinary consumer acceptance
```

This mapping is recommended; D-01 through D-07 define the required behavior. [VERIFIED: .planning/phases/05-headless-ui-test-framework/05-CONTEXT.md:12-30]

### Pattern 1: Shared retained host, adapter-owned scheduling

Move `Mount`, `MountObservers`, identity/dirty state, layout, logical pointer dispatch, and render traversal into a private type. Its methods report invalidation but do not call a surface or own a test queue. `AppWindow` preserves its current request-redraw call sites; the fixture converts the same signals into one pending-frame bit. [VERIFIED: src/window.rs:16-25,76-174,308-360]

Required invariants:

- Invalidation flips `dirty` false→true and enqueues once; stale identity cannot schedule the replacement. [VERIFIED: src/window.rs:93-127]
- Layout clears dirty only for a positive viewport; dirty drawing measures/arranges before render. [VERIFIED: src/window.rs:253-281,308-354]
- Replacement/close cancels armed input and drops subscriptions. [VERIFIED: src/window.rs:76-115,199-221]
- Failed replacement cancels the gesture before parsing but retains the current mount. [VERIFIED: src/application.rs:264-299; src/application/binding_tests.rs:376-431]

### Pattern 2: Deterministic advancement with no clock

The fixture owns a FIFO wake queue and pending-frame bit. `advance` drains wakes, validates them through the host, renders scheduled frames, and repeats until settled. Return frames produced by that call, retain the latest completed frame, and maintain cumulative count. A finite work budget must return an actionable error rather than hang. [VERIFIED: src/application/work_counts.rs:32-57,89-117]

Do not auto-advance in input methods. Call after mount, named/raw input, external writes, and successful replacement; call again immediately to prove zero idle frames. Multiple model writes before advancement should yield one layout/frame with the last value, matching current work-count evidence. [VERIFIED: .planning/phases/05-headless-ui-test-framework/05-CONTEXT.md:19-25; src/application/work_counts.rs:100-114]

### Pattern 3: Translation-aware named bounds

Let `Button` consume optional literal `Name` in all builds. Under `test-support`, call a default-no-op `Renderer` hook with the name and local arranged rectangle. The recorder converts to logical units, applies its current logical translation, rejects duplicate names, and stores global bounds. [VERIFIED: src/components/button.rs:21-56,64-105; src/abstraction.rs:113-135; src/sxml/parser.rs:124-153]

Named click resolves one bound, chooses a finite interior point, and sends ordinary logical `Move`, `PrimaryDown`, and `PrimaryUp` through the host. Expose raw `PointerEvent` delivery for cancellation/edge tests. Render-time reporting fits because nested placement already uses balanced renderer translations; it avoids public tree traversal and duplicated layout math. [VERIFIED: src/abstraction.rs:145-163; examples/retained_counter.rs:573-626; examples/retained_counter/view.rs:203-228,406-428]

### Pattern 4: Atomic replacement

Mirror production ordering: cancel current pointer, fully load/validate the candidate, then replace only on success. Never detach the old mount before `load_bound` succeeds. Acceptance should press the old button, attempt invalid replacement, release and assert no activation, then click again and verify the old view remains live. [VERIFIED: src/application.rs:264-299; src/application/binding_tests.rs:376-431; src/application/replacement_tests.rs:87-146]

### Anti-Patterns to Avoid

- A second binding/listener engine will drift from detach, stale-wake, and dirty coalescing behavior. [VERIFIED: src/sxml/parser.rs:222-235; src/window.rs:86-127]
- Driving a separately loaded root repeats current example-test limitations and skips pending-work/mount lifetime. [VERIFIED: examples/retained_counter.rs:471-488,573-647; .planning/phases/05-headless-ui-test-framework/05-CONTEXT.md:50-53]
- Deriving identity from label/color is unstable; use explicit SXML name plus recorded arranged bounds. [VERIFIED: examples/retained_counter/bound_counter.sxml:4-8; examples/retained_counter.rs:503-516]
- Auto-advance hides coalescing and zero-idle evidence. [VERIFIED: .planning/phases/05-headless-ui-test-framework/05-CONTEXT.md:19-25]
- Native surface policy in the host risks changing terminal resize/present behavior. [VERIFIED: src/window.rs:253-281,328-360]
- An unbounded settle loop can hang CI; return diagnostics after a finite budget. [VERIFIED: src/application/work_counts.rs:42-57]

## Don't Hand-Roll

| Problem | Don't Build | Use Instead | Why |
|---------|-------------|-------------|-----|
| Bound construction | Test-only XML/component builder | `SlateContext::load_bound` | Existing source errors, model resolution, unattached bindings. [VERIFIED: src/sxml/parser.rs:193-235,331-365] |
| Observation lifecycle | Fixture listener list | Shared host around `BoundView::subscribe` | Replacement, detach, stale wake, reentrancy are production behavior. [VERIFIED: src/window.rs:16-24,86-127; src/application/binding_tests.rs:154-201] |
| Activation | Calling command from UI acceptance | `PointerEvent` through root | Button armed/pressed/cancel logic invokes only on valid up. [VERIFIED: src/components/button.rs:81-103] |
| Bounds lookup | Recompute counter offsets | Named renderer hook + translations | Duplicated private layout breaks as templates evolve. [VERIFIED: examples/retained_counter/view.rs:390-428] |
| Scheduling | Sleeps/native polling | Explicit queue + pending-frame bit | Phase requires deterministic tests and frame counts. [VERIFIED: .planning/REQUIREMENTS.md:11-13; src/application/work_counts.rs:32-57] |
| Diagnostics | Bare ad-hoc scans | Inspectable records + focused frame summary | D-06 requires useful ordinary assertions. [VERIFIED: .planning/phases/05-headless-ui-test-framework/05-CONTEXT.md:24-26] |

**Key insight:** The complex part is preserving mount identity, subscription lifetime, cancellation, coalescing, and validate-before-replace ordering—not storing draw calls in vectors. [VERIFIED: src/window.rs:16-24,76-132,308-360; src/application.rs:264-305]

## Runtime State Inventory

This phase includes an internal extraction, so runtime state was checked even though no rename or data-format migration is planned. [VERIFIED: recommended architecture in this research; .planning/phases/05-headless-ui-test-framework/05-CONTEXT.md:50-53]

| Category | Items Found | Action Required |
|----------|-------------|-----------------|
| Stored data | None — repository scan found no database/datastore used by the retained mount; model and mount state are in-memory Rust values. [VERIFIED: repo scan with `rg`, 2026-12-02; src/window.rs:16-38; examples/retained_counter/model.rs:4-27] | No data migration. |
| Live service config | None — the phase uses Cargo tests and has no external service configuration. [VERIFIED: .planning/REQUIREMENTS.md:9-13; .github/workflows/rust.yml:13-18; repo scan with `rg`, 2026-12-02] | No service/API patch. |
| OS-registered state | None — no scheduler/service registration is part of the repository path; native desktop execution is explicitly unnecessary. [VERIFIED: AGENTS.md:9-11; repo scan with `rg`, 2026-12-02] | No OS re-registration. |
| Secrets/env vars | No secret or required environment-variable names found. The retained example reads only command-line arguments in its native path. [VERIFIED: repo scan with `rg`, 2026-12-02; examples/retained_counter.rs:95-137] | No secret migration. |
| Build artifacts | Cargo `target/` is ignored and regenerated by normal builds. [VERIFIED: .gitignore:4-4] | No source migration; normal Cargo rebuild suffices. |

## Common Pitfalls

### 1. Moving native scheduling into the core

The host becomes coupled to fake surfaces and native policy. Keep it free of `WindowId`, `RenderSurface`, and `SurfaceError`; adapters schedule work. [VERIFIED: src/window.rs:27-74,168-174,253-360]

### 2. Losing stale-wake protection

A queued old-model notification schedules the new view if mount identity is replaced by one global dirty flag. Preserve the identity comparison and test delivery of an old wake after replacement. [VERIFIED: src/window.rs:93-127; src/application/binding_tests.rs:175-194]

### 3. Detaching before validation succeeds

Invalid replacement can destroy the current view/subscriptions if parsing happens inside a destructive replace. Build separately and mount only `Ok(BoundView)`; failed replacement must not change redraw/layout/draw/observer counts. [VERIFIED: src/application.rs:264-299; src/application/replacement_tests.rs:111-141]

### 4. Mixing pixels and logical units

`PointerEvent` consumes logical coordinates while the existing recorder stores pixels. Convert primitive lengths/translations to logical units and apply nested offsets; test density `1.75`. [VERIFIED: src/abstraction.rs:145-163; examples/retained_counter.rs:49-89,588-626]

### 5. Losing draw order

Separate convenience vectors cannot explain ordering. Keep one ordered raw record stream, derive text/rectangle views, and retain the latest frame. [VERIFIED: examples/retained_counter.rs:19-37,72-81; .planning/phases/05-headless-ui-test-framework/05-CONTEXT.md:24-25]

### 6. Feature leakage

Fixture/recorder exports must not compile in the normal release. Gate module/export/implementation, keep the feature out of `default`, and run a separate feature-off release check. [VERIFIED: Cargo.toml:12-14; src/lib.rs:13-18; CITED: https://doc.rust-lang.org/cargo/reference/features.html]

### 7. Missing/duplicate names

Never silently choose or unwrap. Return an error listing names in the latest frame; reject ambiguous duplicates. [VERIFIED: .planning/phases/05-headless-ui-test-framework/05-CONTEXT.md:19-25]

## Code Examples

### Preserve deferred observation attachment

```rust
// Source: src/sxml/parser.rs:222-235
pub struct BoundView {
    pub root: Box<dyn Component>,
    properties: Vec<std::rc::Rc<dyn crate::DisplayProperty>>,
}

impl BoundView {
    pub fn subscribe(&self, invalidated: std::rc::Rc<dyn Fn()>) -> Vec<crate::Subscription> {
        self.properties
            .iter()
            .map(|property| property.observe(invalidated.clone()))
            .collect()
    }
}
```

[VERIFIED: src/sxml/parser.rs:222-235]

### Preserve validate-before-mount ordering

```rust
// Source: src/application.rs:287-299
let sender = self.send_wake.clone();
let window = self.resolve_mut(handle, AppWindow::is_operable)?;
window.cancel_pointer();
let view = registry
    .load_bound(source_name, xml, model)
    .map_err(AppError::Sxml)?;
window.mount_bound(view, move |mount| {
    sender(BindingWake { window: handle, mount })
});
```

[VERIFIED: src/application.rs:287-299]

### Preserve bounded deterministic settling

```rust
// Source: src/application/work_counts.rs:42-57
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
```

[VERIFIED: src/application/work_counts.rs:42-57]

The public fixture should preserve explicit bounded progression but return a structured error instead of panicking internally. [VERIFIED: .planning/phases/05-headless-ui-test-framework/05-CONTEXT.md:20-25; src/application/work_counts.rs:42-57]

## State of the Art

| Existing | Phase 5 | Impact |
|----------|---------|--------|
| Example tests call layout/render/pointer directly. [VERIFIED: examples/retained_counter.rs:471-488,573-647] | Consumer integration uses shared retained host via public fixture. [VERIFIED: .planning/phases/05-headless-ui-test-framework/05-CONTEXT.md:8-25] | Pending work, idle frames, replacement lifetime become observable. [VERIFIED: .planning/REQUIREMENTS.md:11-13] |
| `AppWindow` owns retained semantics and surface policy. [VERIFIED: src/window.rs:16-38,76-174,253-360] | Private host owns retained semantics; adapters own scheduling/output. [VERIFIED: .planning/phases/05-headless-ui-test-framework/05-CONTEXT.md:50-53] | Production behavior can compile without `skia-gl`. [VERIFIED: src/lib.rs:13-18] |
| Example-local recorder captures pixel operations. [VERIFIED: examples/retained_counter.rs:19-90] | Public feature-gated recorder captures logical records/latest frame/counts/names. [VERIFIED: .planning/phases/05-headless-ui-test-framework/05-CONTEXT.md:24-26] | Semantic layout assertions replace brittle snapshots. [VERIFIED: .planning/phases/05-headless-ui-test-framework/05-CONTEXT.md:24-26] |

**Deprecated as acceptance evidence:** Direct-root tests remain useful focused layout tests but are insufficient for Phase 5 because they skip mount invalidation and pending work. [VERIFIED: examples/retained_counter.rs:471-488,573-647; .planning/phases/05-headless-ui-test-framework/05-CONTEXT.md:50-53]

## Assumptions Log

| # | Claim | Section | Risk if Wrong |
|---|-------|---------|---------------|
| — | None. Proposed type/module/feature spellings are recommendations under explicitly delegated discretion, not claims about current repository values. [VERIFIED: .planning/phases/05-headless-ui-test-framework/05-CONTEXT.md:28-30] | — | — |

## Open Questions

1. **Feature spelling:** use `test-support`; the required non-default/dev-dependency/exclusion behavior is locked, while spelling is delegated. [VERIFIED: .planning/phases/05-headless-ui-test-framework/05-CONTEXT.md:14-15,28-30]
2. **Duplicate names:** detect ambiguity when a recorded frame is completed and return an error from lookup/click; a tree-wide namescope is unnecessary in Phase 5. [VERIFIED: src/abstraction.rs:166-238; .planning/phases/05-headless-ui-test-framework/05-CONTEXT.md:19-25]

## Environment Availability

| Dependency | Required By | Available | Version | Fallback |
|------------|-------------|-----------|---------|----------|
| `rustc` | Build/tests | ✓ | `1.93.0-nightly (b33119ffd 2025-12-04)` | Observed toolchain, not MSRV. [VERIFIED: `rustc --version`, 2026-12-02] |
| Cargo | Feature/test matrix | ✓ | `1.93.0-nightly (bd979347d 2025-12-02)` | — [VERIFIED: `cargo --version`, 2026-12-02] |
| Locked dependencies | Workspace builds | ✓ | Current `Cargo.lock` | No new dependency. [VERIFIED: cargo metadata output, 2026-12-02] |
| Native desktop environment | Not required | Not probed | — | Rust tests + recorder. [VERIFIED: AGENTS.md:9-11] |

**Observed baseline:** no-default library/example tests, safe default all-target tests, and application tests passed in this session; the orchestrator also confirmed `cargo check --locked --release --lib` passed on Windows. [VERIFIED: command output and orchestrator baseline, 2026-12-02]

**Missing dependencies:** none. [VERIFIED: environment probes, 2026-12-02]

## Validation Architecture

### Test Framework

| Property | Value |
|----------|-------|
| Framework | Built-in Rust `#[test]`; no extra package. [VERIFIED: Cargo.toml:16-28 and current test sources] |
| Config | `Cargo.toml`; CI `.github/workflows/rust.yml`. [VERIFIED: Cargo.toml:1-28; .github/workflows/rust.yml:1-18] |
| Quick run | `cargo test --locked --no-default-features --features test-support --test headless_counter` (recommended spelling) |
| Native regressions | `cargo test --locked --lib application::` plus `cargo test --locked --lib window::`; fake surfaces, no window. [VERIFIED: src/application.rs:425-548; src/window.rs:368-448] |
| Full suite | `cargo test --locked --all-targets` plus separate feature-on headless integration. [VERIFIED: .github/workflows/rust.yml:15-18; CITED: https://doc.rust-lang.org/cargo/reference/features.html] |
| Feature-off release | `cargo check --locked --release --no-default-features --lib --example retained_counter` and existing `cargo check --locked --release --lib`. [VERIFIED: .github/workflows/rust.yml:17-18; orchestrator baseline, 2026-12-02] |

### Phase Requirements → Test Map

| Req ID | Behavior | Test Type | Automated Command | File Exists? |
|--------|----------|-----------|-------------------|--------------|
| TEST-01 | Real counter SXML/model, no graphics/window | Integration | Feature-on headless command | ❌ Wave 0 [VERIFIED: .planning/REQUIREMENTS.md:11-11] |
| TEST-02 | Logical input, explicit advance, text/geometry/raw records/counts | Integration + unit | Same integration plus focused host/recorder filters | ❌ Wave 0 [VERIFIED: .planning/REQUIREMENTS.md:12-12] |
| TEST-03 | click/cancel/write/idle/rejected replacement | Integration | Same integration command | ❌ Wave 0 [VERIFIED: .planning/REQUIREMENTS.md:13-13] |
| Regression | Native wake/resize/failure/stale wake/replacement unchanged | Unit | `cargo test --locked --lib application::`; `cargo test --locked --lib window::` | ✅ existing [VERIFIED: src/application.rs:448-458; src/window.rs:368-610] |
| Packaging | Feature-off release excludes support; default graphics stays green | Compile + unit | Feature-off release commands; `cargo test --locked --all-targets` | ✅ commands; CI extension required [VERIFIED: .github/workflows/rust.yml:13-18] |

### Sampling Rate

- **Per task commit:** smallest relevant host/recorder/component filter, then headless integration once present. [VERIFIED: existing Cargo test architecture]
- **Per wave merge:** safe default graphics tests, all targets, feature-on headless test, feature-off release checks. [VERIFIED: AGENTS.md:9-11; .github/workflows/rust.yml:13-18]
- **Phase gate:** all groups green; no native desktop suite. [VERIFIED: AGENTS.md:9-11]

### Wave 0 Gaps

- [ ] `tests/headless_counter.rs` for TEST-01 through TEST-03. [VERIFIED: `rg --files tests` found only the native e2e file, 2026-12-02]
- [ ] Unit tests for translation, ordered records, missing/duplicate names, coalescing, advancement budget, stale wakes, failed-replacement cancellation. [VERIFIED: .planning/phases/05-headless-ui-test-framework/05-CONTEXT.md:19-26; src/window.rs:86-127]
- [ ] CI feature-on headless step and feature-off release step; retain default `--all-targets`. [VERIFIED: .github/workflows/rust.yml:13-18]
- [ ] Optional compile-fail/source-boundary assertion proving testing exports are absent without the feature if release check alone is judged too weak. [CITED: https://doc.rust-lang.org/cargo/reference/features.html]

## Security Domain

### Applicable ASVS Categories

| ASVS Category | Applies | Standard Control |
|---------------|---------|-----------------|
| V2 Authentication | no | No authentication boundary. [VERIFIED: .planning/REQUIREMENTS.md:9-13] |
| V3 Session Management | no | Mount identity is UI lifecycle, not auth session. [VERIFIED: src/window.rs:93-127] |
| V4 Access Control | no | Local test API has no authorization decision. [VERIFIED: .planning/phases/05-headless-ui-test-framework/05-CONTEXT.md:14-30] |
| V5 Input Validation | yes | Parser validation plus errors for invalid SXML, names, bounds, and non-settling advancement. [VERIFIED: src/sxml/parser.rs:331-365; .planning/phases/05-headless-ui-test-framework/05-CONTEXT.md:19-25] |
| V6 Cryptography | no | No crypto/secrets in scope. [VERIFIED: .planning/REQUIREMENTS.md:9-13] |

### Known Threat Patterns

| Pattern | STRIDE | Mitigation |
|---------|--------|------------|
| Invalid replacement corrupts live state | Tampering | Validate before mount; retain old host/subscriptions. [VERIFIED: src/application.rs:264-299] |
| Stale wake affects replacement | Tampering | Per-mount identity and subscription guards. [VERIFIED: src/window.rs:93-127] |
| Self-invalidating view loops forever | Denial of Service | Finite advancement budget + diagnostic. [VERIFIED: src/application/work_counts.rs:42-57] |
| Ambiguous name targets wrong bounds | Spoofing | Reject duplicates; list available names. [VERIFIED: .planning/phases/05-headless-ui-test-framework/05-CONTEXT.md:19-25] |
| Invalid geometry creates bad pointer input | Tampering | Require finite positive contained bounds for named click. [VERIFIED: src/components/button.rs:55-57; .planning/phases/05-headless-ui-test-framework/05-CONTEXT.md:19-26] |

## Sources

### Primary (HIGH confidence)

- `src/window.rs`, `src/application.rs`, and application test modules — retained lifecycle, scheduling, replacement. [VERIFIED: sources opened this session]
- `src/sxml/parser.rs`, `src/abstraction.rs`, `src/components/button.rs` — bound view, renderer, logical input, activation. [VERIFIED: sources opened this session]
- Retained counter example modules — real model/document/layout/recorder/pointer evidence. [VERIFIED: sources opened this session]
- `Cargo.toml`, `src/lib.rs`, `.github/workflows/rust.yml` — feature/module/CI baseline. [VERIFIED: sources opened this session]

### Secondary (MEDIUM confidence)

- https://doc.rust-lang.org/cargo/reference/features.html — Cargo defaults, feature activation, unification. [CITED: https://doc.rust-lang.org/cargo/reference/features.html]

### Tertiary (LOW confidence)

- None. [VERIFIED: findings are repository-derived or official Cargo documentation]

## Metadata

**Confidence breakdown:**

- Standard stack: HIGH — no new dependency; current Cargo/modules/traits opened and commands run. [VERIFIED: Cargo.toml:1-28; src/lib.rs:1-23]
- Architecture: HIGH — maps directly to current fields/methods and fake-surface/work-count tests. [VERIFIED: src/window.rs:16-174,253-360; src/application/work_counts.rs:27-117]
- Pitfalls: HIGH — replacement, stale wake, cancellation, coordinate, idle cases have regressions/locked criteria. [VERIFIED: src/application/binding_tests.rs:154-201,376-440; src/application/replacement_tests.rs:87-152; .planning/REQUIREMENTS.md:11-13]
- Cargo packaging: MEDIUM — official docs checked; new feature/module spellings remain delegated. [CITED: https://doc.rust-lang.org/cargo/reference/features.html; VERIFIED: .planning/phases/05-headless-ui-test-framework/05-CONTEXT.md:28-30]

**Research date:** 2026-12-02
**Valid until:** 2027-01-01
