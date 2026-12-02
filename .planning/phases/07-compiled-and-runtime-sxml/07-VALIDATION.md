---
phase: 7
slug: compiled-and-runtime-sxml
status: draft
nyquist_compliant: false
wave_0_complete: false
---

# Phase 7 — Validation Strategy

| Requirement | Automated evidence |
|---|---|
| SXML-04 | Real Cargo-generated counter in the graphics-free integration suite. A direct parse-counter test checks compiled construction skips XML parsing. Edit, rebuild, and restore the same source without cleaning. |
| SXML-05 | Runtime parser regressions, generated/runtime frame parity, and a malformed runtime replacement of a mounted counter with source diagnostics and recovery. |

Use the production host through ordinary Rust tests and the recording renderer. The graphics-enabled suite builds and checks native integration without running the interactive Windows suite.
