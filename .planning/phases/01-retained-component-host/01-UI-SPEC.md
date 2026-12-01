---
phase: "01"
slug: retained-component-host
status: approved
shadcn_initialized: false
preset: none
created: "2026-12-01"
---

# Phase 1 — Retained Component Host

The counter example opens one resizable desktop window. A static zero inside an outlined panel identifies the application-owned content after each redraw or resize. The panel and zero use the rectangle primitive already available to the recording and Skia renderers.

## Design System

| Property | Value |
|---|---|
| Tool | none |
| Preset | Not applicable |
| Component library | Project-local Rust capability traits. The example supplies the container and its leaf. |
| Icon library | Native Windows title-bar controls |
| Font | Windows controls the caption font. The sample paints the zero with rectangles. |

The phase context assigns child traversal to the container. API-01 and API-02 require the same application-owned components to run against the public traits and the recording renderer. The dimensions, palette and static numeral below are example defaults, local to the example.

## Spacing Scale

| Token | Logical px | Use |
|---|---:|---|
| xs | 4 | Panel outline |
| sm | 8 | Stroke of the zero |
| md | 16 | Standard spacing scale |
| lg | 24 | Preferred minimum margin between panel and viewport edges |
| xl | 32 | Standard spacing scale |
| 2xl | 48 | Preferred width of the zero |
| 3xl | 64 | Preferred height of the zero |

### Layout and paint order

- The root fills the drawable client area. Center a panel in it, up to 320 × 160 logical px. For each axis, use the smaller of the cap and the available extent minus 48, clamped to zero. A 480 × 320 client area yields a panel at (80, 80). At 320 × 480 it moves to (24, 160) and measures 272 × 160. These are sample sizes for verification.
- Center the 48 × 64 zero within the panel’s inner bounds. Paint the four sides of a rectangular zero, leaving its center transparent. Scale width, height and stroke together when the inner bounds are smaller. Limit the panel outline to half the smaller panel dimension and omit primitives with zero area. These rules also apply to a narrow strip of positive drawable area.
- In the recording renderer, observe the root background, panel fill, numeral strokes, then inset panel outline. The root delegates to the panel, and the panel measures, arranges and draws the numeral. The host calls only the root. Both renderers use the same arranged geometry.
- Express sample layout in logical pixels and convert to drawable coordinates once using the current scale. Keep edges aligned across redraws. Native decorations stay outside the measured client area.

## Typography

| Role | Logical px | Weight | Line height |
|---|---:|---:|---:|
| Label | 14 | 600 | 1.2 |
| Body | 16 | 400 | 1.5 |
| Heading | 24 | 600 | 1.2 |

These are reserved sample text defaults for the progressive example. Phase 1 has one graphic numeral and a system-drawn window caption. The host needs only rectangle drawing for its client content.

## Color

| Role | Value | Use |
|---|---|---|
| Dominant (60%) | `#FFFFFF` | Root background, matching `Color::WHITE` |
| Secondary (30%) | `#D3D3D3` | Panel fill, matching `Color::LIGHT_GRAY` |
| Accent (10%) | `#263B50` | The four strokes of the zero and the panel outline |
| Destructive | Native theme | Windows draws its standard close control |

The percentages describe visual emphasis at the reference size. Resizing changes the area occupied by each color. The numeral’s shape carries its meaning independently of the accent hue.

## Copywriting Contract

| Element | Copy or behavior |
|---|---|
| Window title | “Slate UI counter” |
| Sample value | “0”, drawn as the static numeral |
| Primary CTA | Native window controls handle resize, minimize, restore and close. In-window activation starts in Phase 3. |
| Empty state heading and body | The example mounts its root on launch. A zero-sized drawable suspends presentation and carries no message. |
| Surface creation error | “Couldn’t create the drawing surface. {backend reason}. Run the example again to retry.” Return the failed operation and cause to the caller. |
| Presentation error | “Couldn’t present the frame. {backend reason}. Run the example again to retry.” Report the cause through the caller’s diagnostic channel, which remains available when the surface cannot paint. |
| Destructive confirmation | Native Close exits the example immediately. It has no unsaved data. |

The diagnostic examples assume the sample exits after reporting a failed create or present operation. This sample policy gives the caller a defined outcome. Zero drawable size follows the separate suspension path below.

## UI Considerations

Applicable state considerations resolved: 8 covered, 0 backstop, 0 unresolved.

| Category | Element(s) | Status | Resolution / Reason |
|---|---|---|---|
| populated | Mounted root | ✅ covered | A positive-sized client area at either reference size displays the panel and zero in the specified draw order. |
| overflow | Panel and numeral | ✅ covered | Narrow or short positive extents shrink each axis independently. Every visible stroke lies within its arranged bounds. |
| long-text | Native window title | ✅ covered | Windows handles caption truncation at narrow widths. The sample value is the single fixed numeral in the copy contract. |
| loading | First frame | ✅ covered | Mount the programmatic root and render its content on the first drawable frame. All content is local. |
| empty | Minimized or zero-sized drawable | ✅ covered | If either dimension reaches zero, retain the mounted root and suspend surface drawing and presentation. |
| populated | Restore or redraw | ✅ covered | On restore, arrange for the current client size and present the same root. An ordinary redraw keeps the same content and root identity. |
| error | Surface creation or presentation | ✅ covered | Return an operation-specific diagnostic with the cause. The sample reports it and exits cleanly as described in the copy contract. |
| lifecycle | Close and late events | ✅ covered | Closing releases that window. A late event or stale handle leaves any replacement or other live content unchanged. |

## Registry Safety

| Registry | Blocks used | Safety gate |
|---|---|---|
| None | None | Not applicable to this native Rust example |

## Checker Sign-Off

- [x] Dimension 1 Copywriting
- [x] Dimension 2 Visuals
- [x] Dimension 3 Color
- [x] Dimension 4 Typography
- [x] Dimension 5 Spacing
- [x] Dimension 6 Registry Safety
- [x] Dimension 7 Inventory Provenance

**Approved** by the phase UI checker on 2026-12-01.
