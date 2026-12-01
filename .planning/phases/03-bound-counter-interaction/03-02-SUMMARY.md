---
phase: 03-bound-counter-interaction
plan: "02"
subsystem: retained-ui
tags: [rust, sxml, mvvm]
requires: [static-sxml-view]
provides: [Mount lifetime and replacement]
affects: [counter, external-consumer]
tech-stack:
  added: []
  patterns: [retained components]
key-files:
  created:

  modified:
    - src/application/binding_tests.rs
    - src/application/replacement_tests.rs
    - src/window.rs
key-decisions: []
requirements-completed: [MVVM-02, MVVM-04]
status: complete
duration: 2min
completed: 2026-12-01
actuals:
  tokens: 3527
  tasks: 2
  commits: 4
plan_head_before: c6bb2a93b49335f67db55930515fc069f15ac0b8
plan_head_after: e7b1dfa7a01b47afc5abd4879dd055f0825e3324
---

# Phase 3 Plan 02 — Mount lifetime and replacement

One mount owns the root and its subscription guards. A replacement validates every attribute before publication. A suspended window retains its root and reads the latest value on restore.

## Verification

The replacement test initially observed an extra call into A during activation of B. The lifecycle test initially found one listener after close. The final targeted runs passed one replacement test, two lifecycle tests and one pre-existing zero-size restore test. They exercise stale wakes, slot reuse, separate windows, rejected candidates, static and programmatic replacements and backend failures. Existing surface operation errors keep their source.

## Deviations

The observer probes also run a model write during attachment of the replacement to exercise application reentry.

## Commits

- e7b1dfa fix(03-02): detach observations on close and terminal graphics failures
- 50603f6 test(03-02): cover suspension and terminal observer lifetimes
- a80021c fix(03-02): retire the previous mount before connecting its successor
- ad7bce7 test(03-02): check observer ownership during bound replacement

## Self-Check: PASSED

Verified task commits and expected files in this checkout.
