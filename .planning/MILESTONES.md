# Milestones

## v0.1 Working SXML example (Shipped: 2026-12-02)

**Phases completed:** 4 phases, 14 plans

**Key accomplishments:**
- Public Root→Panel→Zero components render exact landscape, portrait, and constrained rectangle streams through a feature-free recording renderer.
- A resumed-driven winit host retains one application root, redraws it only on demand, and rebuilds the Skia target correctly across non-square resize.
- Opaque generation handles and an explicit live→closing→vacant state machine isolate stale callers and asynchronous native teardown events.
- Operation-tagged terminal surface errors and zero-size suspension now preserve the mounted root across backend failures, resize, and restore.
- The accepted counter demonstrates an SXML-only view, built-in controls, an observable view model and an injected store. The retained-counter fixture exercises custom components and native lifecycle behavior.

All 15 requirements passed. See the [archived audit](milestones/v0.1-MILESTONE-AUDIT.md) for evidence and outstanding findings.

---
