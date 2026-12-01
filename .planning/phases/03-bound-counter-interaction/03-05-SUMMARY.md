---
phase: 03-bound-counter-interaction
plan: "05"
subsystem: retained-ui
tags: [rust, sxml, mvvm]
requires: [static-sxml-view]
provides: [Retained work counts and desktop evidence]
affects: [counter, external-consumer]
tech-stack:
  added: []
  patterns: [retained components]
key-files:
  created:
    - src/application/work_counts.rs
  modified:
    - .planning/phases/03-bound-counter-interaction/03-03-SUMMARY.md
    - .planning/phases/03-bound-counter-interaction/03-VALIDATION.md
    - examples/retained_counter.rs
    - examples/retained_counter/view.rs
    - src/application.rs
    - src/application/binding_tests.rs
    - src/lib.rs
    - src/sxml/parser.rs
    - src/window.rs
    - tests/e2e/retained_counter_windows.py
key-decisions: []
requirements-completed: [MVVM-01, MVVM-02, MVVM-03, MVVM-04, PERF-01]
status: complete
duration: 5min
completed: 2026-12-01
actuals:
  tokens: 7432
  tasks: 2
  commits: 5
plan_head_before: 3f9e049f277f13a6d267df7b6bfa851dddc1631a
plan_head_after: cd88e58bf0a57d3c15a4e384aedcd2bb09736627
---

# Phase 3 Plan 05 — Retained work counts and desktop evidence

The work probe uses the native example’s model, counter document and registered root with a queued fake surface. It counts actual parser, root construction, layout, rendering and successful presentation work. An opt-in signed integer argument makes a single ordinary model write on portrait resize.

## Measurements

| Operation | Parse | Root build | Measure | Arrange | Draw | Redraw request | Present |
|---|---:|---:|---:|---:|---:|---:|---:|
| Initial settle | 1 | 1 | 1 | 1 | 1 | 1 | 1 |
| Idle, 64 turns | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| Equal write | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| Change to 42 | 0 | 0 | 1 | 1 | 1 | 1 | 1 |
| Burst ending at 90 | 0 | 0 | 1 | 1 | 1 | 1 | 1 |
| OS expose | 0 | 0 | 0 | 0 | 1 | 0 | 1 |

## Verification

- `cargo test --locked --lib work_counts -- --nocapture` passed the probe and two tests from the included sample sources. Before instrumentation the two surface counters registered work but the positive parser/root/layout/draw baseline failed.
- `cargo test --locked --all-targets` passed 50 library and 13 example tests. `cargo test --locked --no-default-features --lib --example retained_counter` passed 22 library and 13 example tests.
- `python tests/e2e/retained_counter_windows.py -v` passed all 11 Windows cases. Before the model setter was connected the portrait window retained a single digit where the independent mask expected 42. The final default-window test captured 0, clicked to 1, observed model-written 42 and clicked to 43. Outside release, uncover and restore left 43 visible in the original window.
- Valid bound replacement visibly swapped the caption and accepted the next click. A rejected replacement with a valid first binding identified `onClick`, the missing `incremnt` command, line, column and corrective action. A fresh click incremented the old model once. An initial command used as a display property exited with the located error at line 7, column 16. The original static suite retained its own registered-zero, ordering and diagnostic checks.

## Deviations

The probe counts successful frame finishes separately from existing failure-injection tests’ attempted presents. The desktop cover check verifies that a uniform popup obscures the populated region, accommodating the native system theme. Resize and expose are excluded from the stationary-model measurement.

## Commits

- cd88e58 docs(03-05): record measured Rust and Windows validation results
- 9d21592 feat(03-05): verify native model writes, replacement recovery and retained frames
- 7873fcc test(03-05): require a model-originated change in the live portrait window
- 3be5f4a feat(03-05): count parsing, layout and frames at their actual work sites
- ecf4461 test(03-05): measure the mounted example through the production wake consumer

## Self-Check: PASSED

Verified task commits and expected files in this checkout.
