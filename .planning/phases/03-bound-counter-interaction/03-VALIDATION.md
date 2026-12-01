---
phase: "03"
slug: bound-counter-interaction
status: validated
nyquist_compliant: true
wave_0_complete: true
created: "2026-12-01"
---

# Phase 3 validation strategy

## Test infrastructure and sampling

Run commands from the existing repository root in PowerShell. Cargo's built-in runner covers both the feature-free public example and the native host with a fake surface. Python unittest drives the compiled sample on the existing unlocked Windows desktop. Run desktop suites serially. The baseline recorded in 03-RESEARCH.md is 39 library and eight example tests with default features, and 19 library and eight example tests without them. The preceding desktop suite had five cases.

At planning time, locked offline Cargo metadata confirmed the library and retained_counter example targets. Python successfully parsed the existing harness. The following cases and counts are execution deliverables. Write the named regression first in each owning task, capture its relevant failing assertion, implement the behavior, then run its gate. Reject a filtered run that executes zero matching cases. A skipped desktop case leaves native verification open. Record red and green results in the corresponding SUMMARY.

| Gate | Command |
|---|---|
| Full native Rust configuration at each wave boundary | `cargo test --locked --all-targets` |
| Feature-free consumer at each wave boundary | `cargo test --locked --no-default-features --lib --example retained_counter` |
| Work measurement with rows printed | `cargo test --locked --lib work_counts -- --nocapture` |
| Actual desktop after UI changes and at phase end | `python tests/e2e/retained_counter_windows.py -v` |

## Per-task verification map

| Task | Wave | Requirements | Threat refs | Command | Evidence to record | Status |
|---|---|---|---|---|---|---|
| 03-01-01 | 1 | MVVM-01/02, PERF-01 | T-03-01/02 | `cargo test --locked --lib bound_value_tracer` | Actual TextBlock 0 to 42 after one lookup, model-driven wake and subsequent frame | Passed |
| 03-01-02 | 1 | MVVM-01 | T-03-01 | `cargo test --locked --no-default-features --lib --example retained_counter observable` | Both targets run, changed/equal notifications, reentrant read, unsubscribe during dispatch, public-model command | Passed |
| 03-02-01 | 2 | MVVM-02/04 | T-03-03/04 | `cargo test --locked --lib binding_replacement` | Partial candidate, old/new guard counts, direct/static/bound replacement and queued stale event | Passed |
| 03-02-02 | 2 | MVVM-02, PERF-01 | T-03-04 | `cargo test --locked --lib binding_lifecycle` | Two-window isolation, no terminal callback, retained latest value after restore | Passed |
| 03-03-01 | 2 | MVVM-01/02/03 | T-03-05/06 | `cargo test --locked --no-default-features --example retained_counter pointer_bound_view` | Exactly one command on completed press/release, updated bound text and no command on mount | Passed |
| 03-03-02 | 2 | MVVM-02/03 | T-03-06 | `cargo test --locked --no-default-features --example retained_counter` and desktop gate | Both reference geometries and scale, size priorities, hidden inputs, unchanged static oracle | Passed |
| 03-03-03 | 2 | MVVM-02/04 | T-03-05/06 | `cargo test --locked --no-default-features --lib binding_diagnostic` and `cargo test --locked --no-default-features --example retained_counter bound_value_overflow` | Located negative matrix, sign, 9 to 10, ellipsis and full restoration | Passed |
| 03-04-01 | 3 | MVVM-02/03 | T-03-07/08 | `python tests/e2e/retained_counter_windows.py -v RetainedCounterTest.test_bound_click` | Native down/pressed outline, release/one and settled resting state on the same HWND | Passed |
| 03-04-02 | 3 | MVVM-03/04 | T-03-07/08 | `cargo test --locked --all-targets pointer` | Host and external recording pointer matrix, actual call counts and post-rejection activation | Passed |
| 03-05-01 | 4 | PERF-01, MVVM-02 | T-03-09 | Work measurement gate above | Positive mount baseline and actual integer deltas by operation | Passed |
| 03-05-02 | 4 | MVVM-01/02/03/04, PERF-01 | T-03-10 | Desktop gate and both full Rust configurations above | Same process/window, distinct glyphs, model change, valid and failed replacements, initial failure | Passed |

## Wave 0 requirements

Use the existing test runners, fake surface, recorder, system font and PID-scoped Windows capture. New coverage lives with its implementation task. The first test of each task must discriminate the missing behavior before its implementation.

- 03-01 adds the production-path wake queue tracer and the feature-free model tests.
- 03-02 adds observer lifetime, late wake and rollback fixtures with distinct old and candidate models.
- 03-03 preserves the static counter fixture, adds the real bound default and extends the recorder for text baselines, geometry, paint and hit bounds.
- 03-04 adds independent digit masks, native click delivery and the counted pointer matrix.
- 03-05 adds actual parser/root/layout/draw/frame counters, a bounded production scheduling pump and a one-shot external-set argument for the native executable.

## Interaction and evidence

| Scenario | Expected observation |
|---|---|
| Primary down inside, move outside, return, release inside | Outline appears, disappears, reappears, then disappears. One command runs on release. Geometry stays still. |
| Outside-origin press, release outside, secondary interaction, no known position or duplicate release | Zero commands for each invalid activation. |
| Half-open edges and DPI | Left/top belong to the button. Right/bottom do not. At non-unit density, the drawn and clickable rectangles coincide after nested translation. |
| Focus loss, resize, scale change, hidden button, minimize, replacement attempt or close while armed | The next release cannot invoke the prior command. Input on a different window cannot complete the gesture. |
| Bound acquisition and teardown | Resolve each member once. Drop rejected candidate observers. Keep unchanged previous root usable on rejection. Retire successful predecessors, including direct/static mounts and queued wakes. Verify no callback after a retained model is detached. |
| Size matrix | 480 × 320 yields button (168,180)–(312,224). 320 × 480 yields (88,260)–(232,304). Verify the 1.75× recording, 9→10, signs, ellipsis, hidden rows and restore. |
| Work measurement | Report parse/build/measure/arrange/draw/redraw request/present deltas for mount, idle, equal write, changed write, burst and OS expose. Idle/equal are all zero. Changed write paints “42” with parse/build zero. Verify pending requests actually drive the fake. |
| Native acceptance | Confirm “0”, click to “1”, portrait external write to “42”, translated click to “43”, then unchanged “43” on release outside, uncover and restore. Require independently calibrated glyph masks. Exercise valid/invalid initial and replacement files, retained old command and the separate Phase 2 fixture. |

## Source coverage audit

| Source | Outcome or constraint | Plan coverage |
|---|---|---|
| GOAL | SXML counter follows typed Rust state and command without remount | 01 public model and model-driven frame, 03 bound default, 04 desktop activation, 05 counts and pixels |
| REQ MVVM-01 | Public typed property and command in plain Rust | 01-02 external test |
| REQ MVVM-02 | Initial value and external changes on retained view | 01-01 tracer, 02 lifecycle, 03 geometry, 05 work and native evidence |
| REQ MVVM-03 | Completed button activation invokes once and same binding updates | 03-01 recorder, 04 pointer matrix and native click, 05-02 translated native activation |
| REQ MVVM-04 | Missing property/command and incompatible bindings name member and target | 03-03 source matrix, 02-01 atomic rollback, 04-02 old command, 05-02 native diagnostics |
| REQ PERF-01 | Settled idle and update work on actual mounted sample | 01-01 wake tracer, 02-02 suspension, 05-01 measured deltas |
| CONTEXT D-03 | Typed notifying setter and independent command | 01-01/02, 03-01 default binding, 04 native invocation |
| CONTEXT D-04 | Per-build lookup and mount-scoped observation, safe detach | 01-01, 02-01/02, 03-03 and 04-02 |
| CONTEXT delegated decisions | Short borrows, callback removal, external mutation, equal writes and native tests | 01-02, 02-01/02, 05-01/02 |
| RESEARCH | In-process typed handles, per-load ownership, token-located diagnostics, candidate publication | 01, 02 and 03 |
| RESEARCH | Dirty layout and wake events, stale mount/generation, suspension and OS expose | 01, 02 and 05 |
| RESEARCH | Native pointer conversion, translated hit-testing, static regression fixture, independent image oracle and actual work instrumentation | 03, 04 and 05 |
| UI-SPEC | Copy, colors, spacing, typography, overflow priority, pressed/cancel states and diagnostics | 03, 04 and 05 |

## Executed evidence

The checked-in Rust and Windows suites ran on the existing Windows desktop at 125% DPI. All 11 desktop cases passed, including the original five static cases. Both bound replacement cases verified the original window and a subsequent click. The default executable painted 0, 1, 42 and 43 in sequence. Releasing outside, uncovering, and restoring preserved 43. The invalid initial and replacement cases checked distinct located diagnostics.

The final default Cargo run passed 50 library and 13 example tests. With default features disabled, 22 library and 13 example tests passed. The work-count command ran the measured probe plus two tests included with the actual caption and model sources.

| Operation | Parses | Root builds | Measures | Arranges | Draws | Redraw requests | Successful frames |
|---|---:|---:|---:|---:|---:|---:|---:|
| Initial mount and settle | 1 | 1 | 1 | 1 | 1 | 1 | 1 |
| 64 idle turns | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| Equal write | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| Changed write to 42 | 0 | 0 | 1 | 1 | 1 | 1 | 1 |
| Three writes before delivery | 0 | 0 | 1 | 1 | 1 | 1 | 1 |
| Separate OS expose | 0 | 0 | 0 | 0 | 1 | 0 | 1 |

The native button measures 144 × 44 logical pixels. Its 120.677-pixel label at this DPI leaves 11.66 pixels per side. The full-width padding adjustment is recorded in 03-04-SUMMARY.

## Validation sign-off

- [x] Every task has an executable command, stated failing direction and an owner for missing tests.
- [x] Source coverage and wave dependencies are mapped.
- [x] Execution summaries record actual test counts, counter deltas, native results and representative diagnostics.
- [x] Full Rust suites and every required desktop scenario pass.
- [x] Mark the validation status and Nyquist flags after reviewing execution evidence.
