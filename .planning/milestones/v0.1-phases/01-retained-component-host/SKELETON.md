# Walking Skeleton — Slate UI

**Phase:** 1
**Generated:** 2026-12-01

## Capability Proven End-to-End

> A Rust application author can implement a retained component through Slate UI's public traits, verify it with a recording renderer, and mount the same application-owned root in a real Windows window.

## Architectural Decisions

| Decision | Choice | Rationale |
|---|---|---|
| Framework | Rust library plus Cargo example, hosted by winit 0.30 | The example must compile across the package's public API boundary while reusing the existing desktop lifecycle. |
| Rendering | Public logical-geometry `Component`/`Renderer` capabilities with recording and Skia implementations | The same arranged component tree must support deterministic headless assertions and visible native output. |
| Retained state | One application-owned root per generation-checked window slot | Redraw, non-square resize, zero-size suspension, and restore must preserve root identity. |
| Backend | Existing Skia/OpenGL surface behind a fallible `RenderSurface` seam | The milestone keeps its current backend while exposing operation-specific create, resize, and present failures. |
| Data and auth | No persistence or authentication in this desktop component-host slice | Phase 1 owns retained UI state only; adding unrelated storage or identity would introduce requirements absent from the approved roadmap. |
| Distribution target | Local Cargo example in the existing checkout | `cargo run --locked --example retained_counter` exercises the supported native path without another repository copy. |
| Directory layout | Public contracts under `src/`; application-owned sample under `examples/retained_counter.rs` | Library and consumer responsibilities remain visibly separate while sharing one source of truth for the sample components. |

## Stack Touched in Phase 1

- [ ] Cargo package exposes a library target and an example target while preserving the existing binary/backend build.
- [ ] Public component, renderer, surface, geometry, color, host, and error contracts compile across the library boundary.
- [ ] Winit lifecycle routes resumed, resize, redraw, close, and destroy events through generation-checked slots.
- [ ] The application-owned root/panel/zero tree draws through both the recording renderer and Skia.
- [ ] The visible example supports native resize, minimize, restore, and close; in-window activation remains assigned to Phase 3.
- [ ] The local full-stack command is `cargo run --locked --example retained_counter`.

## Out of Scope (Deferred to Later Slices)

- SXML construction and replacement belong to Phase 2.
- Observable properties, commands, and button activation belong to Phase 3.
- Consumer walkthrough and milestone-wide reliability documentation belong to Phase 4.

## Subsequent Slice Plan

Each later phase adds one vertical slice on top of this skeleton without changing the container-owned traversal contract:

- Phase 2: Load and safely replace the retained tree from validated SXML.
- Phase 3: Bind typed Rust state and one command without remounting the root.
- Phase 4: Verify the external-consumer path and documented recovery outcomes end to end.
