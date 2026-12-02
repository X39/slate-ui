---
phase: "06"
slug: view-model-derive
status: validated
nyquist_compliant: true
wave_0_complete: true
created: "2026-12-02"
---

# Phase 6 — Validation Strategy

## Test Infrastructure

The Cargo test harness, rustdoc compile-fail tests, and the headless recording renderer exercise the runtime and generated lookup. Independent Cargo invocations isolate the features.

## Sampling Rate

Run the matching focused command after each task. Run the entire available graphics-free matrix after each wave. Run the locked CI matrix before phase verification. Use one-shot commands so a failed check returns promptly.

## Per-Task Verification Map

| Task | Requirement | Automated verification | Status |
| --- | --- | --- | --- |
| 06-01-01 | MVVM-05 | `cargo test --locked --no-default-features --lib mvvm::` for non-Clone observable value sharing and subscription behavior. | Passed |
| 06-01-02 | MVVM-05 | `cargo test --locked --no-default-features --lib --example counter`, `cargo test --locked --lib application::`, and `cargo test --locked --lib window::` for handwritten lookup and fake-surface behavior. | Passed |
| 06-02-01 | MVVM-05 | The graphics-free derived retained counter and public headless suites passed all 16 tests. The isolated `view_host::` suite passed six tests. The Python AST check verified native harness flags. | Passed |
| 06-02-02 | MVVM-05 | `cargo check --locked --features derive --example retained_counter` compiled the documented desktop launch target. The feature-off test command passed the handwritten model and SXML checks. | Passed |
| 06-03-01 | MVVM-05 | Three expansion diagnostic tests, four public graphics-free tests, and six doctests passed. | Passed |
| 06-03-02 | MVVM-05 | The real renamed consumer passed. Both release configurations compiled and the separate Cargo trees established that the derive dependency is opt-in. The default-graphics all-targets command passed 83 tests, and the default-feature library suite passed 54 tests. | Passed |

## Wave 0 Requirements

- [x] Scaffold the proc-macro target and its lockfile wiring in Task 06-02-01.
- [x] Add positive consumer coverage and focused compile-fail cases in Task 06-03-01.
- [x] Add the renamed dependency fixture in Task 06-03-02.

The existing headless suite provides the acceptance harness for the tracer. Add each new fixture before treating its associated verification as complete.

## Manual-Only Verifications

The acceptance criteria are automated. The native Windows suite requires separately agreed cases and timing under `AGENTS.md`.

## Validation Sign-Off

- [x] The headless tests cover click, cancellation, external writes, idle frames, and rejected replacement recovery.
- [x] Compiler rejection checks establish the intended failure, and positive cases prove valid expansion.
- [x] The matrix covers the renamed consumer, graphics-free derive, and handwritten feature-off runtime.
- [x] Recorded the results on 2026-12-03.

## Validation Audit 2026-12-03

| Metric | Count |
|---|---|
| Gaps found | 1 |
| Resolved | 1 |
| Escalated | 0 |
