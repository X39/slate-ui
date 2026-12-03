---
phase: 06-view-model-derive
verified: 2026-12-03
status: passed
score: 12/12 must-haves verified
covered_files:
  - .github/workflows/rust.yml
  - .planning/milestones/v0.2-phases/06-view-model-derive/06-01-PLAN.md
  - .planning/milestones/v0.2-phases/06-view-model-derive/06-01-SUMMARY.md
  - .planning/milestones/v0.2-phases/06-view-model-derive/06-02-PLAN.md
  - .planning/milestones/v0.2-phases/06-view-model-derive/06-02-SUMMARY.md
  - .planning/milestones/v0.2-phases/06-view-model-derive/06-03-PLAN.md
  - .planning/milestones/v0.2-phases/06-view-model-derive/06-03-SUMMARY.md
  - .planning/milestones/v0.2-phases/06-view-model-derive/06-CONTEXT.md
  - .planning/milestones/v0.2-phases/06-view-model-derive/06-REVIEW.md
  - .planning/milestones/v0.2-phases/06-view-model-derive/06-SECURITY.md
  - .planning/milestones/v0.2-phases/06-view-model-derive/06-VALIDATION.md
  - Cargo.lock
  - Cargo.toml
  - ReadMe.md
  - examples/counter/view_model.rs
  - examples/retained_counter.rs
  - examples/retained_counter/bound_counter.sxml
  - examples/retained_counter/model.rs
  - slate-ui-derive/Cargo.toml
  - slate-ui-derive/src/lib.rs
  - src/application/binding_tests.rs
  - src/application/work_counts.rs
  - src/components/button.rs
  - src/data/orientation.rs
  - src/lib.rs
  - src/mvvm.rs
  - src/sxml/parser.rs
  - src/sxml/parser/tests.rs
  - src/view_host.rs
  - src/window.rs
  - tests/e2e/retained_counter_windows.py
  - tests/headless_counter.rs
  - tests/renamed-consumer/Cargo.toml
  - tests/renamed-consumer/src/lib.rs
  - tests/view_model_derive.rs
covered_digest: "v4:sha256:8e417ec34686f28a7342ed68cc06432ddfe96c6942551f8e44eb7b87ce3c2e70"
behavior_unverified: 0
overrides_applied: 0
---

# Phase 6 — View-Model Derive Verification

**Goal** — A Rust author can expose observable properties and commands to SXML through a derive.

## Observable Truths

| Plan | Truth | Evidence | Result |
| --- | --- | --- | --- |
| 06-01 | A graphics-free, feature-off handwritten model resolves owned commands and properties. | The feature-off library and handwritten example passed. The root Cargo tree omitted the derive package. | Verified |
| 06-01 | Named commands and closures invoke through owned handles. | `owned_handles_invoke_named_and_closure_commands` and the public tests exercised both forms. | Verified |
| 06-01 | The handwritten counter still reads and updates its actual bound SXML. | The feature-off `counter` tests exercised rendered text, a logical click, observable notification, and a missing-command diagnostic. | Verified |
| 06-01 | A displayable observable clone shares even a non-Clone value and its listeners. | `owned_observable_shares_non_clone_values_and_listeners` and the public derive suite each observed one notification on a changed value. | Verified |
| 06-02 | The opt-in retained counter uses the derive through its original SXML with graphics disabled. | The retained model derives its two real members and the headless target imports the actual model and document. Both targets passed independently of graphics. | Verified |
| 06-02 | A click updates once, cancellation makes no change, external writes render, and idle advances add no frames. | The headless integration suite asserts the count, recorded geometry and text, and frame counts. | Verified |
| 06-02 | After a rejected replacement, the old view still renders and responds. | The real headless test rejects a missing binding and observes the original mounted view update on another click. | Verified |
| 06-03 | Only marked fields resolve, using exact default or override names. | The public test covers private fields, ignored public fields, raw identifiers, case and underscore distinctions, and an XML-escaped override in each role. | Verified |
| 06-03 | Empty and unit models resolve nothing and generics preserve the author's bounds. | The public test checks unit, empty and unmarked models and a model with type, lifetime, const, and existing where predicates. | Verified |
| 06-03 | Invalid declarations yield compiler diagnostics. | Macro tests assert rejection reasons and the first-declaration diagnostic for duplicates. The doctests run one valid expansion and five compiler-rejected uses. | Verified |
| 06-03 | Resolved handles share state and outlive their model. | The public test checks notifications, direct shared-state adapters, concrete Rc aliases and erased Rc pointer identity. It invokes a retained handle after dropping the model. | Verified |
| 06-03 | A real Cargo alias works and the handwritten feature-off path remains independent. | The renamed fixture resolves and invokes through `slate_widgets`. Separate feature-off release and test commands and the dependency-graph assertion passed. | Verified |

## Requirement Coverage

**MVVM-05** is satisfied by the derived counter, compiler diagnostics, and the handwritten counter using the same `ViewModel::resolve` contract. The three plans cover every Phase 6 requirement. The implementation and guide honor decisions D-01 through D-10.

## Automated Checks

| Check | Result |
| --- | --- |
| Default graphics all-targets with `derive,headless-test` | 83 passed |
| Default library with derive off | 54 passed |
| Graphics-free library and handwritten counter with defaults off | 28 passed |
| Graphics-free retained and headless counter with `derive,headless-test` | 16 passed |
| Graphics-free headless host with only `headless-test` | 6 passed |
| Proc-macro package, public graphics-free derive tests, and derive rustdoc | 3, 4, and 6 passed |
| Renamed Cargo consumer with graphics defaults off | 1 passed |
| Both release library configurations and the documented retained launch target | Compiled |
| Independent locked Cargo trees | Optional derive edge absent with derive off and present with it on |
| Windows Python harness source | AST and Cargo flags passed |

The Phase 5 regression checks passed through the derived headless consumer, the isolated host and the fake-surface application and window suites. The audited dependency versions and registry checksums were preserved. Security verification closed all six tracked threats, and code review recorded zero findings.

## Human Verification

The phase's criteria are covered by unattended tests. The visual audit was inapplicable to this view-model authoring and binding phase. The foreground Windows harness was checked as source.

## v0.2 closeout re-verification

Re-ran public derive, proc-macro, renamed-consumer, handwritten, and six doctests. Locked normal dependency trees confirmed the optional derive edge is absent with the feature disabled.
