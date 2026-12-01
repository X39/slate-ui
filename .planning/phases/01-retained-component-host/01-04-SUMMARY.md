---
phase: 01-retained-component-host
plan: 04
subsystem: ui
tags: [rust, winit, skia, surface-errors, zero-size-suspension]
requires:
  - phase: 01-retained-component-host
    provides: Retained window slots, fallible render surfaces, and generation-safe lifecycle from Plans 02-03
provides:
  - Operation-tagged surface errors with preserved backend sources
  - Terminal failed-surface behavior that retains the mounted root and suppresses retries
  - Zero-size suspension and positive-size restore of the same root and backend surface
  - Native Win32 launch evidence for the 480x320 retained counter
affects: [static-sxml-view, native-backends, diagnostics]
actuals:
  tokens: 6073
  tasks: 2
  commits: 4
commits: 4
plan_head_before: b48bd533b579aa0b667496dc5701298997839685
plan_head_after: 8dc4192b393e9c9170417dfbbb274b3208889494
tech-stack:
  added: []
  patterns: [operation-tagged source errors, terminal surface state, zero-size suspension]
key-files:
  created: []
  modified: [src/abstraction.rs, src/application.rs, src/window.rs, src/renderers.rs, src/renderers/skia/renderer.rs, src/lib.rs, examples/retained_counter.rs]
key-decisions:
  - "Surface failures retain both a stable operation label and the original backend error through Error::source."
  - "Zero drawable size is a reversible suspended state; positive restore reuses the same surface and component root."
  - "A resize or present failure is terminal for that surface and later native work becomes a no-op."
patterns-established:
  - "Backend failure policy: tag once at the host boundary, preserve the source, retain ownership, and never retry a terminal surface."
  - "Native suspension policy: zero size performs no backend, layout, redraw, draw, or present work."
requirements-completed: [WIN-01, WIN-03]
coverage:
  - id: D1
    description: "Creation, resize, and presentation failures are operation-tagged, source-preserving, terminal, and non-retrying."
    requirement: WIN-03
    verification:
      - kind: integration
        ref: "cargo test --locked --lib surface_failures_are_terminal_and_diagnostic"
        status: pass
    human_judgment: false
  - id: D2
    description: "Zero drawable size suspends all work and a positive size restores the same root and surface."
    requirement: WIN-03
    verification:
      - kind: integration
        ref: "cargo test --locked --lib zero_size_suspend_restore_reuses_root"
        status: pass
      - kind: integration
        ref: "cargo test --locked --all-targets"
        status: pass
    human_judgment: false
  - id: D3
    description: "The real Win32/Skia sample renders the approved counter and survives portrait resize and minimize/restore."
    requirement: WIN-01
    verification:
      - kind: automated_ui
        ref: "Windows Graphics Capture of the running Slate UI counter at 480x320"
        status: pass
      - kind: manual_procedural
        ref: "01-04-PLAN.md human-check steps 2-4 (portrait pixels and post-restore visual stability)"
        status: unknown
    human_judgment: true
    rationale: "The initial native frame was captured and the Win32 resize/minimize/restore state transitions completed, but Computer Use was stopped with Escape before portrait and restored client pixels were recaptured."
duration: 10min
completed: 2026-12-01
status: complete
---

# Phase 1 Plan 4: Surface Failure, Suspension, and Native Evidence Summary

**Operation-tagged terminal surface errors and zero-size suspension now preserve the mounted root across backend failures, resize, and restore.**

## Performance

- **Duration:** 10 min
- **Started:** 2026-12-01T14:01:46Z
- **Completed:** 2026-12-01T14:11:17Z
- **Tasks:** 2
- **Files modified:** 7

## Accomplishments

- Added `SurfaceOperation` and `SurfaceError` so create, resize, and present failures retain their operation and original error source.
- Made resize/present failures terminal without dropping the mounted component root or retrying failed backend work.
- Added explicit zero-size suspension that performs no backend/layout/frame work and restores the same root on the next positive size.
- Replaced recoverable Skia creation, target-wrapping, dimension-conversion, and buffer-swap panics with fallible results.
- Launched the real Win32/Skia sample, observed the approved 480x320 frame through Windows Graphics Capture, exercised landscape/portrait/minimize/restore/close through Win32, and confirmed clean process exit.

## Task Commits

1. **Task 1 RED: terminal present failure regression** - `f830938` (test)
2. **Task 1 GREEN: terminal operation/source diagnostics** - `dc9f241` (feat)
3. **Task 2 RED: zero-size suspension regression** - `e3dc685` (test)
4. **Task 2 GREEN: suspend and restore surfaces** - `8dc4192` (feat)

## TDD Evidence

- **RED 1:** `surface_failures_are_terminal_and_diagnostic` failed because a second redraw attempted another presentation after the first backend failure.
- **GREEN 1:** The failed surface enters terminal state, retains its root, returns `PresentFrame` plus the injected cause, and suppresses later work; creation failures allocate no slot.
- **RED 2:** `zero_size_suspend_restore_reuses_root` failed because zero size left the window in `Live` state.
- **GREEN 2:** Zero size enters `Suspended` without backend or frame work, while positive restore performs one resize/layout/redraw request and reuses the original root.

## Files Created/Modified

- `src/abstraction.rs` - Public surface operation/error contract and fallible render-surface boundary.
- `src/application.rs` - Creation error propagation plus failed/suspended event routing.
- `src/window.rs` - Terminal failed and reversible suspended states with deterministic regressions.
- `src/renderers.rs` - Skia module gating aligned to the supported `skia-gl` feature.
- `src/renderers/skia/renderer.rs` - Checked creation/resize target setup and fallible presentation.
- `src/lib.rs` - Public exports for the surface diagnostic contract.
- `examples/retained_counter.rs` - Caller-side approved diagnostic reporting.

## Decisions Made

- Terminal backend failure retains application-owned state but disables all further work for that native surface.
- Zero size remains operable for lifecycle and handle resolution while rendering stays suspended.
- The remaining config-picker `unwrap` is an invariant forced by glutin-winit's `FnOnce(Iterator<Config>) -> Config` API; all recoverable surface paths are result-based.

## Deviations from Plan

None - plan implementation executed as specified.

## Known Stubs

None introduced by this plan.

## Automated Checks

- `cargo test --locked --lib surface_failures_are_terminal_and_diagnostic` - 2 passed.
- `cargo test --locked --lib zero_size_suspend_restore_reuses_root` - 1 passed.
- `cargo test --locked --all-targets` - 13 library and 2 example tests passed; binary target passed.
- `cargo check --locked --no-default-features --lib --example retained_counter` - passed.
- Native process - launched, rendered the expected initial frame, accepted real Win32 landscape/portrait and minimize/restore transitions, and closed cleanly.

## Remaining Human Verification

Computer Use was stopped with Escape after the initial 480x320 capture. The phase verifier should complete these exact visual checks:

1. Resize the `Slate UI counter` client to approximately 320x480 and confirm the panel moves to the portrait position without swapped axes, clipping, or visible reconstruction.
2. Cover/uncover the window and confirm the same content remains stable.
3. Minimize and restore; confirm the same root returns with no panic or duplicate window.

This unrun visual portion is recorded in `.planning/WINDOWS.md` as an open `unrun-verify` entry.

## Issues Encountered

- Screen-coordinate pixel capture was DPI-virtualized and sampled content beneath the OpenGL window, so the misleading PNGs were discarded. Windows Graphics Capture then verified the actual native client directly.
- The follow-up Computer Use resize was interrupted with Escape; no further computer-control calls were made.

## User Setup Required

None.

## Next Phase Readiness

- Phase 1 implementation and automated verification are complete.
- The parent phase verifier retains the three visual checks above; Phase 2 was not started.

## Self-Check: PASSED

- Confirmed all seven modified source/example files exist.
- Confirmed task commits `f830938`, `dc9f241`, `e3dc685`, and `8dc4192` are ancestors of HEAD.

---
*Phase: 01-retained-component-host*
*Completed: 2026-12-01*
