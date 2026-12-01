---
phase: 01-retained-component-host
plan: 03
subsystem: ui
tags: [rust, winit, generational-handles, lifecycle]
requires:
  - phase: 01-retained-component-host
    provides: Retained window slots and opaque handles from Plan 02
provides:
  - Central generation-aware public handle resolution
  - Explicit live, closing, and vacant slot lifecycle
  - Non-fatal native late-event routing and final-window exit semantics
affects: [01-04, static-sxml-view]
actuals:
  tokens: 5855
  tasks: 2
  commits: 3
commits: 3
plan_head_before: 6e19784f397544326d547e3c23c02879f9a0157c
plan_head_after: 8036ec7dff88395b856a82c42a7c25eeb7b89918
tech-stack:
  added: []
  patterns: [generational handle, explicit slot state machine, tolerant native routing]
key-files:
  created: []
  modified: [src/application.rs, src/window.rs]
key-decisions:
  - "Public handle operations require an in-bounds live slot with an exact generation match."
  - "Unknown and closing-window native events are ignored except Destroyed, which vacates the matching slot."
patterns-established:
  - "Public identity errors are typed and strict; asynchronous native lifecycle noise is harmless and local."
requirements-completed: [WIN-02]
coverage:
  - id: D1
    description: "A stale handle cannot mutate a replacement that reused its slot."
    requirement: WIN-02
    verification:
      - kind: integration
        ref: "src/application.rs#stale_handle_cannot_reach_reused_slot"
        status: pass
    human_judgment: false
  - id: D2
    description: "Late and unknown native events do not corrupt another live root or terminate early."
    requirement: WIN-02
    verification:
      - kind: integration
        ref: "src/application.rs#late_window_events_are_harmless"
        status: pass
    human_judgment: false
duration: 3min
completed: 2026-12-01
status: complete
---

# Phase 1 Plan 3: Generation-Safe Window Lifecycle Summary

**Opaque generation handles and an explicit live→closing→vacant state machine isolate stale callers and asynchronous native teardown events.**

## Performance

- **Duration:** 3 min
- **Started:** 2026-12-01T13:56:46Z
- **Completed:** 2026-12-01T13:59:34Z
- **Tasks:** 2
- **Files modified:** 2

## Accomplishments

- Centralized bounds, live-state, and generation checks before all public window mutation.
- Advanced generations exactly when vacant slots are reused, making old handles permanently stale.
- Isolated close and destroy transitions so late resize/redraw events cannot affect replacement or unrelated slots.
- Made event-loop exit conditional on the destruction of the final live or closing window.

## Task Commits

1. **Task 1 RED: stale handle slot reuse** - `fa59c77` (test)
2. **Task 1 GREEN: generation-safe lifecycle** - `9070119` (feat)
3. **Task 2: late-event isolation** - `8036ec7` (test)

## TDD Evidence

- **RED:** `stale_handle_cannot_reach_reused_slot` executed and failed because the replacement used index 1 instead of reclaiming vacant index 0 with a new generation.
- **GREEN:** Close/destroy now moves the original slot to vacant, reuse advances its generation, and central resolvers reject the old handle.
- **Expansion:** Late-event routing tests passed over the completed state machine.

## Files Created/Modified

- `src/application.rs` - Central resolvers, public handle operations, event routing, and lifecycle regressions.
- `src/window.rs` - Live, closing, and vacant state transitions.

## Decisions Made

- Retained the native window ID only for event routing; it is not exposed as public application identity.
- Kept closing slots active for exit accounting until their matching Destroyed event arrives.

## Deviations from Plan

None - plan executed as specified.

## Known Stubs

None introduced by this plan.

## Issues Encountered

None.

## User Setup Required

None.

## Next Phase Readiness

- Surface failure and zero-size states can extend the same slot state machine without a second registry.

## Self-Check: PASSED

- Confirmed `src/application.rs` and `src/window.rs` exist.
- Confirmed task commits `fa59c77`, `9070119`, and `8036ec7` are ancestors of HEAD.

---
*Phase: 01-retained-component-host*
*Completed: 2026-12-01*
