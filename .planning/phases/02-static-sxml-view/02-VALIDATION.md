---
phase: "02"
slug: static-sxml-view
status: draft
nyquist_compliant: false
wave_0_complete: false
created: "2026-12-01"
---

# Phase 2 validation strategy

## Test infrastructure

Cargo's built-in Rust tests exercise the loader, external example and fake native surface. The existing Windows Python unittest builds the real example with Cargo, finds its window by PID and title, captures its client pixels with Pillow and closes it. Run the native test serially on the existing unlocked desktop.

| Gate | Command |
|---|---|
| Parser | `cargo test --locked --no-default-features --lib sxml` |
| External recording renderer | `cargo test --locked --no-default-features --example retained_counter` |
| Public host replacement | `cargo test --locked --lib replacement` |
| Full native Rust suite | `cargo test --locked --all-targets` |
| Feature-free Rust suite | `cargo test --locked --no-default-features --lib --example retained_counter` |
| Actual Windows desktop | `python tests/e2e/retained_counter_windows.py` |

## Sampling rate

Start every implementation task with its failing regression, record the reason, then run its targeted gate after the change. A filtered Cargo run must execute at least one matching test. Run the full native Rust suite and feature-free external recorder suite at each wave boundary. Capture the Phase 1 desktop baseline in wave 1 and run all extended desktop scenarios at the phase gate. A skipped desktop test leaves native verification open.

## Per-task verification map

| Task ID | Plan | Wave | Requirement | Threat ref | Secure behavior | Test type and command | Test file | Status |
|---|---|---|---|---|---|---|---|---|
| 02-01-01 | 01 | 1 | SXML-01, 02 | T-02-01, 02 | Registered named factory produces the visible numeral | External recorder and existing Windows desktop gates | Existing example and Windows harness | Pending |
| 02-01-02 | 01 | 1 | SXML-01, 02 | T-02-01 | Expanded names remain distinct across scope changes | Parser and external recorder gates | Existing parser and example | Pending |
| 02-02-01 | 02 | 2 | SXML-03 | T-02-03, 04 | Scan through EOF and reject malformed input, DTDs and external entities | Parser gate | New `src/sxml/parser/tests.rs` | Pending |
| 02-02-02 | 02 | 2 | SXML-02, 03 | T-02-05 | Locate namespace, attribute and typed-property errors | Parser gate | Same parser test module | Pending |
| 02-03-01 | 03 | 2 | SXML-01 | T-02-07 | Literal text reaches the backend and external recorder | External recorder gate and `cargo check --locked --example retained_counter` | Existing example | Pending |
| 02-03-02 | 03 | 2 | SXML-01, 02 | T-02-06, 07 | Changed source controls order and fitting stays inside panel bounds | External recorder and full native Rust gates | Existing example | Pending |
| 02-04-01 | 04 | 3 | SXML-03 | T-02-08 | Same root after error, single drop after success | Public host replacement gate and `cargo test --locked --lib zero_size_suspend_restore_reuses_root` | Existing application/window test modules | Pending |
| 02-04-02 | 04 | 3 | SXML-01, 02, 03 | T-02-08, 09, 10 | Same actual window redraws old content following a located replacement failure | Actual Windows desktop and both full Rust gates | Existing Windows harness | Pending |

## Wave 0 requirements

The installed Rust test runner and Python/Pillow harness already work. Implement each missing behavior test first inside its owning task. The parser negative matrix goes in the new module named above. Extend the external recorder with ordered text/rectangle operations and deterministic metrics. Extend the existing application fake with root identity, drop counts and content observations. Keep the existing desktop color and lifecycle assertions while adding independent expected word masks, swapped and blank negatives, a valid replacement control and the late-failure scenario.

## Desktop acceptance

1. Launch the embedded default document. At 480 × 320 check both complete word masks in order and the Phase 1 panel, fill, open center and four numeral probes. Resize to 320 × 480, cover/uncover, minimize/restore and close. Check both masks after each exposed frame.
2. Launch with a valid replacement document. Observe the default landscape frame, trigger replacement by resizing the same window and verify the swapped words and registered zero.
3. Launch with a replacement whose first changed child is valid and later child is invalid. Observe the original frame, trigger replacement and collect the actual diagnostic. Then capture original words and numeral at portrait, after uncover and after a further resize. Compare the PID and HWND throughout.
4. Launch invalid initial input, including a missing application numeral registration name. Require a located diagnostic and a nonzero exit. Calibrate native mask tolerance against the OS font with swapped and blank controls. Record actual runs and test counts.

## Source coverage audit

| Source | Item | Plans | Planned evidence |
|---|---|---|---|
| GOAL | Express and safely replace the static sample including a Rust component | 01–04 | Embedded document, app registration, retained host and native positive/negative controls |
| REQ | SXML-01 | 01, 03, 04 | Declaration, paired/empty nodes, attributes, changed document order, two visible words |
| REQ | SXML-02 | 01, 02, 03, 04 | Expanded-name dispatch, scope/alias matrix, real registered Zero, missing local name |
| REQ | SXML-03 | 01, 02, 04 | Located diagnostic matrix, no extra mount work after rejection, successful retry and same-window proof |
| CONTEXT | D-02 | 01, 02, 03 | Sole canonical built-in URI, retained corrected sample and located www diagnostic |
| CONTEXT | Aliases, detached construction and real sample E2E | 01, 02, 04 | Namespace tests, EOF and existing native executable |
| RESEARCH | Pinned reader, exact source spans, scoped names, factory adapter, typed literals and whole-document validation | 01, 02 | Positive/negative loader corpus and unchanged generic registration path |
| RESEARCH | Injectable metrics, same typeface for layout and paint, DPI/overflow and ordered source labels | 03 | Feature-free recorder and native checks |
| RESEARCH | Detached replacement and real desktop glyph oracle | 04 | Fake host counters and old/new word masks across native lifecycle |
| UI-SPEC | Populated, loading, partial, error, long text, overflow, zero drawable, restore/uncover | 02, 03, 04 | Parser diagnostics, arrangement tests and native lifecycle checks |

## Validation sign-off

- [x] All eight tasks have automated verification and explicit red tests.
- [x] Existing toolchain and fixture owners identified.
- [ ] Execution summaries record passing commands with nonzero test counts.
- [ ] Native verification records all four desktop acceptance scenarios.
- [ ] Phase validation audit signed off after execution.
