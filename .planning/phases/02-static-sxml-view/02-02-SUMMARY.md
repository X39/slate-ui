---
phase: 02-static-sxml-view
plan: 02
status: complete
subsystem: sxml
requires: [02-01]
provides: [whole-document validation, source-located diagnostics]
requirements-completed: [SXML-03]
completed: 2026-12-01
---

# Phase 2 plan 2 — Located document errors

The loader validates the document through EOF and reports invalid declarations, malformed trailing content, namespace failures and invalid literal properties. The parser now rejects cases previously accepted in the red tests. Diagnostics retain the failing construct and its position.

Six public-load parser tests passed, including table-driven negative cases. The library and example checked successfully with default features disabled.
