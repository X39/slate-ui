---
phase: 03-bound-counter-interaction
plan: "03"
subsystem: retained-ui
tags: [rust, sxml, mvvm]
requires: [static-sxml-view]
provides: [Bound counter layout and button]
affects: [counter, external-consumer]
tech-stack:
  added: []
  patterns: [retained components]
key-files:
  created:
    - examples/retained_counter/static_counter.sxml
    - examples/retained_counter/view.rs
  modified:
    - examples/counter.sxml
    - examples/retained_counter.rs
    - src/abstraction.rs
    - src/components.rs
    - src/components/button.rs
    - src/components/text_block.rs
    - src/lib.rs
    - src/sxml/parser.rs
    - src/sxml/parser/tests.rs
    - src/window.rs
    - tests/e2e/retained_counter_windows.py
key-decisions: []
requirements-completed: [MVVM-01, MVVM-02, MVVM-03, MVVM-04]
status: complete
duration: 4min
completed: 2026-12-01
actuals:
  tokens: 13325
  tasks: 3
  commits: 6
plan_head_before: f0274b42eefe93416b1c86afbef5e2d55b9024ce
plan_head_after: f7db47e4dd448e4e67495d3f7242e903856cc0d3
---

# Phase 3 Plan 03 — Bound counter layout and button

The public component input hook accepts local pointer coordinates. The example registers its nested panel and caption, creates a bound value row and activates a retained command through the button. The previous static document is preserved as a fixture.

## Verification

The three red runs exposed an unregistered Button, two caption words without a numeric or button row, and a partial signed number. Recorder tests now verify exact strings, baseline and center, half-open local activation, responsive row omission, non-unit scale and ellipsis restoration. The diagnostic matrix checks attribute locations, member kinds and corrections. The final default Rust run passed 46 library and 12 example tests. The feature-free run passed 22 library and 12 example tests. All five Phase 2 Windows tests passed against the static fixture.

## Deviations

BoundView exposes a subscription method that also permits feature-free hosts to use the same validated tree. 

## Commits

- f7db47e feat(03-03): preserve complete numeric text and diagnose invalid member bindings
- 871a38e test(03-03): require an entire number or an ellipsis in a narrow row
- 6545ee6 feat(03-03): fit bound counter rows and retain the static SXML fixture
- ffb0800 test(03-03): check bound default geometry and responsive row priorities
- 9adb615 feat(03-03): activate bound commands in locally arranged counter buttons
- 8645c7c test(03-03): exercise the new bound counter tree from the example

## Self-Check: PASSED

Verified task commits and expected files in this checkout.
