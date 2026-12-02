---
phase: "02"
slug: static-sxml-view
status: approved
shadcn_initialized: false
preset: none
created: "2026-12-01"
---

# Phase 2 — Static SXML View

The sample opens a native window titled “Slate UI counter”. A caption reading “Counter value” sits above the familiar outlined zero. Two sibling text elements supply the words in reading order. An application-defined Rust component supplies the zero. Together these give the developer visible evidence of both literal text rendering and component registration.

## Design System

| Property | Contract |
|---|---|
| Tool | none |
| Preset | None |
| Component library | Slate UI public Rust component traits, application-owned numeral and retained native host |
| Icon library | Windows supplies its native title-bar controls |
| Font | Segoe UI for the caption inside the panel, system sans-serif fallback. Windows supplies the title-bar font. |

Phase 1 supplies the window, panel, numeral geometry, spacing, palette and type scale. The caption wording, placement and typeface are Phase 2 sample defaults. SXML-01 through SXML-03 and the Phase 2 context supply the document-order, namespace and recovery contracts.

## Spacing Scale

| Token | Logical px | Application |
|---|---:|---|
| xs | 4 | Panel outline and gap between caption words |
| sm | 8 | Numeral stroke and minimum clearance between caption and numeral |
| md | 16 | Top inset for the caption line, measured from the outer panel edge |
| lg | 24 | Preferred minimum viewport margin on each side |
| xl | 32 | Reserved Phase 1 spacing |
| 2xl | 48 | Preferred numeral width |
| 3xl | 64 | Preferred numeral height |

Use the Phase 1 centered panel. Its extent on each axis is the available logical extent minus 48, clamped to 0–320 horizontally and 0–160 vertically. At 480 × 320 the panel starts at (80, 80) and measures 320 × 160. At 320 × 480 it starts at (24, 160) and measures 272 × 160. Center the 48 × 64 zero on the panel in both cases. Retain its four strokes, open center and proportional shrink behavior.

Place the caption line at the specified top inset. Center the complete line horizontally using measured word widths, the 4 px gap and a common baseline. Paint the background, panel fill, caption words in SXML order, numeral, then the panel outline. Convert logical units to drawable coordinates once. Keep the existing Phase 1 reference pixels for the panel and numeral.

## Typography

| Role | Logical px | Weight | Line height | Use |
|---|---:|---:|---:|---|
| Label | 14 | 600 | 1.2 | Both caption words |
| Body | 16 | 400 | 1.5 | Reserved Phase 1 body style |
| Heading | 24 | 600 | 1.2 | Reserved Phase 1 heading style |

## Color

| Role | Value | Use |
|---|---|---|
| Dominant (60%) | `#FFFFFF` | Window client background |
| Secondary (30%) | `#D3D3D3` | Counter panel fill and open center of numeral |
| Accent (10%) | `#263B50` | Caption glyphs, numeral strokes and panel outline only |
| Destructive | Native theme | Standard window close control |

These percentages express visual emphasis at the reference size. The caption and open numeral remain readable by shape and contrast.

## Copywriting Contract

| Element | Copy or behavior |
|---|---|
| Window title | “Slate UI counter” |
| Caption | The first literal attribute supplies “Counter”. The next supplies “value”. Show both on one line as “Counter value”. |
| Sample value | Static outlined “0” |
| Primary action | The native window controls support resize, minimize, restore and close. The client content is read-only. |
| Empty and loading states | Mount the complete local document for the first drawable frame. Suspend drawing when either drawable dimension is zero. |
| Initial document error | Report the source name, line, column, offending construct and reason through the caller’s diagnostic channel. For example, “counter.sxml at line 3, column 5 — unknown element 'Lable'. Check the element name and its namespace.” The example exits with failure if it has no view to mount. |
| Rejected replacement | Report the same diagnostic to the caller. A sample diagnostic can append “The current counter is still displayed.” Keep the previous frame visible. |
| Surface failure | Preserve the Phase 1 create, resize or present operation and backend cause in the caller’s diagnostic. |
| Destructive confirmation | Native Close exits immediately. The sample holds no unsaved data. |

For the rejected `http://www.slate-ui.dev/schema` spelling, identify the offending namespace and the location of the element using it. Point the developer to `http://slate-ui.dev/schema`. For an invalid literal, identify the attribute, value and expected form.

## UI Considerations

Applicable state considerations resolved — 8 covered, 0 backstop, 0 unresolved.

| Category | Element | Status | Resolution |
|---|---|---|---|
| populated | Document content | ✅ covered | A complete document displays its two literal strings in order and the registered numeral in the same frame at both reference sizes. |
| loading | Launch or valid replacement | ✅ covered | Construct and validate the document before handing its root to the host. A valid replacement displays as a complete tree. |
| partial | Rejected replacement | ✅ covered | If a later child fails validation, retain the mounted root and all its content. A subsequent redraw or resize still displays the original view. |
| error | SXML source | ✅ covered | Report malformed XML, unknown namespace, element or attribute, and invalid property values using the diagnostic contract above. |
| long-text | Literal caption | ✅ covered | Keep one line and fit the longest leading text that fits the panel interior with at least 8 logical px of side clearance. Omit trailing glyphs, including further words once space runs out. |
| overflow | Short or narrow panel | ✅ covered | Center the visible caption within the available width. Omit it when its line box would enter the 8 px clearance above the numeral. The zero and outline retain the Phase 1 scaling rules. |
| empty | Zero-size drawable | ✅ covered | Retain the mounted view and suspend presentation. |
| populated | Restore or uncover | ✅ covered | Render the same two words and numeral when the drawable returns, using the current client dimensions. |

### Verification

Use the existing Windows end-to-end harness against the actual retained counter executable. Check the visible caption at landscape and portrait sizes and after uncover and restore. Verify the two words and their order using distinguishable glyph evidence, for example word-specific reference masks tolerant of antialiasing. Preserve the existing outline, fill and numeral probes. A check for any ink in the caption area alone cannot distinguish swapped words.

Use a recording renderer to assert the two exact literal values and positions in document order. Vary or swap them in a fixture to verify that source content drives rendering. Exercise the registered application component in the mounted sample. Reject a replacement after a valid first child, then verify the prior content survives a redraw and resize. The failure path can be driven by the harness or host tests without adding an in-window command.

## Registry Safety

| Registry | Blocks used | Safety gate |
|---|---|---|
| None | None | Native Rust sample with locally registered components |

## Checker Sign-Off

- [x] Dimension 1 Copywriting
- [x] Dimension 2 Visuals
- [x] Dimension 3 Color
- [x] Dimension 4 Typography
- [x] Dimension 5 Spacing
- [x] Dimension 6 Registry Safety
- [x] Dimension 7 Inventory Provenance

The UI checker approved all seven dimensions. The user approved the visible-element inventory and requested implementation.
