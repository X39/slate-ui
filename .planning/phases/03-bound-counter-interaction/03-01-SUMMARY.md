---
phase: 03-bound-counter-interaction
plan: "01"
subsystem: retained-ui
tags: [rust, sxml, mvvm]
requires: [static-sxml-view]
provides: [Observable counter and retained binding]
affects: [counter, external-consumer]
tech-stack:
  added: []
  patterns: [retained components]
key-files:
  created:
    - examples/retained_counter/model.rs
    - src/application/binding_tests.rs
    - src/mvvm.rs
  modified:
    - examples/retained_counter.rs
    - src/application.rs
    - src/components/text_block.rs
    - src/lib.rs
    - src/sxml/parser.rs
    - src/window.rs
key-decisions: []
requirements-completed: [MVVM-01, MVVM-02]
status: complete
duration: 6min
completed: 2026-12-01
actuals:
  tokens: 6771
  tasks: 2
  commits: 4
plan_head_before: ec7948113a5d1d7e5bd90a48e7a7a52853799ea2
plan_head_after: 769e7088b3f74504a2462d25f4d2f89edcfb63d2
---

# Phase 3 Plan 01 — Observable counter and retained binding

A resolved TextBlock reads the model at arrangement and paints a cached string. The event-loop proxy carries the window generation and mount identity. The example model exposes a saturating integer increment through the public crate.

## Verification

The tracer initially painted `{Binding value}` where the assertion expected `0`. After binding support, the same surface painted `0` and `42` with a single member lookup. `cargo test --locked --lib bound_value_tracer` passed twice. A second red assertion exposed a mutable borrow during destruction of a previous value. Dropping it after publishing the replacement enabled a reentrant read. Both observable tests and the example model test passed with `cargo test --locked --no-default-features --lib --example retained_counter observable`.

## Deviations

The existing checkout is on a normal phase branch for task commits. The typed-value teardown test adds coverage for user code in Rust destructors.

## Commits

- 769e708 feat(03-01): expose the counter field and command to ordinary Rust callers
- 1eacda5 test(03-01): exercise observer teardown and reentrant access
- 7877b23 feat(03-01): present changes to a retained SXML property through the event loop
- 583a502 test(03-01): expose unresolved counter value in the live host

## Self-Check: PASSED

Verified task commits and expected files in this checkout.
