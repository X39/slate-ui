---
phase: 05-headless-ui-test-framework
plan: "01"
subsystem: testing
tags: [rust, headless-ui, retained-components, sxml, recording-renderer, cargo-features]

requires:
  - phase: 04-consumer-example-and-reliability
    provides: Retained SXML counter, public component traits, source-located binding errors, and native lifecycle regressions
provides:
  - Opt-in public HeadlessFixture and standalone RecordingRenderer with no graphics surface
  - Shared graphics-neutral ViewHost used by both AppWindow and headless tests
  - Named logical bounds, production pointer routing, explicit one-frame advancement, and replacement recovery
  - Graphics-disabled consumer acceptance test plus feature-on/off CI matrix
affects: [code-generation, sxml-styling, consumer-testing, retained-host]

actuals:
  tokens: 11551
  tasks: 3
  commits: 6
plan_head_before: 8f26d177dace8587bdd21a197dc327fa5e8813cb
plan_head_after: 2c9b0dfd7cafe6e1a3917bd53978093246aceb8c

tech-stack:
  added: []
  patterns:
    - Graphics-neutral retained host with adapter-owned scheduling and surfaces
    - Non-default Cargo feature for public consumer test support
    - Ordered logical recording with translation-aware named component bounds

key-files:
  created:
    - src/view_host.rs
    - tests/headless_counter.rs
  modified:
    - Cargo.toml
    - src/lib.rs
    - src/window.rs
    - src/abstraction.rs
    - src/components/button.rs
    - examples/retained_counter/bound_counter.sxml
    - ReadMe.md
    - .github/workflows/rust.yml

key-decisions:
  - "Keep one private ViewHost compiled for native and headless adapters; surface scheduling and failure policy remain in AppWindow."
  - "Consume Button.Name in every build but store and emit it only under headless-test, keeping normal release markup valid without runtime test metadata."
  - "Represent duplicate names as ambiguous entries in each completed frame and reject lookup/click instead of choosing a target."
  - "Clear the latest frame after successful replacement so input cannot use geometry from a prior mount; rejected candidates retain the old frame and mount."

patterns-established:
  - "Explicit advance: consume one pending-redraw bit, produce zero or one frame, and carry render-time invalidation to the next call."
  - "Named activation: validate translated logical bounds, choose an interior point, and route Move/PrimaryDown/PrimaryUp through Component::pointer."

requirements-completed: [TEST-01, TEST-02, TEST-03]

coverage:
  - id: D1
    description: Real retained counter SXML and CounterModel mount through a public graphics-disabled fixture without creating a native window or surface.
    requirement: TEST-01
    verification:
      - kind: integration
        ref: "tests/headless_counter.rs#headless_counter_mounts_advances_and_routes_logical_pointer_input"
        status: pass
      - kind: other
        ref: "cargo check --locked --release --no-default-features --lib --example retained_counter"
        status: pass
    human_judgment: false
  - id: D2
    description: Explicit logical input and named clicks share retained production behavior while each advance records at most one inspectable logical frame.
    requirement: TEST-02
    verification:
      - kind: integration
        ref: "cargo test --locked --no-default-features --features headless-test --test headless_counter"
        status: pass
      - kind: unit
        ref: "cargo test --locked --no-default-features --features headless-test --lib view_host::"
        status: pass
    human_judgment: false
  - id: D3
    description: Cancellation, external model writes, idle advancement, rejected replacement recovery, and stale-frame prevention are covered on the same fixture and model.
    requirement: TEST-03
    verification:
      - kind: integration
        ref: "tests/headless_counter.rs#headless_counter_mounts_advances_and_routes_logical_pointer_input"
        status: pass
      - kind: unit
        ref: "cargo test --locked --lib application:: && cargo test --locked --lib window::"
        status: pass
    human_judgment: false

duration: 23min
completed: 2026-12-02
status: complete
---

# Phase 5 Plan 1: Headless UI Test Framework Summary

**Public opt-in retained UI fixture with production pointer routing, logical frame recording, replacement recovery, and graphics-disabled Cargo boundaries**

## Performance

- **Duration:** 23 min
- **Started:** 2026-12-02T15:10:33Z
- **Completed:** 2026-12-02T15:33:28Z
- **Tasks:** 3
- **Files modified:** 10

## Accomplishments

- Extracted retained mount ownership, subscriptions, identity checks, layout, rendering, and pointer cancellation into one graphics-neutral `ViewHost` shared by `AppWindow` and `HeadlessFixture`.
- Added public, feature-gated frame/recorder APIs with ordered logical draw records, translated named bounds, compact assertions, duplicate diagnostics, and one-frame explicit advancement.
- Proved the real retained counter through raw and named input, cancellation, external writes, idle work, located rejected replacement recovery, and successful replacement identity changes without opening a native window.
- Documented dev-dependency isolation and added separate graphics-disabled fixture, feature-off release, and default all-target CI gates.

## Task Commits

TDD tasks use separate RED and GREEN commits; the orchestrator committed each verified boundary on the existing protected branch.

1. **Task 1 RED: public headless counter contract** - `939ebc3` (test)
2. **Task 1 GREEN: shared retained headless host** - `3ed5250` (feat)
3. **Task 1 review fix: empty-host lifecycle and viewport ceiling** - `954d2e2` (fix)
4. **Task 2 RED: named interaction and replacement acceptance** - `f701091` (test)
5. **Task 2 GREEN: named recording, click routing, and recovery** - `c366b34` (feat)
6. **Task 3: adoption guide and CI feature matrix** - `2c9b0df` (docs)

## Files Created/Modified

- `src/view_host.rs` - Shared retained core plus feature-gated fixture, recorder, frames, names, errors, and focused unit tests.
- `tests/headless_counter.rs` - Consumer-boundary acceptance using the checked-in counter model, registry, and SXML.
- `src/window.rs` - Native adapter delegates retained behavior while preserving surface, suspension, failure, close, and cursor policy.
- `src/abstraction.rs` - Defaulted feature-gated renderer hook for named logical bounds.
- `src/components/button.rs` - Consumes stable `Name` in all builds and emits arranged bounds only for headless recording.
- `Cargo.toml` / `src/lib.rs` - Non-default feature, required-feature test target, and conditional public exports.
- `examples/retained_counter/bound_counter.sxml` - Stable `Name="increment"` control identity.
- `ReadMe.md` / `.github/workflows/rust.yml` - Consumer adoption and separate feature-on/off verification paths.

## Decisions Made

- Native surface/window lifecycle stays in `AppWindow`; only graphics-neutral retained behavior moved into `ViewHost`.
- The headless constructor accepts logical or pixel viewport dimensions plus a finite positive scale and rejects percentage, non-finite, nonpositive, or unrepresentable sizes before mounting.
- Button names are validated and consumed in every build, while the stored string and renderer marker exist only with `headless-test`.
- A successful replacement clears recorded geometry until the next explicit advance; a rejected replacement cancels the gesture and preserves the old frame/tree.

## TDD Gate Compliance

- **Task 1 RED:** `headless_counter_mounts_advances_and_routes_logical_pointer_input` executed and failed on initial `advance()` returning `0` instead of `1`. Installed `cargo-nextest` produced fresh JUnit evidence; `gsd_run check tdd-red-evidence` returned `RED_EVIDENCE_OK`. Semantic assessment confirmed fixture construction succeeded and the planned frame-count assertion was the only failure.
- **Task 1 GREEN:** The graphics-disabled consumer, `application::`, and `window::` suites passed before expansion. The tracer gate was rerun after commit and passed.
- **Task 2 RED:** The committed tracer assertions passed first, then the same test failed specifically because `increment` was absent from available named controls. Fresh JUnit evidence returned `RED_EVIDENCE_OK`; semantic inspection found no compile, setup, or parse failure.
- **Task 2 GREEN:** The consumer test and six focused `view_host::` tests passed, including translation/order, duplicate and missing names, invalid geometry, viewport validation, and render-time deferred dirtiness.

## Verification

All final unattended checks passed on Windows; the foreground native suite was not run.

| Check | Result |
| --- | --- |
| `cargo test --locked --no-default-features --features headless-test --test headless_counter` | 3 passed |
| `cargo test --locked --no-default-features --lib --example retained_counter` | 23 library + 13 example passed |
| `cargo test --locked --lib application::` | 18 passed |
| `cargo test --locked --lib window::` | 7 passed |
| `cargo check --locked --release --no-default-features --lib --example retained_counter` | passed |
| `cargo check --locked --release --lib` | passed |
| `cargo test --locked --all-targets` | 52 library + 3 counter + 13 retained counter passed |
| `cargo test --locked --all-features --all-targets` | 77 passed (independent orchestrator check) |
| Default release artifact feature inspection | `headless-test` absent (independent orchestrator check) |

## Deviations from Plan

### Auto-fixed Issues

**1. [Rule 1 - Bug] Preserved empty-host native frame behavior after extraction**
- **Found during:** Task 1 tracer review
- **Issue:** The first extracted adapter could call `start_rendering` and `finish_rendering` when no retained root was mounted, unlike the prior early return.
- **Fix:** Added `ViewHost::has_root`, restored the pre-surface return, and added a fake-surface regression asserting zero presents.
- **Files modified:** `src/view_host.rs`, `src/window.rs`
- **Verification:** `cargo test --locked --lib window::`
- **Committed in:** `954d2e2`

**2. [Rule 2 - Missing Critical] Prevented stale named geometry after successful replacement**
- **Found during:** Task 2 implementation review
- **Issue:** A newly mounted tree could otherwise receive a click derived from the prior frame before its first advance.
- **Fix:** Clear `latest_frame` on successful publication, require a new advance before named input, and retain the prior frame only when candidate validation fails.
- **Files modified:** `src/view_host.rs`, `tests/headless_counter.rs`
- **Verification:** Consumer test covers both successful stale-frame rejection and rejected-candidate old-frame recovery.
- **Committed in:** `c366b34`

---

**Total deviations:** 2 auto-fixed (1 bug, 1 missing critical correctness guard)
**Impact on plan:** Both fixes preserve lifecycle and target-integrity requirements; no feature scope was added.

## Issues Encountered

- Native Rust `libtest` output is not a supported GSD RED-evidence format. The already-installed `cargo-nextest` runner emitted fresh JUnit reports for both intended assertion failures; no package was installed and the machine plus semantic RED gates passed.
- Repository-wide rustfmt initially touched unrelated modules. Those formatting-only edits were selectively restored and subsequent formatting used `skip_children=true`; final commits contain only plan files.
- Existing compiler warnings in legacy modules remain unchanged and outside this plan's scope.

## Known Stubs

None. The stub scan found only the intentionally empty Cargo feature dependency list and a diagnostic string rendering `names=[]`; neither is runtime placeholder data.

## Threat Review

No unplanned threat surface was introduced. Named target spoofing/ambiguity, invalid geometry, stale observation identity, bounded advancement, source-located candidate rejection, and release feature leakage are covered by the plan's threat register and passing tests. No network endpoint, authentication path, file-access boundary, schema, package, or lockfile change was added.

## User Setup Required

None - no external service configuration required.

## Next Phase Readiness

- Later code-generation and SXML styling phases can reuse `HeadlessFixture`, stable names, ordered records, and explicit advancement as their consumer acceptance baseline.
- No blockers. Cargo.lock is unchanged, normal release builds omit `headless-test`, and all automated feature combinations checked here are green.

## Self-Check: PASSED

- All key created and modified files exist.
- All six plan commits are ancestors of `2c9b0dfd7cafe6e1a3917bd53978093246aceb8c`.
- Measured commit count is 6 from `8f26d177dace8587bdd21a197dc327fa5e8813cb` through plan HEAD.
- Final verification matrix passed and no required command was skipped.

---
*Phase: 05-headless-ui-test-framework*
*Completed: 2026-12-02*
