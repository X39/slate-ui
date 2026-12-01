---
phase: 01-retained-component-host
reviewed: 2026-12-01T14:32:05Z
depth: standard
files_reviewed: 19
files_reviewed_list:
  - .github/workflows/rust.yml
  - .gitignore
  - Cargo.toml
  - examples/retained_counter.rs
  - src/abstraction.rs
  - src/application.rs
  - src/color.rs
  - src/components/scrollbar.rs
  - src/data/length.rs
  - src/data/rectangle.rs
  - src/data/size.rs
  - src/data/scale_scope.rs
  - src/lib.rs
  - src/main.rs
  - src/renderers.rs
  - src/renderers/skia/renderer.rs
  - src/sxml.rs
  - src/sxml/parser.rs
  - src/window.rs
findings:
  critical: 0
  warning: 0
  info: 0
  total: 0
  necessity: 0
status: clean
---

# Phase 1 remediation review

## Summary

At `989f66b`, all 14 original findings and both follow-up findings are resolved. The final check covered the two issues still open at `2495fb0`.

## Narrative Findings (AI reviewer)

No open findings in the reviewed scope.

| Follow-up finding | Verification |
|---|---|
| CR-11 · Fractional DPI lost the final physical pixel | Pixel-to-unit conversion preserves fractional layout values. The named headless example regression passed and recorded the full 601×479 root at 175% scale. |
| CR-12 · Cleanup discarded the original graphics error | Source inspection confirmed that a failed context release emits a warning and the original Skia target-creation error is returned on both cleanup outcomes. The native double-failure path was not triggered during this check. |

### Disposition of original findings

| Original finding | Disposition | Evidence at reviewed commit |
|---|---|---|
| CR-01 · Missing CI lockfile | Fixed | Git tracks `Cargo.lock` and `.gitignore` now permits it. |
| CR-02 · Empty GL configuration panic | Fixed | `select_config` returns `NoMatchingConfig` and has an empty-iterator test. |
| CR-03 · Initial zero extent | Fixed | The renderer saves the initial extent and defers drawable creation. The host can mount suspended and restore on positive resize. |
| CR-04 · Stale display scale | Fixed | `ScaleFactorChanged` updates the scale, reads the drawable extent and arranges and invalidates the root. |
| CR-05 · Wrong active GL context | Fixed in source | Resize, frame setup, primitives, public canvas access and presentation activate the owning context. Close drops Skia resources under that context or abandons it after activation failure. The fake-surface regression alternates two windows and closes one. |
| CR-06 · Failed window cannot close | Fixed | Public and native close accept failed slots. The tests cover closing after a handled frame failure. |
| CR-07 · Executables report success on failure | Fixed | Both native entry points return a failure exit code after printing the error. |
| CR-08 · Public unfinished XML parser | Fixed | The parser type is crate-private. |
| CR-09 · Invalid scrollbar thumb | Fixed | Arrangement clamps finite range fractions, caps thickness at half the available extent and offsets the vertical thumb by the leading button. |
| CR-10 · Incorrect thickness axis | Fixed | Percentage thickness uses the cross axis in each orientation. |
| WR-01 · Unsafe synthetic window IDs | Fixed | Registry tests use `WindowId::from`. |
| WR-02 · Generation exhaustion | Fixed | Slot reuse skips exhausted generations using checked addition. |
| WR-03 · Unbounded CI job | Fixed | CI sets a 45-minute job timeout. |
| WR-04 · DPI recording coverage | Fixed | Recording tests cover 2× and a 601×479 physical viewport at 1.75×. |
