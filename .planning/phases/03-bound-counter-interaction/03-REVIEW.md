---
phase: 03-bound-counter-interaction
reviewed: 2026-12-02T11:12:02Z
depth: standard
files_reviewed: 19
files_reviewed_list:
  - examples/retained_counter/model.rs
  - src/application/binding_tests.rs
  - src/mvvm.rs
  - examples/retained_counter.rs
  - src/application.rs
  - src/components/text_block.rs
  - src/lib.rs
  - src/sxml/parser.rs
  - src/window.rs
  - src/application/replacement_tests.rs
  - examples/retained_counter/static_counter.sxml
  - examples/retained_counter/view.rs
  - examples/counter.sxml
  - src/abstraction.rs
  - src/components.rs
  - src/components/button.rs
  - src/sxml/parser/tests.rs
  - tests/e2e/retained_counter_windows.py
  - src/application/work_counts.rs
findings:
  critical: 0
  warning: 1
  info: 0
  total: 1
  necessity: 0
status: issues_found
---

# Phase 3: Code Review Report

**Reviewed:** 2026-12-02T11:12:02Z
**Depth:** standard
**Files Reviewed:** 19
**Status:** issues_found

## Summary

The five Phase 3 summaries resolved to 19 unique source and test assets. The retained binding, mount replacement, wake coalescing, observer teardown, pointer cancellation, SXML diagnostics, sample layout, and Windows harness were reviewed at standard depth.

One correctness/robustness issue was found in the public Button component. The sample's Panel normally hides the button before it becomes this small, so the existing sample and native tests do not exercise the failing public-component state. No security, data-loss, or necessity findings were identified.

## Narrative Findings (AI reviewer)

### Warnings

#### WR-01: Constrained buttons paint invalid geometry outside their arranged bounds

**Classification:** WARNING
**File:** `src/components/button.rs:63-64,115-126`
**Issue:** `Button::arrange` accepts every positive size, even one smaller than the label or the 4-unit pressed inset. It then centers the full label with a negative `label_x` and, while pressed, submits widths such as `self.width - 8.0` and heights such as `self.height - 10.0` to the renderer. A Button can be registered as the document root and receives the window's size directly, so a narrow positive window (for example 5 x 5 logical units) reaches this state without the sample Panel's omit-button guard. This violates the public `Component::arrange` contract that rendering must not exceed the given size and passes reversed rectangles to the Skia backend.
**Fix:** Cache whether the complete label fits during `arrange`, suppress or truncate it when it does not, and derive the pressed inset from the available dimensions so every emitted rectangle remains positive and inside the assigned bounds. For example:

```rust
let label_width = self.metrics.advance(&self.label, scale);
self.label_visible = label_width <= self.width;
self.label_x = ((self.width - label_width) / 2.0).max(0.0);
self.pressed_inset = 4.0_f32
    .min(self.width / 2.0)
    .min(self.height / 2.0);
```

Then draw the label only when `label_visible`, and draw each pressed edge only when its computed width and height are greater than zero. Add a recording-renderer test that arranges a root Button at widths/heights below 10 and asserts that every draw stays within the assigned bounds.

---

_Reviewed: 2026-12-02T11:12:02Z_
_Reviewer: the agent (gsd-code-reviewer)_
_Depth: standard_
