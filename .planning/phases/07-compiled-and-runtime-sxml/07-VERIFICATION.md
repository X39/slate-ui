---
phase: 07-compiled-and-runtime-sxml
verified: 2026-12-03T01:02:13+01:00
status: passed
score: 4/4 must-haves verified
covered_files:
  - .planning/phases/07-compiled-and-runtime-sxml/07-01-PLAN.md
  - .planning/phases/07-compiled-and-runtime-sxml/07-01-SUMMARY.md
  - .planning/phases/07-compiled-and-runtime-sxml/07-CONTEXT.md
  - .planning/phases/07-compiled-and-runtime-sxml/07-DISCUSSION-LOG.md
  - .planning/phases/07-compiled-and-runtime-sxml/07-PATTERNS.md
  - .planning/phases/07-compiled-and-runtime-sxml/07-RESEARCH.md
  - .planning/phases/07-compiled-and-runtime-sxml/07-REVIEW.md
  - .planning/phases/07-compiled-and-runtime-sxml/07-SECURITY.md
  - .planning/phases/07-compiled-and-runtime-sxml/07-UI-REVIEW.md
  - .planning/phases/07-compiled-and-runtime-sxml/07-UI-SPEC.md
  - .planning/phases/07-compiled-and-runtime-sxml/07-VALIDATION.md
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
covered_digest: "v4:sha256:a4ca238c0e77a6cef71e96291936a6eb353c2e036fa5ce068f66236e6d148173"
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
