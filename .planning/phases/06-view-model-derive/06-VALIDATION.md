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
| 06-01-01 | MVVM-05 | `cargo test --locked --no-default-features --lib --example counter` for the runtime command migration and handwritten consumer. | Pending |
| 06-01-02 | MVVM-05 | `cargo test --locked --no-default-features --features derive,headless-test --example retained_counter --test headless_counter` for the public derive tracer and retained counter behavior. | Pending |
| 06-02-01 | MVVM-05 | `cargo test --locked -p slate-ui-derive`, `cargo test --locked --no-default-features --features derive --test view_model_derive`, and `cargo test --locked --no-default-features --features derive --doc` for member lookup, generic ownership, and diagnostics. | Pending |
| 06-02-02 | MVVM-05 | `cargo test --locked -p slate-ui-renamed-consumer` for a real manifest alias. Run both release library checks, inspect the feature-off Cargo tree, and verify the guide and CI against the complete matrix. | Pending |

## Wave 0 Requirements

- [ ] Scaffold the proc-macro target and its lockfile wiring in the first derive task.
- [ ] Add positive consumer coverage and focused compile-fail cases with the expansion task.
- [ ] Add the renamed dependency fixture with the Cargo and documentation task.

The existing headless suite provides the acceptance harness for the tracer. Add each new fixture before treating its associated verification as complete.

## Manual-Only Verifications

The acceptance criteria are automated. The native Windows suite requires separately agreed cases and timing under `AGENTS.md`.

## Validation Sign-Off

- [ ] The headless tests still cover click, cancellation, external writes, idle frames, and rejected replacement recovery.
- [ ] Compiler rejection checks establish the intended failure, and positive cases prove valid expansion.
- [ ] The matrix covers the renamed consumer, graphics-free derive, and handwritten feature-off runtime.
- [ ] Update the frontmatter after execution evidence is available.
