# Phase 2 — Static SXML View UI Review

**Audited** December 1, 2026 against the approved 02-UI-SPEC.md.

**Screenshots** The independent Windows verifier inspected four native captures at 125% DPI. This review used its recorded observations. No additional captures were taken. Browser interaction capture was off.

## Pillar scores

| Pillar | Score | Finding |
|---|---|---|
| Copywriting | 4/4 | The two SXML attributes supply the exact caption in reading order. An alternate document changes the observed output. |
| Visuals | 4/4 | Both reference layouts preserve the centered, open zero beneath a distinguishable two-word caption. |
| Color | 4/4 | Both words contain exact accent pixels across the four native captures. The independent panel and numeral probes also pass. |
| Typography | 4/4 | The backend selects the specified semibold face and size. Both words share an inferred baseline in every capture. |
| Spacing | 4/4 | Recorder coordinates at both reference sizes match the panel margins, numeral dimensions and caption inset. |
| Experience design | 4/4 | Native resize, uncover, restore and recovery from rejected input preserve the expected frame. |

**Overall 24/24.** No visible contract deviations or native flow blockers were established. This score covers the sample UI. Parser conformance and overall phase acceptance have their own verification report.

## Detailed findings

- **Copywriting.** The title comes from the native window builder. The sample declares “Counter” and “value” on separate elements and registers the zero separately. The recorder swaps the words and verifies the new order. The Windows suite also exercises initial diagnostics and rejected replacements. See `examples/counter.sxml:2`, `src/renderers/skia/renderer.rs:284`, `examples/retained_counter.rs:519` and `tests/e2e/retained_counter_windows.py`.
- **Visuals.** The panel paints fill, caption, zero and outline in contract order. The desktop oracle compares the two word shapes with independent font masks and probes the background, outline, fill and numeral. The verifier reported five passing native cases. See `examples/retained_counter.rs:208` and `tests/e2e/retained_counter_windows.py`.
- **Color.** White surrounds the gray panel. The three accent uses are the caption, four numeral strokes and panel outline. The verifier found exact RGB (38, 59, 80) inside each word at both sizes and after uncover and restore. The spec defines the percentages as emphasis at reference size. See `src/components/text_block.rs:92` and `examples/retained_counter.rs:137`, `:233`.
- **Typography.** One caption role uses 14 logical px, weight 600 and a 16.8 px line height. Both words use the same vertically scaled font metrics. The verifier independently inferred baseline row 20 relative to the caption band for each word in all four captures. See `src/components/text_block.rs:5` and `src/renderers/skia/renderer.rs:193`.
- **Spacing.** Recorder expectations place the panel at (80, 80) in landscape and (24, 160) in portrait. The sample preserves the 48 × 64 zero, 16 px caption top inset, 4 px interword gap and 8 px minimum clearance. Layout centers the visible prefix and gives omitted children zero space. See `examples/retained_counter.rs:202`, `:354`, `:666`, `:687` and `examples/retained_counter/caption.rs:34`.
- **Experience design.** Host instrumentation exercises suspended presentation, atomic replacement and redraw after rejection. Native tests exercise the normal lifecycle, valid replacement, failed replacement and initial diagnostics. The verifier ran the five-case desktop suite. Its results precede the concurrent changes to the native oracle. The assigned desktop executor owns that retest. See `src/window.rs:454`, `src/application/replacement_tests.rs:88` and `tests/e2e/retained_counter_windows.py`.

## Priority fixes and remaining coverage

**Priority fixes 0.** Three optional checks would extend coverage beyond the reference captures.

1. Capture the caption at the first drawable width that truncates its second word. The recorder currently covers this boundary.
2. Exercise the height threshold where the caption first disappears, then enlarge the native window and compare the restored line with the original.
3. Repeat the native comparison at a second display scale to complement the observed 125% pixel geometry.

## Files audited

The six findings above identify the implementation and test files examined. The approved contract and 02-VERIFICATION.md supply the design baseline and independent desktop evidence respectively.
