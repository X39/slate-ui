---
phase: 07-compiled-and-runtime-sxml
verified: 2026-12-03
status: passed
score: 4/4 must-haves verified
covered_files:
  - .planning/milestones/v0.2-phases/07-compiled-and-runtime-sxml/07-01-PLAN.md
  - .planning/milestones/v0.2-phases/07-compiled-and-runtime-sxml/07-01-SUMMARY.md
  - .planning/milestones/v0.2-phases/07-compiled-and-runtime-sxml/07-CONTEXT.md
  - .planning/milestones/v0.2-phases/07-compiled-and-runtime-sxml/07-DISCUSSION-LOG.md
  - .planning/milestones/v0.2-phases/07-compiled-and-runtime-sxml/07-PATTERNS.md
  - .planning/milestones/v0.2-phases/07-compiled-and-runtime-sxml/07-RESEARCH.md
  - .planning/milestones/v0.2-phases/07-compiled-and-runtime-sxml/07-REVIEW.md
  - .planning/milestones/v0.2-phases/07-compiled-and-runtime-sxml/07-SECURITY.md
  - .planning/milestones/v0.2-phases/07-compiled-and-runtime-sxml/07-UI-REVIEW.md
  - .planning/milestones/v0.2-phases/07-compiled-and-runtime-sxml/07-UI-SPEC.md
  - .planning/milestones/v0.2-phases/07-compiled-and-runtime-sxml/07-VALIDATION.md
  - Cargo.lock
  - Cargo.toml
  - ReadMe.md
  - build.rs
  - examples/retained_counter.rs
  - examples/retained_counter/bound_counter.sxml
  - examples/retained_counter/model.rs
  - examples/retained_counter/view.rs
  - slate-ui-sxml/Cargo.toml
  - slate-ui-sxml/src/codegen.rs
  - slate-ui-sxml/src/lib.rs
  - slate-ui-sxml/src/syntax.rs
  - src/application.rs
  - src/sxml.rs
  - src/sxml/compiled.rs
  - src/sxml/parser.rs
  - src/sxml/parser/tests.rs
  - src/view_host.rs
  - src/window.rs
  - tests/headless_counter.rs
covered_digest: "v4:sha256:43fe7e0aa87f02c920eeeea177effb45d0bd4ee5676102fe382836ff087c8cf1"
behavior_unverified: 0
overrides_applied: 0
---

# Phase 7 — Compiled and Runtime SXML Verification

| Observable truth | Evidence |
|---|---|
| Cargo generates and mounts the real counter without parsing or opening XML in compiled mode. | The native example built, its binary omitted the raw counter XML, and the graphics-free integration target mounted the same generated document. `compiled_construction_does_not_parse_xml` measured zero parser calls. |
| Editing SXML changes the generated view on an incremental build. | The same Cargo target generated `Counter`, then `Counter & Count`, then `Counter` after restoring the input. The frame parity test passed after each build. |
| Both paths produce equivalent behavior and preserve located construction errors. | The public fixture compared complete frames across initial mount, press, cancellation, click and external model write. It verified idle advances and equal missing-binding locations. |
| Invalid explicit runtime markup identifies its source location and preserves the retained view. | `invalid.sxml:9:3` identified a mismatched closing tag. The previously compiled mount then received another click and rendered 41. The same malformed source also failed Cargo with a source-located diagnostic. |

## Checks

| Check | Result |
|---|---|
| Locked workspace all-targets with graphics, derive and headless fixture | 90 passed |
| Graphics-free library, retained example and headless consumer | 50 passed |
| Graphics-free handwritten runtime consumer and library | 29 passed |
| Derive documentation | 6 passed |
| Native retained counter target | Built and linked |
| Incremental source edit, malformed build and restoration | Passed |

SXML-04 and SXML-05 are satisfied. Foreground Windows interaction was outside this verification run.

## v0.2 closeout re-verification

Re-ran compiled/runtime tests and the parse counter. An incremental caption edit regenerated the decoded caption, malformed markup failed at the original 16:3 location, and restoring the original bytes rebuilt the original view.
