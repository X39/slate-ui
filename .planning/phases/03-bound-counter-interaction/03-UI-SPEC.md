---
phase: "03"
slug: bound-counter-interaction
status: approved
shadcn_initialized: false
preset: none
created: "2026-12-01"
---

# Phase 3 — Bound Counter Interaction

The window opens with “Counter value”, the current model value, and one “Increment counter” button. A completed click changes the displayed number once. A Rust model write updates that same number even when the pointer is elsewhere.

## Design System

| Property | Contract |
|---|---|
| Tool | none |
| Preset | None |
| Component library | Local Slate UI Rust components and application-owned containers, drawn with Skia |
| Icon library | Windows supplies the native title-bar controls |
| Font | Segoe UI with the existing system sans-serif fallback |

Keep the SXML-registered application components `app:CounterView` and `app:Caption`. Keep the caption's two literal TextBlocks in reading order. Replace the sample's fixed four-stroke `app:Zero` with a bound `TextBlock.Text` so every displayed digit comes from the model. Add a `Button` whose `onClick` resolves a command through the existing `{Callback …}` vocabulary. Preserve Phase 2's static-content evidence in a fixture that still uses the registered zero.

Sources are the Phase 2 UI contract, `examples/counter.sxml`, Phase 3 decisions D-03 and D-04, and MVVM-01 through MVVM-04 and PERF-01. The CTA wording, button geometry, pressed treatment and size priorities below are Phase 3 sample defaults.

## Spacing Scale

| Token | Logical px | Use |
|---|---:|---|
| xs | 4 | Panel outline, gap between caption words, inset for the pressed button outline |
| sm | 8 | Minimum gap between rows and clearance inside the panel |
| md | 16 | Preferred caption top inset, button bottom inset, horizontal button padding |
| lg | 24 | Preferred minimum viewport margin on each side |
| xl | 32 | Inherited scale |
| 2xl | 48 | Total viewport margin per axis |
| 3xl | 64 | Inherited scale |

Center the existing panel. Clamp client width minus 48 to 0–320 and height minus 48 to 0–160. At 480 × 320 the panel starts at (80, 80) and measures 320 × 160. At 320 × 480 it starts at (24, 160) and measures 272 × 160. All dimensions below use logical pixels. Convert to drawable pixels once and use the same arranged bounds for painting and hit testing.

At both reference sizes, center each row horizontally. Start the caption line 16 below the panel top. Anchor the button 16 above the panel bottom. Its preferred width is 144 and its height is 44, the control-size exception. Center the value's line box vertically between the caption line bottom and the button top. Center the button label using its measured text advance and baseline. In landscape the button occupies (168, 180) through (312, 224). In portrait it occupies (88, 260) through (232, 304).

## Typography

| Role | Logical px | Weight | Line height | Use |
|---|---:|---:|---:|---|
| Label | 14 | 600 | 1.2 | Caption, numeric value and button label, using the existing measured Skia label face |
| Body | 16 | 400 | 1.5 | Reserved Phase 2 style |
| Heading | 24 | 600 | 1.2 | Reserved Phase 2 style |

## Color

| Role | Value | Use |
|---|---|---|
| Dominant (60%) | `#FFFFFF` | Window client background and reversed button label |
| Secondary (30%) | `#D3D3D3` | Counter panel fill |
| Accent (10%) | `#263B50` | Panel outline, caption glyphs, bound value glyphs and button fill |
| Destructive | Native theme | Standard window close control |

Use the percentages for emphasis at the reference size. Paint a square-cornered accent button with white type. While the primary pointer is pressed inside an armed button, draw a thin white rectangle inset 4 from its edges. Keep the label, value, and hit rectangle stationary. A settled pointer leaves the button in its resting appearance.

## Copywriting Contract

| Element | Copy or behavior |
|---|---|
| Window title | “Slate UI counter” |
| Caption | “Counter value” from two literal siblings |
| Bound value | Show the complete decimal integer. The sample starts at “0”. One activation shows “1”. |
| Primary CTA | “Increment counter” |
| Empty and loading | Build and resolve the complete local document before first paint. Zero is a valid populated value. |
| Initial binding error | Report source, line, column, member, target, reason and correction through the caller's diagnostic channel. For example, “counter.sxml at line 7, column 16 — unknown command 'incremnt' for Button.onClick. Check the command name against the view model.” Initial failure exits the example with a failure status. |
| Incompatible binding | Identify the expected and supplied kinds or types and the affected target. For example, “'increment' is a command. TextBlock.Text requires a displayable property. Bind the counter value here.” Include the source location. |
| Rejected replacement | Report the binding diagnostic for the candidate. Keep the current counter visible and its command usable. |
| Destructive confirmation | Native Close exits immediately. Counter state is session-local. |

## Interaction

A primary press inside the arranged button arms it. A release inside the same button invokes the command once. A press outside, release outside, secondary click, duplicate release, or loss of window focus before release invokes it zero times. Moving outside removes pressed feedback. Returning inside while the original press is held restores it. A resize, replacement, minimize or close cancels a pending press. Use left/top inclusive and right/bottom exclusive bounds.

The command writes the typed observable. A model-originated write follows the same binding and preserves the mounted root, caption and button. Repeating the current value requests zero update work. A successful replacement drops subscriptions belonging to the old view. A rejected replacement leaves the current subscriptions active. Late notifications after close cannot trigger a frame for the closed window.

## UI Considerations

Applicable state considerations resolved — 8 covered, 0 backstop, 0 unresolved.

| Category | Element | Status | Resolution |
|---|---|---|---|
| populated | Complete view | ✅ covered | The first frame displays the resolved initial number. Incrementing 9 displays 10 centered on the same row. An external write to 42 displays 42. |
| loading | Button and value | ✅ covered | Publish a complete, validated candidate in one mount. Local command completion updates the retained view on demand. |
| partial | Candidate with a later invalid binding | ✅ covered | The previous view keeps its value and responds exactly once to the next click. |
| error | Value and command bindings | ✅ covered | Missing members and incompatible targets follow the Copywriting Contract. Initial failures and replacement failures have distinct caller-visible outcomes. |
| long-text | Caption and button label | ✅ covered | Fit the caption with the Phase 2 leading-text and word-order rules. Shrink the button width to the lesser of 144 and the panel width minus 16. If the full label plus 32 horizontal padding cannot fit, omit the button, clear its hit bounds and center the value in the panel. Keep the caption at its top inset if it clears the value by 8. |
| overflow | Short panel | ✅ covered | Keep 8 clearance between rows. If preferred insets leave insufficient height, omit the caption and center the value above the button with at least 8 clearance above the value. If both rows still cannot fit, omit the button, clear its hit bounds and center the value in the panel. |
| overflow | Numeric value | ✅ covered | Keep all digits and any sign on one line. If the complete value exceeds the panel width minus 16, show a centered ellipsis when it fits. If its line box or ellipsis cannot fit, omit the row. Restoring space reveals the current full value. |
| empty | Zero-size drawable | ✅ covered | Suspend presentation and activation. Retain the mounted model and view. Positive restore shows the latest value and recomputes input bounds. |

### Verification

Use the native Windows counter harness at landscape and portrait reference sizes. Check distinguishable glyph evidence for “0”, a clicked “1”, and a subsequent model-originated value. Exercise the translated button after resize and verify a release outside leaves the value unchanged. Restore or uncover the same window and verify its current number. Keep the Phase 2 document-order and static registration checks using the static fixture where appropriate.

Use the recording renderer for exact strings, centers, pressed feedback, non-overlapping rows, and empty hit bounds when the button is omitted. Exercise non-unit scale and the transition from one to two digits. In a repeatable work-count check, record parse, root construction, layout, draw and frame deltas after settling. An idle interval and a repeated write to the same value add zero frames. A changed value is painted, with zero new parses and root constructions. Record its actual layout and draw counts separately from OS uncover or resize work.

## Registry Safety

| Registry | Blocks used | Safety gate |
|---|---|---|
| None | None | Native Rust components registered locally |

## Checker Sign-Off

- [x] Dimension 1 Copywriting
- [x] Dimension 2 Visuals
- [x] Dimension 3 Color
- [x] Dimension 4 Typography
- [x] Dimension 5 Spacing
- [x] Dimension 6 Registry Safety
- [x] Dimension 7 Inventory Provenance

The checker approved all seven dimensions. The user confirmed the visible elements and interactions.
