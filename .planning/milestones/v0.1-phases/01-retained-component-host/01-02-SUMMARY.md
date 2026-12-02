---
phase: 01-retained-component-host
plan: 02
subsystem: ui
tags: [rust, winit, skia, retained-mode, redraw]
requires:
  - phase: 01-retained-component-host
    provides: Public retained component and recording renderer contracts from Plan 01
provides:
  - Resumed-driven native surface creation and public root mount
  - Retained redraw-only host path
  - Non-square GL/Skia resize and target recreation
affects: [01-03, 01-04, static-sxml-view]
actuals:
  tokens: 11594
  tasks: 2
  commits: 3
commits: 3
plan_head_before: 0fcad294694c97aae03b01f195ba6e5ea3419739
plan_head_after: 7c3a097f17e9f87417bce60f73d299c103460a87
tech-stack:
  added: []
  patterns: [resumed initialization, RedrawRequested rendering, retained root slot]
key-files:
  created: []
  modified: [src/abstraction.rs, src/application.rs, src/window.rs, src/renderers/skia/renderer.rs, examples/retained_counter.rs, src/main.rs]
key-decisions:
  - "Native surfaces are created from resumed and frames are produced only for RedrawRequested."
  - "One AppWindow owns one boxed root and lays it out only on mount or positive size change."
patterns-established:
  - "Surface operations remain behind RenderSurface so fake and Skia surfaces exercise the same host state transitions."
  - "Resize updates the backend target before component layout, then schedules rather than performs a frame."
requirements-completed: [WIN-01]
coverage:
  - id: D1
    description: "A mounted application root survives repeated redraws while idle performs no frame work."
    requirement: WIN-01
    verification:
      - kind: integration
        ref: "src/window.rs#retained_root_survives_redraw"
        status: pass
    human_judgment: false
  - id: D2
    description: "A 480×320 to 320×480 resize reuses the root and preserves width/height ordering."
    requirement: WIN-01
    verification:
      - kind: integration
        ref: "src/window.rs#non_square_resize_reuses_root"
        status: pass
      - kind: integration
        ref: "cargo check --locked --example retained_counter"
        status: pass
    human_judgment: false
duration: 4min
completed: 2026-12-01
status: complete
---

# Phase 1 Plan 2: Retained Native Host Summary

**A resumed-driven winit host retains one application root, redraws it only on demand, and rebuilds the Skia target correctly across non-square resize.**

## Performance

- **Duration:** 4 min
- **Started:** 2026-12-01T13:50:38Z
- **Completed:** 2026-12-01T13:54:28Z
- **Tasks:** 2
- **Files modified:** 6

## Accomplishments

- Replaced the per-frame hard-coded scrollbar reconstruction path with one retained boxed root.
- Added `AppBuilder::on_resumed`, opaque window handles, public mount, and redraw event routing.
- Added fallible surface resize/present seams and Skia target recreation after GL drawable resize.
- Compiled the native “Slate UI counter” example against the same sample root used by headless tests.

## Task Commits

1. **Task 1 RED: retained host tracer** - `63a7852` (test)
2. **Task 1 GREEN: resumed mount and redraw path** - `8e5fc29` (feat)
3. **Task 2: non-square resize regression** - `7c3a097` (test)

## TDD Evidence

- **RED:** `retained_root_survives_redraw` executed and failed on the planned redraw-request assertion (`0` actual, `1` expected).
- **GREEN:** Mount now lays out the retained root and schedules one redraw; repeated redraws borrow rather than replace it.
- **Expansion:** The production tracer included generalized resize behavior, so `non_square_resize_reuses_root` passed immediately when added.

## Files Created/Modified

- `src/application.rs` - Resumed callback, surface registry, mount API, and native event routing.
- `src/window.rs` - Retained root ownership, layout, redraw, and resize transitions with fake-surface tests.
- `src/renderers/skia/renderer.rs` - Drawable metadata, redraw requests, GL resize, target recreation, and fallible swap.
- `examples/retained_counter.rs` - Native entry point mounting the public sample root.
- `src/main.rs` - Existing binary updated to consume the library boundary.

## Decisions Made

- Kept redraw scheduling on the surface because the native window owns winit's `request_redraw` capability.
- Stored physical drawable dimensions and scale separately; components continue receiving logical units.

## Deviations from Plan

None - plan executed as specified. Task 2 was regression expansion over generalized tracer behavior.

## Known Stubs

None introduced by this plan.

## Issues Encountered

- Initial native check exceeded the first 30-second tool yield while Skia bindings rebuilt; the cached rerun completed successfully.

## User Setup Required

None.

## Next Phase Readiness

- Window handles and slots are ready for centralized generation validation and lifecycle isolation.
- The fake surface provides deterministic counters for later failure and suspension tests.

## Self-Check: PASSED

- Confirmed all native-host deliverables exist.
- Confirmed task commits `63a7852`, `8e5fc29`, and `7c3a097` are ancestors of HEAD.

---
*Phase: 01-retained-component-host*
*Completed: 2026-12-01*
