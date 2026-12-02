---
phase: 04-consumer-example-and-reliability
verified: 2026-12-02T12:12:36Z
status: human_needed
score: 4/4 must-haves verified
covered_files:
  - .planning/phases/04-consumer-example-and-reliability/04-01-PLAN.md
  - .planning/phases/04-consumer-example-and-reliability/04-01-SUMMARY.md
  - ReadMe.md
  - tests/e2e/retained_counter_windows.py
covered_digest: "v4:sha256:81d076b8129454c28a64c0ca6a0642e434b04720b3f34a672585d4f4a5fec60d"
behavior_unverified: 0
overrides_applied: 0
re_verification:
  previous_status: gaps_found
  previous_score: 2/4
  gaps_closed:
    - "Regression checks cover the visible supported example path reliably."
  gaps_remaining: []
  regressions: []
advisory:
  - finding: "The root cause of the pre-fix intermittent native bound-click failure is not conclusively known."
    category: other
    reason: "e471d96 centers the entire test window inside the primary work area and uses the actual window DPI without relaxing any glyph threshold."
    evidence_status: "25 focused passes + full 11/11 native suite + 75 further focused passes reported by executor; 5 fresh verifier focused passes"
human_verification:
  - test: "Follow the ReadMe quickstart and source trace from the existing checkout."
    expected: "The command, SXML, public Component, CounterModel command/value, and retained update are understandable in the documented order."
    why_human: "Documentation clarity and developer comprehension cannot be established by static checks."
  - test: "When the desktop is available, run the documented temporary typo/repair exercise and the explicit interactive native suite."
    expected: "The typo emits the documented located diagnostic; repair opens the working counter; canonical examples/counter.sxml remains unchanged."
    why_human: "The workflow spans shell instructions, a native desktop, and reader-visible output; the suite deliberately requires explicit desktop consent."
---

# Phase 4: Consumer Example and Reliability Verification Report

**Phase Goal:** As a Rust developer, I want to run the counter from outside the library and trace its public API calls, so that I can build on the example and diagnose recoverable failures.
**Verified:** 2026-12-02T12:12:36Z
**Status:** human_needed
**Re-verification:** Yes — native-test gap closure

## User Flow Coverage

| Step | Expected | Evidence | Status |
| --- | --- | --- | --- |
| Run | `cargo run --locked --example retained_counter` starts the external consumer counter | `ReadMe.md:7-23`; exact target builds with exit 0 | ✓ VERIFIED |
| See initial value | Same window shows `0` | Post-fix: executor recorded 25 + 75 focused passes and full suite 11/11; verifier ran 5 fresh passes | ✓ VERIFIED |
| Activate | One primary activation changes `0` to `1` | Same native test exercises the click; `bound_tests::pointer_bound_view` passed | ✓ VERIFIED |
| Trace | SXML → public Component → model command/value → retained update | `ReadMe.md:25-42` links checked-in source; all guide links verify | ✓ VERIFIED |
| Outcome | Developer can build on the example and diagnose recoverable failures | Failure table and boundary inventory exist; final comprehension/desktop walkthrough needs UAT | ⚠️ HUMAN VERIFICATION |

## Goal Achievement

### Observable Truths

| # | Truth | Status | Evidence |
| --- | --- | --- | --- |
| 1 | The finished counter runs from the documented example command using the same public component API exercised in Phase 1. | ✓ VERIFIED | Locked target builds; entry point imports public `slate_ui::{Component, ...}`; fresh native tests pass. |
| 2 | A developer can follow repository instructions and trace SXML, public trait, command, and changing Rust value. | ✓ VERIFIED | Ordered guide trace targets the real SXML, view, model, and entry point; all declared links are wired. Human UAT remains for clarity. |
| 3 | Regression checks cover invalid documents, binding failures, unavailable surfaces, and stale window state, with recoverable cases returning documented outcomes without unwinding. | ✓ VERIFIED | 36 feature-free tests, targeted diagnostic/replacement/stale-handle tests, and stabilized native evidence cover the required families. |
| 4 | Remaining reachable panic assumptions on the supported path are recorded with their boundary and reason. | ✓ VERIFIED | `ReadMe.md:106-125` records cursor, parser, declaration iterator, consumer-callback, and native/FFI boundaries; production panic-site scan matches them. |

**Score:** 4/4 truths verified (0 present, behavior-unverified).

### Required Artifacts

| Artifact | Expected | Status | Details |
| --- | --- | --- | --- |
| `ReadMe.md` | Quickstart, trace, typo/repair, failure contract, boundaries, and commands | ✓ VERIFIED | 267 substantive lines; no TODO/FIXME/XXX/placeholder marker; all five guide links verified. |
| `examples/retained_counter.rs` | Public-consumer executable and failure behavior | ✓ VERIFIED | 649 substantive lines; parses `--initial`, calls `App::load_and_mount_bound`, and returns a failing exit code for an error. |
| `tests/e2e/retained_counter_windows.py` | Native regression evidence | ✓ VERIFIED | e471d96 centers the full window within the work area and uses actual DPI. 768f743 requires explicit `--interactive-desktop` consent, without changing glyph assertions. |

### Key Link Verification

`verify.key-links` passed all five declared guide links: consumer entry point,
SXML, model, view, and native test. `counter.sxml` provides `{Binding value}`
and `{Callback increment}`; `CounterModel::resolve` maps them to
`Observable<i32>` and `Command`; the example consumes them in
`load_and_mount_bound`. No static fallback or hollow prop was found.

### Behavioral Spot-Checks

| Behavior | Command | Result | Status |
| --- | --- | --- | --- |
| Locked public example builds | `cargo build --locked --example retained_counter` | Exit 0 | ✓ PASS |
| Headless consumer/parser/binding path | `cargo test --locked --no-default-features --lib --example retained_counter` | 23 library + 13 example tests passed | ✓ PASS |
| Bound activation changes model and rendering | `cargo test --locked --no-default-features --example retained_counter bound_tests::pointer_bound_view -- --exact` | 1 passed | ✓ PASS |
| Binding diagnostic | `cargo test --locked --no-default-features --lib sxml::parser::tests::binding_diagnostic -- --exact` | 1 passed | ✓ PASS |
| Stale handle isolation | `cargo test --locked --lib application::tests::stale_handle_cannot_reach_reused_slot -- --exact` | 1 passed | ✓ PASS |
| Rejected replacement retains prior view | `cargo test --locked --lib application::tests::replacement_tests::replacement_is_atomic_across_error_redraw_resize_and_retry -- --exact` | 1 passed | ✓ PASS |
| Native launch, initial 0, click to 1, close | `python tests/e2e/retained_counter_windows.py --interactive-desktop -v RetainedCounterTest.test_bound_click` | 5 fresh verifier passes after e471d96; executor additionally recorded 25 + 75 focused passes and full suite 11/11 | ✓ PASS |
| Native suite requires consent | `python tests/e2e/retained_counter_windows.py -v` | Parent verified immediate refusal; no GUI test launched by this re-verification after the consent change | ✓ PASS |

### Probe Execution

SKIPPED — no phase probe is declared and no `scripts/**/tests/probe-*.sh` path exists.

### Requirements Coverage

| Requirement | Source Plan | Description | Status | Evidence |
| --- | --- | --- | --- | --- |
| USE-01 | `04-01-PLAN.md` | Developer can run counter and trace SXML, public trait, and changing Rust value | ✓ SATISFIED | Quickstart, source trace, build, and native counter evidence. |
| REL-01 | `04-01-PLAN.md` | Regression coverage and documented recoverable/panic boundaries | ✓ SATISFIED | Direct regression evidence, result/postcondition table, boundary inventory, and stabilized native path. |

No orphaned Phase 4 requirements were found.

### Decision Coverage

Warning only: `check.decision-coverage-verify` could not parse unbolded
`D-01`/`D-02`/`D-03` entries in `04-CONTEXT.md`; this does not affect the verdict.

### Test Quality Audit

| Test File | Linked Req | Active | Skipped | Circular | Assertion Level | Verdict |
| --- | --- | --- | --- | --- | --- | --- |
| `examples/retained_counter.rs` | USE-01, REL-01 | 13 feature-free tests | 0 | No | Behavioral/value | PASS |
| `src/sxml/parser/tests.rs` | REL-01 | 23 feature-free tests, including binding diagnostic | 0 | No | Value/diagnostic | PASS |
| `src/application.rs`, `replacement_tests.rs` | REL-01 | Focused state-transition tests | 0 | No | Behavioral | PASS |
| `tests/e2e/retained_counter_windows.py` | USE-01, REL-01 | Native scenarios, explicitly opt-in | Intentional consent guard, not a silently disabled test | No expected-value fixture generation; `write_text` creates temporary SXML inputs | Behavioral | PASS |

### Reliability Note

The original intermittent native failure was not conclusively root-caused.
Commit `e471d96` makes the screenshot target more deterministic by centering
the entire client in the primary work area and reading its actual DPI; no glyph
threshold was weakened. The post-fix evidence is 25 focused passes, the full
11/11 native suite, and 75 further focused passes reported by the executor,
plus five fresh verifier passes. Commit `768f743` subsequently makes desktop
control explicit and updates both documented commands. This is advisory, not
an open gap: the failure no longer reproduces and the strengthened setup has
extensive passing evidence.

### Anti-Patterns Found

No phase-modified-file debt markers, placeholders, empty implementations, or
hollow data flows were found. Existing Rust unused-import/variable warnings
are pre-existing and outside this phase.

### Human Verification Required

### 1. Follow the first-use guide

**Test:** From the existing checkout, read the opening guide in order, run the
documented command, then trace the SXML, Component, model command/value, and
retained update links.

**Expected:** A Rust developer can explain the 0-to-1 path and find the
documented failure contract without editing the canonical SXML.

**Why human:** Documentation order and clarity are comprehension outcomes, not
properties static checks can establish.

### 2. Run the temporary typo/repair walkthrough

**Test:** When the desktop is available, follow the ReadMe’s temporary
typo/repair commands and explicitly opt in to the native suite.

**Expected:** The typo emits the described located diagnostic; repair opens the
working counter; canonical `examples/counter.sxml` remains unchanged.

**Why human:** This combines shell instructions, native rendering, and reader-visible output.

### Gaps Summary

No automated implementation gaps remain. The prior native-test gap is closed;
its residual uncertainty is recorded above as advisory evidence. The phase is
`human_needed` only because the user-facing quickstart and typo/repair flow
need final UAT for clarity and real desktop experience.

---

_Verified: 2026-12-02T12:12:36Z_  
_Verifier: the agent (gsd-verifier)_
