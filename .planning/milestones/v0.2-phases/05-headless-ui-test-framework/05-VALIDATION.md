---
phase: "05"
slug: headless-ui-test-framework
status: validated
nyquist_compliant: true
wave_0_complete: true
created: "2026-12-02"
---

# Phase 5 — Validation Strategy

## Test Infrastructure

| Check | Command or evidence |
| --- | --- |
| Existing graphics-disabled behavior | `cargo test --locked --no-default-features --lib --example retained_counter` |
| Existing native-adapter behavior with fake surfaces | `cargo test --locked --all-targets` |
| Consumer acceptance with graphics disabled | `cargo test --locked --no-default-features --features headless-test --test headless_counter` |
| Recording and scheduling regressions | `cargo test --locked --no-default-features --features headless-test --lib view_host::` |
| Release packaging | `cargo check --locked --release --lib` and `cargo check --locked --release --no-default-features --lib --example retained_counter` |

## Sampling Rate

Run the relevant Cargo test after each implementation task. Run the full acceptance matrix before marking the phase verified. The native-adapter unit tests use fake surfaces.

## Per-Requirement Verification Map

| Task | Requirement | Automated verification | Status |
| --- | --- | --- | --- |
| 05-01-01 | TEST-01, TEST-02 | Graphics-disabled consumer test and default-feature application and window unit tests | Passed |
| 05-01-02 | TEST-02, TEST-03 | Consumer interaction test and `view_host::` tests for frame recording and scheduling | Passed |
| 05-01-03 | TEST-01 | Consumer integration command, both release checks, and default all-target test | Passed |

## Wave 0 Requirements

The Cargo harness runs `tests/headless_counter.rs` against the real retained counter. No new test dependency was needed.

## Manual-Only Verifications

All Phase 5 acceptance criteria have automated verification. The foreground Windows suite is outside this phase’s acceptance matrix.

## Validation Sign-Off

Validated on 2026-12-02 with the graphics-disabled consumer target, focused recording and host regressions, both release configurations, and the default and combined-feature all-target runs. The default release library’s Cargo artifact lists `default` and `skia-gl`, with `headless-test` absent.
