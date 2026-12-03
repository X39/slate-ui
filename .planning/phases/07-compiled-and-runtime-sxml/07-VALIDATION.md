---
phase: 7
slug: compiled-and-runtime-sxml
status: validated
nyquist_compliant: true
wave_0_complete: true
---

# Phase 7 — Validation Strategy

| Requirement | Automated evidence |
|---|---|
| SXML-04 | Passed. The Cargo-generated counter mounted in the graphics-free integration suite. The parse-counter test observed no XML parse for compiled construction. Editing and restoring the input updated the generated Rust without cleaning. |
| SXML-05 | Passed. Runtime parser regressions and generated/runtime frame parity passed. Malformed runtime replacement identified the error location and left the old view responsive. |

Use the production host through ordinary Rust tests and the recording renderer. The graphics-enabled suite builds and checks native integration without running the interactive Windows suite.
