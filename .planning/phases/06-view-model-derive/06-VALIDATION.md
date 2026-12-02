---
phase: "06"
slug: view-model-derive
status: draft
nyquist_compliant: false
wave_0_complete: false
created: "2026-12-02"
---

# Phase 6 — Validation Strategy

## Test Infrastructure

Use the existing Cargo test harness, rustdoc compile-fail tests, and the headless recording renderer. The graphics-free baseline passed 42 tests during research. The target names below describe the planned Cargo layout.

## Sampling Rate

Run the matching focused command after each task. Run the entire available graphics-free matrix after each wave. Run the locked CI matrix before phase verification. Use one-shot commands so a failed check returns promptly.

## Per-Task Verification Map

| Task | Requirement | Automated verification | Status |
| --- | --- | --- | --- |
| 06-01-01 | MVVM-05 | `cargo test --locked --no-default-features --lib mvvm::` for non-Clone observable value sharing and subscription behavior. | Pending |
| 06-01-02 | MVVM-05 | `cargo test --locked --no-default-features --lib --example counter`, `cargo test --locked --lib application::`, and `cargo test --locked --lib window::` for the runtime migration, feature-off handwritten consumer, and fake-surface behavior. | Pending |
| 06-02-01 | MVVM-05 | `cargo test --locked --no-default-features --features derive,headless-test --example retained_counter --test headless_counter` for the real tracer. Run the existing `view_host::` unit checks and the source-only Python AST and flags check specified in the task. | Pending |
| 06-02-02 | MVVM-05 | `cargo check --locked --features derive --example retained_counter` and `cargo test --locked --no-default-features --example counter` for both guide entry points. | Pending |
| 06-03-01 | MVVM-05 | `cargo test --locked -p slate-ui-derive`, `cargo test --locked --no-default-features --features derive --test view_model_derive`, and `cargo test --locked --no-default-features --features derive --doc` for member lookup, generic ownership, and diagnostics. | Pending |
| 06-03-02 | MVVM-05 | `cargo test --locked -p slate-ui-renamed-consumer` for a real manifest alias. Run both release library checks and compare the two independently resolved Cargo trees. Verify the guide and CI against the complete matrix. | Pending |

## Wave 0 Requirements

- [ ] Scaffold the proc-macro target and its lockfile wiring in Task 06-02-01.
- [ ] Add positive consumer coverage and focused compile-fail cases in Task 06-03-01.
- [ ] Add the renamed dependency fixture in Task 06-03-02.

The existing headless suite provides the acceptance harness for the tracer. Add each new fixture before treating its associated verification as complete.

## Manual-Only Verifications

The acceptance criteria are automated. The native Windows suite requires separately agreed cases and timing under `AGENTS.md`.

## Validation Sign-Off

- [ ] The headless tests still cover click, cancellation, external writes, idle frames, and rejected replacement recovery.
- [ ] Compiler rejection checks establish the intended failure, and positive cases prove valid expansion.
- [ ] The matrix covers the renamed consumer, graphics-free derive, and handwritten feature-off runtime.
- [ ] Update the frontmatter after execution evidence is available.
