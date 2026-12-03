---
phase: 08-sxml-control-templates
verified: 2026-12-03
status: passed
score: 4/4 must-haves verified
covered_files:
  - .planning/milestones/v0.2-phases/08-sxml-control-templates/08-01-PLAN.md
  - .planning/milestones/v0.2-phases/08-sxml-control-templates/08-01-SUMMARY.md
  - .planning/milestones/v0.2-phases/08-sxml-control-templates/08-CONTEXT.md
  - .planning/milestones/v0.2-phases/08-sxml-control-templates/08-DISCUSSION-LOG.md
  - .planning/milestones/v0.2-phases/08-sxml-control-templates/08-RESEARCH.md
  - .planning/milestones/v0.2-phases/08-sxml-control-templates/08-REVIEW.md
  - .planning/milestones/v0.2-phases/08-sxml-control-templates/08-SECURITY.md
  - .planning/milestones/v0.2-phases/08-sxml-control-templates/08-UI-REVIEW.md
  - .planning/milestones/v0.2-phases/08-sxml-control-templates/08-UI-SPEC.md
  - .planning/milestones/v0.2-phases/08-sxml-control-templates/08-VALIDATION.md
  - Cargo.lock
  - Cargo.toml
  - ReadMe.md
  - build.rs
  - examples/retained_counter.rs
  - examples/retained_counter/bound_counter.sxml
  - slate-ui-sxml/src/lib.rs
  - src/components.rs
  - src/components/border.rs
  - src/components/button.rs
  - src/components/stack_panel.rs
  - src/components/text_block.rs
  - src/sxml/compiled.rs
  - src/sxml/parser.rs
  - src/sxml/parser/template.rs
  - src/view_host.rs
  - tests/e2e/retained_counter_windows.py
  - tests/headless_counter.rs
covered_digest: "v4:sha256:71b88280f1a851f3cc04193291a9e66cbc7f68529ff84ed6a3f75b3c16925abe"
behavior_unverified: 0
overrides_applied: 0
---

# Phase 08 Verification

| Requirement | Result |
|---|---|
| STYLE-01 | Both loading paths resolve the nested Border, StackPanel and TextBlock through the registered factories. Changing the template fill changes recorded output. |
| STYLE-02 | Two buttons using one definition show different labels. Pressing either button draws four outline rectangles inside its own bounds and leaves the other button unchanged. |
| STYLE-03 | Clicking increments once. Cancellation and out-of-bounds release produce zero calls. A rejected template replacement preserves the previous frame and command behavior. |
| SXML-06 | The compiled and runtime mounts produced equal frames at rest, while pressed, after cancellation, after a click, and after an external model write. Both modes also reported the original position of a rejected template visual. |

## Checks

| Check | Result |
|---|---|
| Locked workspace all targets with graphics, derive and headless fixture | 92 passed |
| Locked workspace all targets with graphics disabled, derive and headless fixture | 63 passed |
| Python native test source | Syntax checked |

The foreground Windows interaction suite was outside this run.

## v0.2 closeout re-verification

Re-ran the shared template, gesture, layout and compiled/runtime frame tests on the final source. The graphics-enabled workspace passed 92 tests and the graphics-free workspace passed 63.
