---
phase: 01-retained-component-host
verified: 2026-12-01T14:17:13Z
status: gaps_found
score: 7/14 must-haves verified
covered_files: [".github/workflows/rust.yml",".planning/phases/01-retained-component-host/01-01-PLAN.md",".planning/phases/01-retained-component-host/01-01-SUMMARY.md",".planning/phases/01-retained-component-host/01-02-PLAN.md",".planning/phases/01-retained-component-host/01-02-SUMMARY.md",".planning/phases/01-retained-component-host/01-03-PLAN.md",".planning/phases/01-retained-component-host/01-03-SUMMARY.md",".planning/phases/01-retained-component-host/01-04-PLAN.md",".planning/phases/01-retained-component-host/01-04-SUMMARY.md","Cargo.lock","Cargo.toml","examples/retained_counter.rs","src/abstraction.rs","src/application.rs","src/color.rs","src/components/scrollbar.rs","src/data/length.rs","src/data/rectangle.rs","src/data/scale_scope.rs","src/data/size.rs","src/lib.rs","src/main.rs","src/renderers.rs","src/renderers/skia/renderer.rs","src/sxml.rs","src/sxml/parser.rs","src/window.rs"]
covered_digest: "v4:sha256:e0aed43c027b8fd0d64f9e2f65a5dc654eb9574f17276ca4ef853e92384c3b46"
behavior_unverified: 2
overrides_applied: 0
decision_coverage: {honored: 1, total: 1, not_honored: []}
gaps:
  - truth: "The external headless test verifies measure, arrange, nested draw order, and rendered primitives."
    status: partial
    reason: "Exact rectangles establish arranged geometry and paint order. The test discards the root measurement and has no observable assertion for nested measurement."
    artifacts:
      - path: examples/retained_counter.rs
        issue: "draw_frame ignores the measurement result. Both container measure calls can disappear without changing the asserted recording."
    missing:
      - "Exercise nested measurement and assert the constraints, desired sizes or traversal in a test that fails if a container skips its child."
  - truth: "Recoverable surface failure identifies the operation, preserves its source and returns a defined caller state."
    status: failed
    reason: "An empty GL configuration iterator panics during native creation. Several native error wrappers also omit their underlying source."
    artifacts:
      - path: src/renderers/skia/renderer.rs
        issue: "The config picker unwraps reduce at line 133. Errors implements Error without source at line 62, including for variants wrapping glutin errors."
    missing:
      - "Return a creation error for zero matching configurations, with an independent test of the actual selection boundary."
      - "Expose wrapped backend causes through Error::source and test a resize/re-wrap failure through the terminal host transition."
  - truth: "A stale public handle cannot address a replacement window, and all public mutations use the same live-slot resolver."
    status: failed
    reason: "At maximum generation, reuse issues an identical handle. Mount separately implements the validity check."
    artifacts:
      - path: src/application.rs
        issue: "insert_surface uses saturating_add at line 143. App::mount accesses the vector directly at line 211."
    missing:
      - "Retire exhausted slots or otherwise prevent generation reuse, and exercise this boundary with a seeded slot."
      - "Route mount through the shared mutable resolver and exercise stale mount, close, resize and redraw."
  - truth: "The host renders only on RedrawRequested."
    status: failed
    reason: "The public redraw method immediately renders and presents on the caller's stack. This bypasses winit scheduling."
    artifacts:
      - path: src/application.rs
        issue: "App::redraw at line 177 invokes AppWindow::redraw directly."
    missing:
      - "Have the public operation schedule a redraw and make the event handler the sole frame producer. Check frame counts before and after the event."
  - truth: "The same arranged logical geometry is converted using the current drawable scale."
    status: failed
    reason: "The host reads the native scale only when constructing a slot. A scale change leaves later arrangement and drawing at the old DPI."
    artifacts:
      - path: src/window.rs
        issue: "AppWindow::new samples the scale at line 37. Resize reuses the saved value."
      - path: src/application.rs
        issue: "handle_window_event ignores ScaleFactorChanged."
    missing:
      - "Refresh the slot scale on a DPI change, relayout the retained component at the resulting client size, and test a change between different scales."
behavior_unverified_items:
  - truth: "The actual Skia window retains the expected visible content through redraw and non-square resize."
    test: "At 480×320 and 320×480 logical client sizes inspect the panel and numeral, then cover and uncover the window."
    expected: "A centered 320×160 panel moves to (24,160) at 272×160 in portrait. The same image returns on exposure."
    why_human: "Retained identity and geometry pass separate headless tests. The native portrait and exposure pixels have no available verification artifact."
  - truth: "Minimizing and restoring the native sample returns it to a usable rendered state."
    test: "Minimize the native window and restore it, then close it."
    expected: "One window returns with the original panel and numeral. Closing exits cleanly."
    why_human: "The fake surface proves zero-size suspension, but cannot display or inspect the restored native client."
---

# Phase 1 Retained Component Host verification

## User Flow Coverage

**User story**  
As a Rust application author, I want to mount and retain a component I own through Slate UI's public traits, so that I can test it headlessly and render it safely in a real desktop window.

| Step | Expected | Evidence | Result |
|---|---|---|---|
| Write and test a component | The consumer implements three retained methods and can verify the layout and paint of its children. | The feature-free example compiled. Its two recording tests passed. Neither observes whether the container measures its child. | Partial |
| Launch the native example | A white client contains the light-gray panel and outlined zero. | The default-feature example compiled. Plan 04 records an initial native observation. The checkout has no Phase 1 capture to inspect independently. | Previously observed |
| Resize, uncover, minimize and restore | The same component stays centered, draws at the current scale and reappears after restore. | Headless tests passed at both geometries and through suspension. The native portrait, exposure and restored images await inspection. A monitor scale change leaves the host with its initial scale. | Gap and pending visual checks |
| Close or handle a surface error | Closing releases the window. A recoverable failure reaches the caller with its cause. | Two-window close/destroy routing and injected failure tests passed. A driver returning zero matching GL formats can reach an unwrap before the host receives a result. | Gap |

**Verdict** — `gaps_found` at commit `3dae604`, initial verification. Five implementation or test gaps and two pending native observations account for the seven unverified truths. The review used the four plans, their summaries for locating evidence, the UI specification, the locked backend source and the actual production and test paths. No previous verification or overrides existed.

## Observable truths

Rows 1–5 cover the five roadmap success criteria. Rows 6–14 preserve additional plan detail. Overlapping plan claims about visible native resize and restore are included in rows 2 and 5.

| # | Truth | Result | Evidence |
|---|---|---|---|
| 1 | An external example uses the needed public traits. Its headless test verifies measure, arrange, paint order and primitives. | FAILED | The exact primitive vectors in `examples/retained_counter.rs:324` and `:345` prove placement and nested draw order. The test calls measure at line 316, discards the result, and checks no measure calls. Arrange derives the geometry independently. |
| 2 | A desktop application can see its programmatic root on Skia and retain it across redraw and non-square resize. | PRESENT_BEHAVIOR_UNVERIFIED | The native factory and mount are connected, and host identity and resize tests passed. Native portrait and exposure pixels are outstanding. |
| 3 | Close/late events spare live content, and stale handles cannot address replacements that reuse a slot. | FAILED | Close/destroy isolation and rejection after one reuse passed. A vacant slot already at `usize::MAX` receives the same maximum generation on reuse in `src/application.rs:143`. This is a finite-counter boundary, distinct from the ordinary one-reuse test. |
| 4 | Recoverable create and present failures identify the operation and leave a defined caller state, including the plan's source and terminal-state guarantees. | FAILED | Injected create allocates no slot. Injected present retains the root and suppresses a retry. The native config-selection panic and missing nested error sources break the full guarantee. |
| 5 | Zero-size minimize and restore returns the actual sample to a usable rendered state. | PRESENT_BEHAVIOR_UNVERIFIED | The host transition passed with a fake surface. Plan 04 records native transitions but leaves restored client pixels unverified. |
| 6 | The host invokes one owned root. Each application container owns its child's traversal. | VERIFIED | `AppWindow::layout_root/redraw` call the root. `CounterRoot` delegates to `Panel`, which delegates to `Zero`, in each production method. |
| 7 | The external example compiles against the public API without SXML methods. | VERIFIED | The feature-free example test compiled and the default-feature example checked. The three types implement `Component`. `DeclarativeComponent` is separate. |
| 8 | The recording renderer observes the exact nested non-square geometry headlessly. | VERIFIED | Two passing exact tests compare the ten operations with independently specified coordinates and colors at the two reference sizes. |
| 9 | Redraw and resize retain one tree and frames are produced only on RedrawRequested. | FAILED | Retention and resize-before-draw passed. `App::redraw` immediately invokes `AppWindow::redraw`, so a consumer can present before any redraw event. |
| 10 | Both renderers use the same arranged geometry with one drawable conversion using the current scale. | FAILED | They share the component tree. The Skia renderer converts at the edge, but the host keeps the original scale on `ScaleFactorChanged`. The recording fixtures all use scale 1. |
| 11 | Public handle mutations check bounds, operable state and exact generation before use. | VERIFIED | Close/resize/redraw use `resolve_mut`. Mount repeats its predicate. The boundary weakness in row 3 concerns issuance of identical handles. |
| 12 | Close/destroy and unknown events leave unrelated roots usable. | VERIFIED | `late_window_events_are_harmless` checks two distinct IDs, live draw/present counts, absence of error, and exit on final destruction. |
| 13 | The example can emit the approved creation/presentation diagnostics with no drawable surface. | VERIFIED | `SurfaceError::fmt` produces the tested messages. `AppBuilder::run` returns the error, and the example writes it to stderr at line 295. Row 4 covers failures that bypass this path. |
| 14 | On zero size the host retains the root, suspends all frame work and restores it on a positive size. | VERIFIED | `zero_size_suspend_restore_reuses_root` checks no resize/layout/draw/present during suspension and successful resize, layout, draw and present with zero root drops on restore. |

**Score** — 7/14. Two truths are present in code and await native observation.

## Artifact, wiring and data-flow evidence

| Plan artifacts and links | Source-to-effect trace | Result |
|---|---|---|
| 01 public contracts and example | `src/lib.rs` re-exports `Component` and `Renderer`. The example imports both. `src/sxml/parser.rs` works with `DeclarativeComponent`. | Wired |
| 02 example → application → window → Skia | The example passes the real Skia factory to `AppBuilder::run`. Its resumed callback creates and mounts `Box<CounterRoot>`. Native resize updates the drawable/target and layout. Native redraw borrows the same root. | Wired, with the extra synchronous frame path in row 9 |
| 03 handle → slot | `resolve_mut` gates three operations. Mount implements its own predicate. The declared shared resolver link is incomplete. | Partial |
| 04 Skia → host → caller | Resize/re-wrap and swap return results. The window tags resize and presentation failures and enters Failed. Zero size enters Suspended. The application consumes native event errors and exits. Stderr is independent of the surface. | Wired with a gap at native creation |
| Dynamic panel and zero | Real client extent → slot dimensions and scale → root/child arrangement → translations and rectangles → Skia canvas → swap. The static numeral is required by the UI specification. The 480×320 and 320×480 recordings match the reference values. | Flowing at the initial scale |

The artifact query passed 11/13 declared artifact entries. Its two unsuccessful literal checks put the window title and presentation sentence in the example file. The actual title is in the Skia window attributes and the diagnostic is in the public error formatter, both reachable from the example. The key-link query recognized none of the nine Rust links by filename. The table traces their Rust imports, callbacks, dynamic dispatch and return values directly.

## Behavioral checks

Each named test ran independently. The rebuilt native library test binary and the feature-free example test binary were invoked with the fully qualified name and `--exact`. Each reported one pass and zero ignored.

| Target | Named tests | Verified observations |
|---|---|---|
| Feature-free example | `tests::recording_renderer_landscape_path`, `tests::recording_renderer_contract_matrix` | Exact landscape and portrait output, constrained positive geometry, repeatability after a fresh layout. |
| Library, window | `window::tests::retained_root_survives_redraw`, `window::tests::non_square_resize_reuses_root` | Draw/present counts, dimensions and root retention. |
| Library, registry | `application::tests::stale_handle_cannot_reach_reused_slot`, `application::tests::late_window_events_are_harmless` | One ordinary reuse rejects stale close. Late events preserve the second window. |
| Library, failures | `application::tests::surface_failures_are_terminal_and_diagnostic_creation`, `window::tests::surface_failures_are_terminal_and_diagnostic` | Injected error source and diagnostic, no slot on failed create, no second present after failure. |
| Library, suspension | `window::tests::zero_size_suspend_restore_reuses_root` | Suspension and positive restore through the same root. |
| Default example | `cargo check --locked --example retained_counter` | Passed. |

No phase shell probes were declared. The recording matrix reruns measure/arrange before its second frame, so the repeat assertion alone cannot establish redraw without relayout. The host test separately establishes this for its fake root. The fake resize always succeeds. Terminal behavior after a failed resize/re-wrap needs its own assertion.

## Requirements and decision coverage

| Requirement | Plans | Status | Basis |
|---|---|---|---|
| API-01 | 01 | Satisfied | Public consumer, real mount, separate headless build. |
| API-02 | 01 | Blocked | Nested measurement lacks the required test oracle. |
| WIN-01 | 02, 04 | Needs human at the reference sizes | The retained host tests pass. Native portrait, exposure and restored pixels remain open. The plan's DPI and scheduling issues also affect this host. |
| WIN-02 | 03 | Blocked at generation exhaustion | Ordinary close/reuse and late event isolation pass. |
| WIN-03 | 04 | Blocked | Native no-config failure can unwind. Headless suspension and ordinary injected failures pass. |

All five phase IDs map to plans. The decision coverage query found the one trackable CONTEXT.md decision honored by shipped artifacts. The later roadmap phases cover SXML parsing and binding and final regression coverage. These Phase 1 contract gaps remain actionable here.

## Failure evidence and anti-pattern scan

The native picker in `src/renderers/skia/renderer.rs:133` assumes at least one match. Locked `glutin-winit 0.5.0/src/lib.rs:136–137` passes the iterator straight to the picker. In locked `glutin 0.32.1/src/api/wgl/config.rs:249–265`, the ARB path sets the vector length to the driver's reported count and returns its iterator without a nonempty check. Zero matches therefore reach `reduce(...).unwrap()` before any host operation tag exists. The injected creation test starts with a preconstructed `Err` one boundary later. Native `Errors` also wraps GL/context errors but has an empty `impl Error`, which cuts off the underlying source chain.

No unreferenced TBD/FIXME/XXX markers or ignored requirement tests were found in phase implementation files. The declarative scrollbar hooks and parser lookup remain Phase 2 work as recorded in the ledger. The legacy `AppWindow::set_window_content` method is a no-op. The verified programmatic example calls `App::mount`.

## Human verification required

Plan 04's five native checks remain recorded here. The executor reported the startup image and clean exit. The checkout's tracked `output.png` predates the phase. The outstanding parts are portrait, redraw after exposure and restored appearance. No native UI automation was performed during this verification.

1. At 480×320 logical client size, confirm the centered light-gray 320×160 panel, dark rectangular zero, inset outline and white background.
2. Resize to approximately 320×480. Confirm the panel moves to (24,160) and becomes 272×160 without clipping or swapped axes.
3. Cover and uncover the window. Confirm that the panel and zero return unchanged.
4. Minimize to zero drawable size and restore. Confirm one usable window displays the same geometry.
5. Close the window and confirm a clean exit.

The user's native observations can resolve rows 2 and 5. The five recorded gaps require implementation or test changes.

_Verifier: gsd-verifier_
