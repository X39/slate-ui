---
phase: 02-static-sxml-view
reviewed: 2026-12-01T15:51:24Z
depth: standard
files_reviewed: 14
files_reviewed_list:
  - examples/counter.sxml
  - examples/retained_counter.rs
  - examples/retained_counter/caption.rs
  - src/abstraction.rs
  - src/application.rs
  - src/application/replacement_tests.rs
  - src/components.rs
  - src/components/text_block.rs
  - src/renderers/skia/renderer.rs
  - src/samples/MyWindow.sxml
  - src/sxml/parser.rs
  - src/sxml/parser/syntax.rs
  - src/sxml/parser/tests.rs
  - tests/e2e/retained_counter_windows.py
findings:
  critical: 0
  warning: 0
  info: 0
  total: 0
  necessity: 0
status: clean
---

# Phase 2 code review

## Summary

All seven original findings are resolved. The original review covered `b3036e5..a9e7941` and the sample namespace correction in `e134a20`. The follow-up traced the six staged source and test changes through the same public APIs.

## Narrative Findings (AI reviewer)

The final staged revision has zero open findings.

| Original finding | Disposition | Evidence |
| --- | --- | --- |
| CR-01 · Malformed document type can unwind the loader | Resolved | The pre-read check at `src/sxml/parser.rs:264` recognizes unsupported declaration prefixes before the dependency can parse a name. Parser tests check markup boundaries and a declaration-specific diagnostic. The host test checks the old root and redraw count after rejection. |
| CR-02 · Ordinary property hides a namespace binding | Resolved | `src/sxml/parser.rs:317` collects same-tag declarations before expanding the element and properties. The tests exercise both attribute orders, distinct factories, and restoration across siblings. |
| WR-01 · Incomplete closing tag points at its name | Resolved | `src/sxml/parser/tests.rs:223` distinguishes EOF for truncated matching and mismatched tags from the actual name of a complete mismatch. |
| WR-02 · Padded numeric references rejected | Resolved | `src/sxml/parser/syntax.rs:43` accumulates a checked scalar value. Tests cover padded decimal and hexadecimal spellings in properties and namespace URIs, overflow, and illegal scalars. |
| WR-03 · Comments change declarative text | Resolved | `src/sxml/parser.rs:383` retains lexical content until an element boundary. Tests check one setter call across comments, preserved internal whitespace, and an explicitly encoded standalone space. |
| WR-04 · Hidden caption children miss arrangement | Resolved | `examples/retained_counter/caption.rs:38` visits every child and gives omitted children zero bounds. The recorder verifies consecutive wide, narrow and short layouts. Available horizontal space preserves the render origin for zero-advance text. |
| WR-05 · Native oracle loses baseline and color | Resolved | `tests/e2e/retained_counter_windows.py:113` checks word positions in the original band, their relative baseline offsets and accent-colored pixels. Positive and negative controls distinguish a shifted word, wrong fill, swapped words and blank output. |

### Independent checks

- `cargo test --locked --all-targets` passed 39 library tests and 8 example tests.
- `cargo test --locked --no-default-features --lib --example retained_counter` passed 19 library tests and 8 example tests.
- The in-memory Pillow glyph-mask controls passed. Live Windows presentation was outside this follow-up run.
