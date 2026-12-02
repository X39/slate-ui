---
phase: 06-view-model-derive
plan: "02"
subsystem: mvvm
tags: [rust, derive, sxml, headless]
requires:
  - phase: 06-01
    provides: Owned property and command conversions
provides:
  - Opt-in derive and a production consumer using it
affects: [06-03]
actuals:
  tasks: 2
  commits: 2
key-files:
  created: [slate-ui-derive/Cargo.toml, slate-ui-derive/src/lib.rs]
  modified: [Cargo.toml, Cargo.lock, src/lib.rs, examples/retained_counter/model.rs, ReadMe.md]
requirements-completed: [MVVM-05]
coverage:
  - id: D2
    description: The derived retained counter mounts its SXML and responds to headless input and model updates.
    requirement: MVVM-05
    verification:
      - kind: automated_ui
        ref: "cargo test --locked --no-default-features --features derive,headless-test --example retained_counter --test headless_counter"
        status: pass
    human_judgment: false
completed: 2026-12-03
status: complete
---

# Phase 6 Plan 2 Summary

The retained counter now derives its `value` property and `increment` command while loading the same SXML. The guide leads with that counter and retains the service-backed handwritten example.

## Task Commits

1. `34aa15e` enables the optional derive and migrates the retained counter, CI and Windows harness build flags.
2. `b912048` documents the derived and handwritten authoring paths.

## Verification

The graphics-free retained and headless suites passed all 16 tests, and six independent view-host tests passed. The default-graphics launch target compiled, both release checks passed, and the unattended all-targets suite passed 79 tests. A Python AST check verified the native harness build and help flags without launching the desktop.

The lockfile adds only the optional workspace package and dependency references to the four audited registry entries.
