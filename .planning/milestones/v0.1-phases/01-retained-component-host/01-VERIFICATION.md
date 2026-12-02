---
phase: 01-retained-component-host
verified: 2026-12-02T10:58:26Z
status: passed
score: 14/14 must-haves verified
covered_files: [".github/workflows/rust.yml", ".planning/phases/01-retained-component-host/01-01-PLAN.md", ".planning/phases/01-retained-component-host/01-01-SUMMARY.md", ".planning/phases/01-retained-component-host/01-02-PLAN.md", ".planning/phases/01-retained-component-host/01-02-SUMMARY.md", ".planning/phases/01-retained-component-host/01-03-PLAN.md", ".planning/phases/01-retained-component-host/01-03-SUMMARY.md", ".planning/phases/01-retained-component-host/01-04-PLAN.md", ".planning/phases/01-retained-component-host/01-04-SUMMARY.md", "Cargo.lock", "Cargo.toml", "examples/retained_counter.rs", "src/abstraction.rs", "src/application.rs", "src/components/scrollbar.rs", "src/lib.rs", "src/renderers/skia/renderer.rs", "src/sxml/parser.rs", "src/window.rs", "tests/e2e/retained_counter_windows.py"]
covered_digest: "v4:sha256:0a8a76230215b13d7c3f5324b8eeedc1d544d6f0979c8e69e7d12985feea6e28"
behavior_unverified: 0
overrides_applied: 0
decision_coverage: {honored: 1, total: 1, not_honored: []}
---

# Phase 1: Retained Component Host Verification Report

**Phase Goal:** As a Rust application author, I want to mount and retain a component I own through Slate UI's public traits, so that I can test it headlessly and render it safely in a real desktop window.

**Verified:** 2026-12-02T10:58:26Z
**Status:** passed
**Re-verification:** No — the prior report had no `gaps:` block, so this pass performed full-scope verification.

## User Flow Coverage

| Step | Expected | Evidence in the current codebase | Status |
| --- | --- | --- | --- |
| Implement an application-owned component | The consumer needs only public component/rendering contracts. | `examples/retained_counter/view.rs` implements public `Component` for `Zero`, `Panel`, and `CounterRoot`; `examples/retained_counter.rs` implements public `Renderer`. `src/lib.rs` re-exports those contracts. | ✓ VERIFIED |
| Test it without a window | Measurement, arrangement, nested draw order, and primitives are observable headlessly. | Focused `tests::measurement_reaches_the_leaf_before_arrange_at_double_density` passed: it asserts leaf measurement before arrange and exact recorded primitives. The landscape and portrait recording tests also passed in the full target run. | ✓ VERIFIED |
| Mount and retain in a desktop host | The root reaches the real rendering path, survives redraw and non-square resize. | `App::mount` resolves a live public handle then calls `AppWindow::mount`; `AppWindow::draw_frame` renders the retained `Box<dyn Component>` into `RenderSurface`. Focused `window::tests::non_square_resize_reuses_root` passed. The parent verifier ran all 11 Windows E2E cases successfully this pass, including visible landscape/portrait, exposure, minimize/restore, and clean close. | ✓ VERIFIED |
| Handle failure and lifecycle boundaries | Stale handles/late events cannot corrupt live content; recoverable surface errors remain diagnosable. | Focused `stale_handle_cannot_reach_reused_slot`, `late_window_events_are_harmless`, and `surface_failures_are_terminal_and_diagnostic` all passed. `SurfaceError` retains an operation and error source. | ✓ VERIFIED |
| Minimize and restore | A zero drawable size suspends work and restores the retained root at the next positive size. | Focused `zero_size_suspend_restore_reuses_root` passed; the E2E run also exercised minimize/restore on the actual Windows window. | ✓ VERIFIED |

## Goal Achievement

### Observable Truths

| # | Truth | Status | Evidence |
| --- | --- | --- | --- |
| 1 | An external component needs only its public traits; a headless test verifies measure, arrange, nested paint order, and rendered primitives. | ✓ VERIFIED | The example uses public `Component`/`Renderer` imports; its focused recording test passed and asserts the leaf's pre-arrange constraint plus the ordered rectangle stream. |
| 2 | A desktop application can mount its root on Skia and retain it across redraw and non-square resize. | ✓ VERIFIED | `App::mount` → `AppWindow::mount` → `draw_frame` → `RenderSurface::renderer`; `non_square_resize_reuses_root` passed, and the supplied current-run Windows E2E evidence verified the real Skia window at both aspect ratios. |
| 3 | Closing or late events cannot corrupt live content, and a stale public handle cannot address a replacement slot. | ✓ VERIFIED | `resolve_mut` validates index, generation, and lifecycle predicate for public mutation. Focused stale-handle and late-event tests passed, including a still-live second window. |
| 4 | Recoverable surface creation or presentation failures identify the failed operation and leave a documented caller state. | ✓ VERIFIED | `SurfaceError` has `SurfaceOperation`, `Display`, and `Error::source`; create/resize/present failures become terminal or leave no slot, and focused error-path tests passed. The example prints the propagated error to stderr and exits unsuccessfully. |
| 5 | Zero drawable size has defined suspension behavior and restoration returns the sample to a usable rendered state. | ✓ VERIFIED | `AppWindow::resize` enters `Suspended` before backend/layout work; positive resize restores `Live`, layouts the retained mount, and requests redraw. Focused suspend/restore and supplied Windows E2E evidence passed. |
| 6 | The host invokes one owned root while each application container traverses its own children. | ✓ VERIFIED | `AppWindow::layout_root` and `draw_frame` call only the mounted root; `Panel` and `CounterRoot` own child measure/arrange/render traversal. |
| 7 | The external example compiles against the public API without expanding `Component` with declarative-only methods. | ✓ VERIFIED | `Component` and `DeclarativeComponent` remain distinct in `src/abstraction.rs`; `src/sxml/parser.rs` uses the latter only for declarative construction. `cargo test --locked --all-targets` compiled the external example target. |
| 8 | The recording renderer observes exact nested non-square geometry headlessly. | ✓ VERIFIED | The passed recording tests assert ten exact draw operations for 480×320 and 320×480, including ordered background, panel, numeral, and outline geometry. |
| 9 | Redraw and resize retain one tree and frames are produced only on `RedrawRequested`. | ✓ VERIFIED | Public `redraw` only calls `request_redraw`; `ApplicationHandler::window_event` calls `draw_frame` only for `RedrawRequested`. The full suite passed `public_redraw_schedules_without_producing_a_frame`, retained-root, and resize tests. |
| 10 | Both renderers consume the same arranged geometry with one drawable conversion using the current scale. | ✓ VERIFIED | `AppWindow` produces one `ScaleScope` for layout and rendering; `SkiaRenderer` applies that scope at primitive boundaries. The full suite passed fractional-scale and scale-change regression tests. |
| 11 | Public handle mutations validate bounds, accepted lifecycle state, and exact generation before use. | ✓ VERIFIED | `close`, `resize`, `redraw`, and `mount` all enter `resolve_mut`; its checked generation reuse path never reissues an exhausted slot. Focused stale-handle test passed. |
| 12 | Close/destroy and unknown native events leave unrelated roots usable. | ✓ VERIFIED | Unknown IDs return without error; closing/late events for one slot do not prevent the second slot from rendering. Focused late-event test passed. |
| 13 | Creation and presentation diagnostics reach the caller even when no drawable surface is available. | ✓ VERIFIED | `App::insert_surface_result` maps creation failures to `CreateSurface`; `AppBuilder::run` returns `last_error`; the example's `main` sends the formatted error to stderr. Focused creation and presentation tests passed. |
| 14 | Zero size suspends frame work, retains the root, and resumes it on a positive size. | ✓ VERIFIED | The `Suspended` branch performs no resize/layout/draw/present work; restoration performs exactly the required backend resize, layout, redraw, and frame. Focused suspend/restore test passed. |

**Score:** 14/14 truths verified (0 present, behavior-unverified)

### Required Artifacts

| Artifact | Expected | Status | Details |
| --- | --- | --- | --- |
| `src/lib.rs` | Public consumer boundary | ✓ VERIFIED | Re-exports `Component`, `Renderer`, `SurfaceError`, and `SurfaceOperation`; the external example imports them. |
| `src/abstraction.rs` | Separate component, renderer, and surface-error contracts | ✓ VERIFIED | Substantive trait implementations and operation/source-preserving error type; used by host, parser, renderer, and example. |
| `examples/retained_counter.rs` | External component target, recording proof, and native entry point | ✓ VERIFIED | Contains recording renderer and 13 headless tests; native `run` wires `AppBuilder` to `SkiaRenderer` and reports returned errors. |
| `src/sxml/parser.rs` | Declarative construction stays separate from retained component API | ✓ VERIFIED | Imports both traits and confines construction APIs to `DeclarativeComponent`; it does not extend `Component`. |
| `src/application.rs` | Generation-safe public host and native event routing | ✓ VERIFIED | Implements central resolver, mount/resize/redraw/close APIs, event dispatch, and focused lifecycle tests. |
| `src/window.rs` | Retained mount and live/suspended/failed lifecycle | ✓ VERIFIED | Owns `Box<dyn Component>`, explicit `WindowState`, resize/suspend/restore, and frame rendering. |
| `src/renderers/skia/renderer.rs` | Fallible resizable Skia/OpenGL surface | ✓ VERIFIED | Implements `RenderSurface`, requests native redraw, rebuilds on positive resize, and returns errors rather than flattening recoverable causes. |

### Key Link Verification

| From | To | Via | Status | Details |
| --- | --- | --- | --- |
| External example | Public contracts | Consumer imports and implements `Component` and `Renderer` | WIRED | Direct imports and implementations in the example; compiled and tested as an example target. |
| SXML parser | Declarative contract | Construction uses `DeclarativeComponent`, not extra `Component` methods | WIRED | Direct crate import and typed parser APIs in `src/sxml/parser.rs`. |
| Native example | Application host | `AppBuilder` callback creates a surface and mounts the app-owned view | WIRED | `run` constructs `AppBuilder`, uses its resumed callback, and supplies `SkiaRenderer` as `RenderSurface`. |
| Application | Retained window | Public mount/resize/redraw/close route through one resolved `AppWindow` | WIRED | Direct `AppWindow` ownership and calls in `src/application.rs`; focused stale-event tests passed. |
| Retained window | Skia renderer | Positive resize prepares surface; redraw borrows same root and surface | WIRED | `AppWindow::resize` calls surface resize before layout; `draw_frame` renders through `surface.renderer()` then finishes. |
| Skia backend | Public error boundary | Backend errors are wrapped with an operation and retain `source` | WIRED | `SurfaceError::new` wraps backend create/resize/present errors; source-chain tests passed. |
| Terminal/suspended state | Event routing | Later events no-op or close safely according to lifecycle state | WIRED | `is_operable`, `is_live`, `can_close`, and event guards are used by application routing; lifecycle regressions passed. |
| Application result | Example diagnostics | `AppBuilder::run` error reaches caller stderr | WIRED | `run()?` propagates to `main`, which prints `{error}` and returns failure. |

### Data-Flow Trace (Level 4)

| Artifact | Data Variable | Source | Produces Real Data | Status |
| --- | --- | --- | --- | --- |
| `src/window.rs` | Mounted `Box<dyn Component>` | Public app mount or consumer-created view | The actual component's measure/arrange/render methods feed each frame | ✓ FLOWING |
| `src/window.rs` → Skia renderer | `ScaleScope` and arranged primitives | Current drawable size and scale factor | Geometry reaches `RenderSurface::renderer()` during `RedrawRequested` | ✓ FLOWING |
| `examples/retained_counter.rs` | Recorded primitive stream / native pixels | `CounterRoot` and nested external components | Exact headless primitive assertions and independent Windows screen-pixel E2E assertions | ✓ FLOWING |

### Behavioral Spot-Checks

| Behavior | Command | Result | Status |
| --- | --- | --- | --- |
| Workspace headless regression suite | `cargo test --locked --all-targets` | 50 library + 13 example tests passed; 0 failed/ignored | ✓ PASS |
| Nested measurement before arrange | `cargo test --locked --example retained_counter tests::measurement_reaches_the_leaf_before_arrange_at_double_density -- --exact` | 1 passed | ✓ PASS |
| Retained root on non-square resize | `cargo test --locked --lib window::tests::non_square_resize_reuses_root -- --exact` | 1 passed | ✓ PASS |
| Stale handle cannot mutate reused slot | `cargo test --locked --lib application::tests::stale_handle_cannot_reach_reused_slot -- --exact` | 1 passed | ✓ PASS |
| Late events preserve another live root | `cargo test --locked --lib application::tests::late_window_events_are_harmless -- --exact` | 1 passed | ✓ PASS |
| Terminal presentation diagnostic | `cargo test --locked --lib window::tests::surface_failures_are_terminal_and_diagnostic -- --exact` | 1 passed | ✓ PASS |
| Zero-size suspension and restoration | `cargo test --locked --lib window::tests::zero_size_suspend_restore_reuses_root -- --exact` | 1 passed | ✓ PASS |
| Real Windows lifecycle | Parent-run `python tests/e2e/retained_counter_windows.py` | 11/11 current Windows E2E cases passed; not rerun concurrently | ✓ PASS |

### Probe Execution

No phase-declared `probe-*.sh` files exist. The Windows E2E suite is a native regression test, not a phase probe; its successful current-run result is recorded above.

### Requirements Coverage

| Requirement | Source Plan | Description | Status | Evidence |
| --- | --- | --- | --- | --- |
| API-01 | 01-01 | External application target mounts its own component using public API | ✓ SATISFIED | External example trait implementations and all-target compilation. |
| API-02 | 01-01 | Headless nested measure/arrange/draw-order recording test | ✓ SATISFIED | Focused measurement test and recording matrix passed. |
| WIN-01 | 01-02, 01-04 | Retained root renders on Skia across redraw and non-square resize | ✓ SATISFIED | Host behavior tests plus supplied 11/11 Windows E2E result. |
| WIN-02 | 01-03 | Late events and stale slot handles spare other live content | ✓ SATISFIED | Focused stale-handle and late-event tests passed. |
| WIN-03 | 01-04 | Diagnosable recoverable surface failures and zero-size recovery | ✓ SATISFIED | Focused source/terminal and suspension tests passed; Windows E2E restored the real window. |

No Phase 1 requirements are orphaned: all five roadmap-mapped IDs appear in at least one Phase 1 plan.

### Decision Coverage

All trackable CONTEXT.md decisions are honored by shipped artifacts (1/1). D-01 is directly evidenced by root-only host calls and container-owned child traversal.

### Test Quality Audit

| Test File | Linked Req | Active | Skipped | Circular | Assertion Level | Verdict |
| --- | --- | ---: | ---: | --- | --- | --- |
| `examples/retained_counter.rs` | API-01, API-02, WIN-01 | 13 | 0 | No | Value / behavioral | ✓ PASS |
| `src/window.rs` | WIN-01, WIN-03 | 6 | 0 | No | Behavioral state transitions | ✓ PASS |
| `src/application.rs` | WIN-01, WIN-02, WIN-03 | 10 relevant | 0 | No | Behavioral lifecycle and error assertions | ✓ PASS |
| `src/renderers/skia/renderer.rs` | WIN-03 | 4 | 0 | No | Value / source-chain | ✓ PASS |
| `tests/e2e/retained_counter_windows.py` | WIN-01, WIN-03 | 11 | 0 | No | Independent native pixel and lifecycle behavior | ✓ PASS |

Disabled requirement tests: 0. Circular expected-output patterns: 0. The E2E script writes temporary malformed/replacement documents as input fixtures only; it does not generate expected pixels from the system under test.

### Anti-Patterns Found

No unreferenced `TBD`/`FIXME`/`XXX`, placeholder output, disabled tests, or hardcoded empty user-visible data were found in the Phase 1 implementation files. The all-target test run emits four Rust compiler warnings in legacy imports/parameters, but none creates a Phase 1 stub, broken link, or test failure.

### Human Verification Required

None. Phase 1's deferred real-window checklist was covered more specifically by the parent verifier's successful 11-case Windows E2E run in this verification pass; it exercised visible geometry, portrait resize, exposure, minimize/restore, and close.

### Gaps Summary

None. The prior report contained no open gaps; this independent full-scope pass found all roadmap success criteria, plan-level must-haves, artifact wiring, data flow, and requirement-linked tests present and exercised.

---

_Verified: 2026-12-02T10:58:26Z_
_Verifier: the agent (gsd-verifier)_

## Desktop harness follow-up

Reviewed the test-only placement and opt-in changes in e471d96 and 768f743. The full 11-case Windows suite passed after positioning the window. The subsequent opt-in guard was verified without touching the desktop. Existing pixel and gesture assertions remain intact. One intermittent initial screenshot failure has an unconfirmed cause.

## Acceptance regression check

Reviewed the additive control registry and desktop runner changes. The custom-component fixture now embeds examples/retained_counter/bound_counter.sxml. The accepted example lives under examples/counter. The locked all-target run passed all 67 tests, including earlier host and fixture regressions. Native evidence above is historical.
