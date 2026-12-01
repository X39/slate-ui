---
phase: 02-static-sxml-view
plan: 03
status: complete
subsystem: rendering
requires: [02-01]
provides: [static text measurement and painting, SXML caption siblings]
requirements-completed: [SXML-01]
completed: 2026-12-01
---

# Phase 2 plan 3 — Ordered native text

The example uses sibling TextBlock elements for the caption. Measurement and paint use the same system face, and the application component remains responsible for drawing the zero. The headless tests verify literal order including swapped siblings, 1× and 1.75× positions, UTF-8 clipping and behavior in short and narrow windows.

Seven feature-free example tests passed. The full target suite passed with 32 library and seven example tests. Native lifecycle checks passed for the single-word tracer before the full native verification in plan 04.
