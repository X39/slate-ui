---
gsd_state_version: "1.0"
milestone: v0.2
milestone_name: Headless testing, code generation, and SXML styling
current_phase: 08
current_phase_name: SXML Control Templates
status: completed
stopped_at: Phase 08 complete — all phases complete
last_updated: "2026-12-03T00:23:49.714Z"
last_activity: 2026-12-03
last_activity_desc: Phase 08 complete
state_head: 9715d4af415044dbf6e717c1cce28a226c8f8295
progress:
  total_phases: 4
  completed_phases: 4
  total_plans: 6
  completed_plans: 6
  percent: 100
---

# Project State

## Project Reference

See: .planning/PROJECT.md (updated 2026-12-03)

**Core value:** A Rust developer can describe a view in SXML, bind it to testable Rust state, and understand what went wrong when the view cannot be built or updated.
**Current focus:** v0.2 milestone review

## Current Position

Phase: 08 — SXML Control Templates
Plan: 1 of 1 complete
Status: All phases complete
Last activity: 2026-12-03 — Phase 08 complete


## Performance Metrics

**Per-Plan Metrics:**

| Plan | Duration | Tasks | Files |
|------|----------|-------|-------|
| Phase 01 P01 | 8min | 2 tasks | 12 files |
| Phase 01 P02 | 4min | 2 tasks | 6 files |
| Phase 01 P03 | 3min | 2 tasks | 2 files |
| Phase 01-retained-component-host P04 | 10min | 2 tasks | 7 files |
| Phase 04-consumer-example-and-reliability P01 | 6min | 2 tasks | 1 files |
| Phase 05-headless-ui-test-framework P01 | 23min | 3 tasks | 10 files |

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
- [Phase 04-consumer-example-and-reliability]: Use existing direct Rust regressions as no-unwind evidence; do not duplicate them behind catch_unwind wrappers.
- [Phase 04-consumer-example-and-reliability]: Record the observed Windows/MSVC nightly toolchain only as an environment example, not an MSRV or cross-platform support promise.
- [Phase 05] The native window and opt-in headless fixture share retained mount, layout, rendering, and pointer dispatch.
- [Phase 05] Headless tests advance up to one pending frame at a time and use recorded logical bounds for named pointer input.
- [Phase 06] The optional derive exposes only marked fields and preserves exact SXML names in one property and command namespace.
- [Phase 06] Owned command and property handles let both handwritten and derived models use the same retained SXML binding path.
- [Phase 07] Cargo emits located Rust instructions from the counter's SXML. Compiled and runtime documents share registered factories and binding construction.
- [Phase 07] The retained counter uses generated Rust by default and loads runtime files through its explicit initial and replacement arguments.
- [Phase 08] Document-local templates build a different visual tree for each button. The button owns press state and commands, and both SXML modes use the same factories.

### Pending Todos

None yet.

### Blockers/Concerns

No current blockers. Advisory debt from v0.1 is recorded in the [archived audit](milestones/v0.1-MILESTONE-AUDIT.md).

## Deferred Items

| Category | Item | Status | Deferred At | Milestone |
|----------|------|--------|-------------|-----------|
| Scope | Two-way editing, broader controls, backend comparison, and a two-window showcase | Later milestone | Initialization | Working SXML example |

## Session Continuity

Last session: 2026-12-03
Stopped at: Phase 08 complete — all phases complete
Resume file: None

## Operator Next Steps

- Review v0.2 with `$gsd-audit-milestone`.
