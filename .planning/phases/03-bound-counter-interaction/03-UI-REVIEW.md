# Phase 03 — UI Review

**Audited:** 2026-12-02  
**Baseline:** `03-UI-SPEC.md` (approved)  
**Screenshots:** not captured (no dev server; this is a native Rust desktop sample)  
**Interaction captures:** off (workflow.ui_interaction_capture is false)

---

## Pillar Scores

| Pillar | Score | Key Finding |
|--------|-------|-------------|
| 1. Copywriting | 4/4 | Contract strings, bound integer states, and actionable binding diagnostics are implemented and covered by native E2E assertions. |
| 2. Visuals | 4/4 | Code and recorder/native evidence establish the centered panel, focal bound value, fixed CTA geometry, and visible pressed treatment. |
| 3. Color | 3/4 | The exact three contract colors are used, but the 480 x 320 geometry projects accent coverage below the specified 10% emphasis target. |
| 4. Typography | 4/4 | The shared 14px semibold label face and 16.8px line height are consistently used for the caption, value, and CTA. |
| 5. Spacing | 2/4 | The full-width CTA deliberately permits less than the required 16px horizontal padding per side. |
| 6. Experience Design | 4/4 | Native tests cover activation, pressed feedback, cancellation, model-originated updates, overflow, replacement recovery, and initial-error exits. |

**Overall: 21/24**

---

## Top 3 Priority Fixes

1. **Restore the CTA's 16px side padding rule at 144px width** — the current relaxation can crowd the label and violates the approved fit/omission behavior — remove the `width + 16` exception in `fits_label` and omit the button whenever its measured label plus 32px cannot fit.
2. **Make the 60/30/10 color target measurable and meet it** — reference-layout geometry projects roughly 62% white, 31% gray, and only about 7–8% accent before rasterized text is counted — add a pixel/recording-renderer coverage assertion and adjust the contract-approved accent treatment if 10% is a hard requirement.
3. **Add a regression assertion for real Segoe CTA clearance** — system-font metrics are explicitly allowed to override the padding rule today — assert at the native reference sizes that the label has at least 16 logical px on both sides, or change the contract before retaining the exception.

---

## Detailed Findings

### Pillar 1: Copywriting (4/4)

- PASS — The document retains the required two literal caption siblings, bound value, and exact CTA: `Counter`, `value`, `{Binding value}`, and `Increment counter` at [examples/counter.sxml](A:/dev/git/slate-ui/examples/counter.sxml:4) through [examples/counter.sxml](A:/dev/git/slate-ui/examples/counter.sxml:8).
- PASS — Invalid-command and incompatible-property diagnostics include source location, member/target, reason, and correction; the native assertions pin the full messages at [tests/e2e/retained_counter_windows.py](A:/dev/git/slate-ui/tests/e2e/retained_counter_windows.py:417) and [tests/e2e/retained_counter_windows.py](A:/dev/git/slate-ui/tests/e2e/retained_counter_windows.py:429).
- PASS — The reported native Windows suite passed all 11 cases this turn, including the initial/replacement diagnostic cases, so the valid zero state is not incorrectly presented as empty or loading.

### Pillar 2: Visuals (4/4)

- PASS — The root paints a white client surface and a centered, clamped panel; the panel bounds derive directly from the contract's `min(320, viewport - 48)` / `min(160, viewport - 48)` geometry at [examples/retained_counter/view.rs](A:/dev/git/slate-ui/examples/retained_counter/view.rs:390) through [examples/retained_counter/view.rs](A:/dev/git/slate-ui/examples/retained_counter/view.rs:429).
- PASS — Recorder coverage pins the two reference CTA origins `(168, 180)` and `(88, 260)`, the 144 x 44 control, centered label, and bound value at [examples/retained_counter.rs](A:/dev/git/slate-ui/examples/retained_counter.rs:491) through [examples/retained_counter.rs](A:/dev/git/slate-ui/examples/retained_counter.rs:517).
- PASS — The pressed-state white inset is rendered only while armed and pressed at [src/components/button.rs](A:/dev/git/slate-ui/src/components/button.rs:115), and native E2E captures/checks the pressed frame before release at [tests/e2e/retained_counter_windows.py](A:/dev/git/slate-ui/tests/e2e/retained_counter_windows.py:315). No current browser-style screenshot is available because this audit found no local web server.

### Pillar 3: Color (3/4)

- WARNING — The implementation uses the approved colors: white window/CTA text, light-gray panel, and `#263B50` accent at [examples/retained_counter/view.rs](A:/dev/git/slate-ui/examples/retained_counter/view.rs:193), [examples/retained_counter/view.rs](A:/dev/git/slate-ui/examples/retained_counter/view.rs:231), [examples/retained_counter/view.rs](A:/dev/git/slate-ui/examples/retained_counter/view.rs:406), [src/components/button.rs](A:/dev/git/slate-ui/src/components/button.rs:108), and [src/components/text_block.rs](A:/dev/git/slate-ui/src/components/text_block.rs:109).
- WARNING — At 480 x 320, the fixed 320 x 160 panel contributes about 31% secondary fill; the 4px outline plus 144 x 44 button contributes about 6.6% accent before text glyphs. This does not demonstrate the UI-SPEC's 60/30/10 emphasis split. There is no automated coverage measurement to prevent the accent proportion from drifting further.

### Pillar 4: Typography (4/4)

- PASS — `LABEL_SIZE` is 14 logical px and `LABEL_LINE_HEIGHT` is 1.2 (16.8px) at [src/components/text_block.rs](A:/dev/git/slate-ui/src/components/text_block.rs:5); all counter text routes through this label role.
- PASS — The production renderer resolves semibold Segoe UI with a system fallback and uses the shared label size at [src/renderers/skia/renderer.rs](A:/dev/git/slate-ui/src/renderers/skia/renderer.rs:187) through [src/renderers/skia/renderer.rs](A:/dev/git/slate-ui/src/renderers/skia/renderer.rs:221).

### Pillar 5: Spacing (2/4)

- WARNING — The contract requires 16px horizontal CTA padding (label plus 32px) and says to omit the CTA if it cannot fit. Instead, [examples/retained_counter/view.rs](A:/dev/git/slate-ui/examples/retained_counter/view.rs:140) through [examples/retained_counter/view.rs](A:/dev/git/slate-ui/examples/retained_counter/view.rs:144) show a 144px button when its measured label is as much as 160px wide. The phase summary records the concrete native result: only 11.66px per side at full width. This is a deliberate but unapproved spacing exception.
- PASS — Other key scale values are implemented: 16px caption/button insets, 8px caption/value horizontal clearance, 4px caption-word gap and panel outline, 44px CTA height, and 144px preferred CTA width ([examples/retained_counter/view.rs](A:/dev/git/slate-ui/examples/retained_counter/view.rs:123), [examples/retained_counter/view.rs](A:/dev/git/slate-ui/examples/retained_counter/view.rs:137), [examples/retained_counter/view.rs](A:/dev/git/slate-ui/examples/retained_counter/view.rs:145)).

### Pillar 6: Experience Design (4/4)

- PASS — The button uses half-open hit bounds, invokes only after a primary release inside its armed bounds, cancels on explicit cancellation, and restores/removes pressed feedback on movement at [src/components/button.rs](A:/dev/git/slate-ui/src/components/button.rs:49) through [src/components/button.rs](A:/dev/git/slate-ui/src/components/button.rs:92). Focus loss calls `cancel_pointer` at [src/application.rs](A:/dev/git/slate-ui/src/application.rs:349).
- PASS — Responsive state behavior is explicit: the caption/button can be omitted, the value remains centered, narrow numeric values become an ellipsis or disappear when even that cannot fit, and invisible controls receive zero bounds ([examples/retained_counter/view.rs](A:/dev/git/slate-ui/examples/retained_counter/view.rs:136), [src/components/text_block.rs](A:/dev/git/slate-ui/src/components/text_block.rs:86)).
- PASS — Reported native Windows evidence passed all 11 tests: click-to-1, model write to 42, translated portrait click to 43, outside-release rejection, cover/uncover and minimize/restore persistence, valid replacement, rejected replacement recovery, and initial binding failure. The work-count probe additionally records zero work for idle/equal writes and retained update work for changed values in `03-05-SUMMARY.md`.

---

## Files Audited

- `03-UI-SPEC.md`, `03-CONTEXT.md`, and `03-01` through `03-05` plans/summaries
- `examples/counter.sxml`
- `examples/retained_counter.rs`
- `examples/retained_counter/view.rs`
- `examples/retained_counter/caption.rs`
- `src/components/button.rs`
- `src/components/text_block.rs`
- `src/application.rs`, `src/window.rs`, `src/sxml/parser.rs`
- `src/renderers/skia/renderer.rs`
- `tests/e2e/retained_counter_windows.py`

Registry audit: skipped — `components.json` is absent and the UI-SPEC declares no third-party registry blocks.
