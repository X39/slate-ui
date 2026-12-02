# Phase 1 — Retained Component Host
Gathered 2026-12-01

<domain>
Mount an application-owned component in a single desktop window and test its layout and drawing headlessly.
</domain>

<decisions>
### Public component contract
- **D-01:** The container measures, arranges and draws its own children. It can paint its background before its children and a border afterward. — **Reversibility:** costly — moving traversal into the host changes the implementation contract for external containers.

### Decided autonomously
- Use a recording renderer to observe nested draw order and primitive output.
- Exercise non-square dimensions to detect swapped layout axes.
</decisions>

<code_context>
Component currently combines layout, drawing, construction, text and child mutation. AppWindow renders hard-coded scrollbars. The native backend is winit with Skia/OpenGL.
</code_context>

<specifics>
Mount the external example's own root. Preserve it across redraw, resize and zero-size suspension.
</specifics>

<deferred>
SXML construction and MVVM belong to subsequent phases.
</deferred>
