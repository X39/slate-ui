---
gsd_state_version: "1.0"
milestone: v0.1
milestone_name: Working SXML example
current_phase: 01
current_phase_name: Retained Component Host
status: verifying
stopped_at: Awaiting native Phase 1 visual verification
last_updated: "2026-12-01T14:33:47.564124+00:00"
last_activity: 2026-12-01
last_activity_desc: Phase 1 implemented and reviewed. Native portrait, exposure and restore checks remain.
state_head: 989f66b1d8970a2565b6e6477e0d7675ae5ed402
progress:
  total_phases: 4
  completed_phases: 0
  total_plans: 4
  completed_plans: 4
  percent: 0
---

# Project State

## Project Reference

See: .planning/PROJECT.md (updated 2026-12-01)

**Core value:** A Rust developer can describe a view in SXML, bind it to testable Rust state, and understand what went wrong when the view cannot be built or updated.
**Current focus:** Phase 1 — Retained Component Host

## Current Position

Phase: 01 (Retained Component Host) — AWAITING VISUAL VERIFICATION
Plan: 4 of 4 in current phase
Status: 4/4 plans executed. 12/14 verification criteria passed.
Last activity: 2026-12-01 — Phase 1 fixes verified with 26 library and 4 example tests

Progress: [░░░░░░░░░░] 0%

## Performance Metrics

**Per-Plan Metrics:**

| Plan | Duration | Tasks | Files |
|------|----------|-------|-------|
| Phase 01 P01 | 8min | 2 tasks | 12 files |
| Phase 01 P02 | 4min | 2 tasks | 6 files |
| Phase 01 P03 | 3min | 2 tasks | 2 files |
| Phase 01-retained-component-host P04 | 10min | 2 tasks | 7 files |

## Accumulated Context

### Decisions

Decisions are logged in PROJECT.md Key Decisions table. Current roadmap implications:

- The first milestone proves SXML and public Rust traits together through one progressively enhanced counter sample.
- Work proceeds from a retained programmatic component to static SXML, then MVVM binding and command behavior, then external-consumer verification.
- Phase 1 introduces small public capability traits and exercises them from an external example target. View-model code can run independently of Skia, OS handles, and renderer lifetimes.
- The first visible counter uses one window. Focused tests cover lifecycle isolation, stale handles and late events.
- The mounted view is retained across updates, and recording-renderer counts provide evidence before performance optimizations are introduced.
- [Phase 01]: Retained Component contains only measure, arrange, and render; declarative construction is a separate capability.
- [Phase 01]: Application containers own child traversal and use balanced renderer translations for nested arranged geometry.
- [Phase 01]: Native surfaces are created from resumed and frames are produced only for RedrawRequested.
- [Phase 01]: One AppWindow owns one boxed root and lays it out only on mount or positive size change.
- [Phase 01]: Public handle operations require an in-bounds live slot with an exact generation match.
- [Phase 01]: Unknown and closing-window native events are ignored except Destroyed, which vacates the matching slot.
- [Phase 01-retained-component-host]: Surface failures retain a stable operation label and the original backend error through Error::source.
- [Phase 01-retained-component-host]: Zero drawable size is a reversible suspended state; positive restore reuses the same surface and component root.
- [Phase 01-retained-component-host]: Resize or present failure is terminal for that surface and later native work becomes a no-op.

### Pending Todos

None yet.

### Blockers/Concerns

- Exact binding syntax, child storage, and notification mechanics remain open decisions to settle against the sample in Phases 2 and 3.
- Native verification needs the final portrait, exposure and restore observations in 01-VERIFICATION.md.

## Deferred Items

| Category | Item | Status | Deferred At | Milestone |
|----------|------|--------|-------------|-----------|
| Scope | Two-way editing, broader controls, derive macros, backend comparison, and a two-window showcase | Later milestone | Initialization | Working SXML example |

## Session Continuity

Last session: 2026-12-01T14:13:21.330Z
Stopped at: Awaiting native Phase 1 visual verification
Resume file: .planning/phases/01-retained-component-host/01-VERIFICATION.md
