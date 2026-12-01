---
phase: 01-retained-component-host
plan: 01
subsystem: ui
tags: [rust, public-api, retained-components, recording-renderer]
requires: []
provides:
  - Public retained Component and Renderer contracts
  - Separate declarative construction capability
  - Application-owned Root, Panel, and Zero with deterministic recording tests
affects: [01-02, static-sxml-view, bound-counter-interaction]
actuals:
  tokens: 10461
  tasks: 2
  commits: 3
commits: 3
plan_head_before: 25679a840d9f7c02cb76b3018e6d655784c56ff3
plan_head_after: 6a61d20d7b1d6418343ea802921f01bf8ab6525f
tech-stack:
  added: []
  patterns: [consumer-owned traversal, logical geometry at component boundary, recording renderer]
key-files:
  created: [src/lib.rs, examples/retained_counter.rs]
  modified: [src/abstraction.rs, src/components/scrollbar.rs, src/sxml/parser.rs, Cargo.toml, .github/workflows/rust.yml]
key-decisions:
  - "Retained Component contains only measure, arrange, and render; declarative construction is a separate capability."
  - "Application containers own child traversal and use balanced renderer translations for nested arranged geometry."
patterns-established:
  - "Consumer-owned traversal: the host calls only the root and each container measures, arranges, and draws its child."
  - "Logical-to-drawable conversion happens at Renderer implementations, keeping component geometry backend-independent."
requirements-completed: [API-01, API-02]
coverage:
  - id: D1
    description: "External example implements an application-owned component tree through public traits only."
    requirement: API-01
    verification:
      - kind: integration
        ref: "cargo check --locked --no-default-features --lib --example retained_counter"
        status: pass
    human_judgment: false
  - id: D2
    description: "Recording renderer verifies nested layout, exact paint order, constrained geometry, and repeat drawing."
    requirement: API-02
    verification:
      - kind: integration
        ref: "examples/retained_counter.rs#recording_renderer_landscape_path and recording_renderer_contract_matrix"
        status: pass
    human_judgment: false
duration: 8min
completed: 2026-12-01
status: complete
---

# Phase 1 Plan 1: Public Retained Component Contract Summary

**Public Root→Panel→Zero components render exact landscape, portrait, and constrained rectangle streams through a feature-free recording renderer.**

## Performance

- **Duration:** 8 min
- **Started:** 2026-12-01T13:39:36Z
- **Completed:** 2026-12-01T13:47:26Z
- **Tasks:** 2
- **Files modified:** 12

## Accomplishments

- Added a public library boundary and small retained component/renderer capability traits.
- Separated future SXML construction and mutation hooks from ordinary retained component authorship.
- Implemented the UI-spec sample tree with exact nested paint ordering and no zero-area primitives.
- Added headless landscape, portrait, narrow-positive, and repeat-draw verification plus CI coverage.

## Task Commits

1. **Task 1 RED: public tracer contract** - `9001bd3` (test)
2. **Task 1 GREEN: retained component tracer** - `8af47c5` (feat)
3. **Task 2: recording contract matrix and CI** - `6a61d20` (test)

## TDD Evidence

- **RED:** `recording_renderer_landscape_path` executed and failed on its planned assertion because the recorded operation list was empty while ten ordered rectangles were expected.
- **GREEN:** Root, Panel, and Zero gained production traversal, arrangement, and drawing behavior; the named landscape regression passed.
- **Expansion:** The generalized tracer already satisfied portrait and constrained behavior, so the matrix was added as passing regression coverage rather than manufacturing a second failure.

## Files Created/Modified

- `src/lib.rs` - Public package boundary and capability re-exports.
- `src/abstraction.rs` - Retained and declarative traits separated.
- `examples/retained_counter.rs` - Consumer-owned tree and recording renderer tests.
- `src/components/scrollbar.rs` - Existing component adapted to the capability split.
- `src/sxml/parser.rs` - Existing experimental parser moved to declarative components.
- `.github/workflows/rust.yml` - Locked all-target and feature-free checks.

## Decisions Made

- Kept existing `Size`, `Length`, `ScaleScope`, and rectangle rendering contracts to avoid introducing parallel geometry APIs.
- Used balanced translation calls for nested component origins so both recording and Skia renderers consume the same arranged logical geometry.

## Deviations from Plan

None - plan executed as specified. The Task 2 assertions passed immediately because the production-quality tracer generalized its layout behavior from the outset.

## Known Stubs

| File | Line | Reason |
|------|------|--------|
| `src/components/scrollbar.rs` | 98 | Pre-existing declarative construction/text/child hooks remain intentionally deferred to Phase 2. |
| `src/sxml/parser.rs` | 40 | Pre-existing component lookup remains intentionally deferred to Phase 2. |

These stubs are outside the retained component path and do not prevent API-01 or API-02.

## Issues Encountered

- Rust's test harness requires substring filtering rather than `--exact` for the module-qualified example test name; the plan's documented command ran the target successfully.

## User Setup Required

None.

## Next Phase Readiness

- The public sample root and logical renderer contract are ready to be retained by the native host.
- The feature-free example path is verified independently of Skia and window creation.

## Self-Check: PASSED

- Confirmed all created deliverables exist.
- Confirmed task commits `9001bd3`, `8af47c5`, and `6a61d20` are ancestors of HEAD.

---
*Phase: 01-retained-component-host*
*Completed: 2026-12-01*
