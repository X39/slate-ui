---
phase: "05"
slug: headless-ui-test-framework
status: draft
nyquist_compliant: false
wave_0_complete: false
created: "2026-12-02"
---

# Phase 5 — Validation Strategy

## Test Infrastructure

| Check | Command or evidence |
| --- | --- |
| Existing graphics-disabled behavior | `cargo test --locked --no-default-features --lib --example retained_counter` |
| Existing native-adapter behavior with fake surfaces | `cargo test --locked --all-targets` |
| Consumer acceptance with graphics disabled | Cargo integration test for the existing counter, using the public opt-in fixture |
| Release packaging | `cargo check --locked --release --lib` and evidence that the default build omits the fixture feature |

## Sampling Rate

Run the relevant Cargo test after each implementation task. Run the full acceptance matrix before marking the phase verified. The native-adapter unit tests use fake surfaces.

## Per-Requirement Verification Map

| Requirement | Automated verification | Status |
| --- | --- | --- |
| TEST-01 | Mount the real SXML and counter model from a Cargo integration test with default features disabled | Pending |
| TEST-02 | Exercise named and logical pointer input, advance pending work, and inspect text, bounds, and frame counts | Pending |
| TEST-03 | Assert click, cancellation, external model updates, idle, and failed replacement recovery through the fixture | Pending |

## Wave 0 Requirements

The repository already has a Cargo test harness. The integration test lands with the fixture it exercises.

## Manual-Only Verifications

All Phase 5 acceptance criteria have automated verification. The foreground Windows suite is outside this phase’s acceptance matrix.
