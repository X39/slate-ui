---
phase: 06-view-model-derive
plan: "03"
subsystem: mvvm
tags: [rust, derive, diagnostics, cargo]
requires:
  - phase: 06-02
    provides: The real retained counter using the opt-in derive
provides:
  - Field grammar, generic ownership, compile-time diagnostics and Cargo alias support
affects: [07, 08]
actuals:
  tasks: 2
  commits: 3
key-files:
  created: [tests/view_model_derive.rs, tests/renamed-consumer/Cargo.toml, tests/renamed-consumer/src/lib.rs]
  modified: [slate-ui-derive/src/lib.rs, src/mvvm.rs, Cargo.toml, Cargo.lock, .github/workflows/rust.yml, ReadMe.md]
requirements-completed: [MVVM-05]
coverage:
  - id: D3
    description: Public lookup handles exact names, generics, shared state and invalid declarations.
    requirement: MVVM-05
    verification:
      - kind: integration
        ref: "cargo test --locked --no-default-features --features derive --test view_model_derive"
        status: pass
      - kind: unit
        ref: "cargo test --locked -p slate-ui-derive"
        status: pass
      - kind: other
        ref: "cargo test --locked --no-default-features --features derive --doc"
        status: pass
    human_judgment: false
  - id: D4
    description: The derive works with a real renamed graphics-free dependency and remains opt-in.
    requirement: MVVM-05
    verification:
      - kind: integration
        ref: "cargo test --locked -p slate-ui-renamed-consumer"
        status: pass
      - kind: other
        ref: "Independent locked Cargo trees with derive enabled and disabled"
        status: pass
    human_judgment: false
completed: 2026-12-03
status: complete
---

# Phase 6 Plan 3 Summary

The derive recognizes both marked roles, validates exact SXML names, retains the caller's generic predicates, and resolves the runtime through its Cargo dependency name. The public tests exercise XML-escaped names, shared subscriptions, and pointer identity after the model drops.

## Task Commits

1. `4b226c0` completes grammar, public ownership coverage, and compiler-rejection tests.
2. `87a8b8e` verifies an aliased consumer and separates the locked CI builds by feature.
3. `301a37f` retains the application work-count test with derive disabled and adds that configuration to CI.

## Verification

The default graphics all-targets command passed 83 tests. Separate invocations verified the handwritten runtime, the derived retained counter and headless fixture, six headless host tests, three macro diagnostic tests, four graphics-free derive tests, six doctests, the renamed consumer, and both release configurations. The Windows harness source-only check and the independent Cargo dependency graph comparison also passed.

## Deviations

The full doctest command exposed two existing orientation diagrams treated as Rust. Their fences now use `text`, allowing the required doctest suite to run without changing the diagrams.

The Phase 5 regression checks exposed a default-feature application test that imports the retained counter model. When derive is disabled, that test fixture supplies its own handwritten lookup. The default library suite passed 54 tests, and the full phase matrix passed again.
