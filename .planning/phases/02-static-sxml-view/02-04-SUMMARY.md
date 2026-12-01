---
phase: 02-static-sxml-view
plan: 04
status: complete
subsystem: host
requires: [02-01, 02-02, 02-03]
provides: [transactional view replacement, native text and recovery checks]
requirements-completed: [SXML-01, SXML-02, SXML-03]
completed: 2026-12-01
---

# Phase 2 plan 4 — Atomic replacement and desktop verification

The public host API validates and builds the complete document before replacing the current root. Host tests check root identity through rejected documents, redraw, resize and successful retry, and reject stale handles.

Five Windows desktop tests passed in 6.163 seconds. The tests sample actual presented pixels, including the original numeral probes and glyph masks for both words. A replacement with swapped siblings changed the displayed order. A replacement with an unknown application numeral reported line 7, column 6 and kept the old words and strokes through exposure and resize. Invalid startup and missing registration returned failing exits. Blank and swapped glyph controls exercise the caption oracle.

All 33 library and seven external example tests passed with default features. Thirteen feature-free library and seven feature-free external example tests passed. The retained root suspension test passed independently.
