---
phase: 8
slug: sxml-control-templates
status: validated
nyquist_compliant: true
wave_0_complete: true
---

# Phase 08 Validation

| Requirement | Automated evidence |
|---|---|
| STYLE-01 | `shared_template_builds_independent_visual_trees_and_gestures` verifies that the authored fill and nested text are the only button visuals at rest. |
| STYLE-02 | The same test verifies both labels, separate bounds, and an outline contained in the pressed button. |
| STYLE-03 | The reuse test and `pointer_bounds_and_feedback` cover click, cancellation, release outside the control, and duplicate release. |
| SXML-06 | `compiled_and_runtime_counters_render_and_respond_identically` compares full frames and model updates. A rejected visual factory also reports the same original location from both loading paths. |
