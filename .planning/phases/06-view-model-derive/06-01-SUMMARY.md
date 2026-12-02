---
phase: 06-view-model-derive
plan: "01"
subsystem: mvvm
tags: [rust, sxml, observable, command]
provides:
  - Owned property and command conversions for handwritten and generated lookup
affects: [06-02, 06-03]
actuals:
  tokens: 2384
  tasks: 2
  commits: 2
key-files:
  modified: [src/mvvm.rs, src/sxml/parser.rs, src/components/button.rs, examples/counter/view_model.rs]
requirements-completed: [MVVM-05]
coverage:
  - id: D1
    description: Handwritten models keep shared property state and invoke owned commands through SXML.
    requirement: MVVM-05
    verification:
      - kind: integration
        ref: "cargo test --locked --no-default-features --lib --example counter"
        status: pass
    human_judgment: false
completed: 2026-12-03
status: complete
---

# Phase 6 Plan 1 Summary

Observable clones share values and subscriptions even when the value cannot be cloned. The member lookup, parser and button retain commands through `Rc<dyn Command>`. Both handwritten models still resolve the same SXML keys.

## Task Commits

1. `b499529` shares observable state through owned property handles.
2. `f74363f` retains named and closure commands through SXML binding.

## Verification

The focused MVVM tests, graphics-free handwritten and retained examples, headless integration suite, application binding tests and window tests passed. The fake-surface suite exercised cancellation and the parser suite exercised binding diagnostics.
