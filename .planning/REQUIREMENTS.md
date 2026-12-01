# Requirements: Slate UI

**Milestone:** Working SXML example backed by public Rust traits

## v1 Requirements

### Public Rust API

- [x] **API-01**: An application target outside the library builds against its public API and mounts a component it implements itself, using only the traits needed for that component.
- [x] **API-02**: A component author can verify measure, arrange and draw order for nested content with a recording renderer in a test that opens no native window.

### Windows and rendering

- [ ] **WIN-01**: A desktop application can mount its own root and see that content on the Skia surface. The root survives redraw and lays out correctly after a non-square resize.
- [x] **WIN-02**: Closing a window, receiving a late event, or reusing its slot leaves other live content intact. A stale public handle cannot address the replacement window.
- [ ] **WIN-03**: An application receives a diagnosable outcome for recoverable surface creation or presentation failures. Minimizing to zero drawable size and restoring the example has defined behavior.

### Declarative views

- [ ] **SXML-01**: A developer can load a document with an XML declaration, a declared namespace, a container, and nested or self-closing elements with literal attributes. The mounted text appears in document order.
- [ ] **SXML-02**: A developer can reference a registered, application-defined Rust component by its namespace and local name from SXML.
- [ ] **SXML-03**: Malformed XML, unknown elements or attributes, and invalid property values return errors identifying the source location and offending construct. Loading a broken replacement leaves the previously mounted view usable.

### Model–view–view model

- [ ] **MVVM-01**: A view-model author exposes a typed observable property and a command through public Rust contracts and can exercise both in a unit test with no UI or backend handles.
- [ ] **MVVM-02**: SXML displays the initial bound property value and reflects a subsequent model-originated change without the application setting label text or remounting the view.
- [ ] **MVVM-03**: One activation of the SXML button invokes its bound view-model command once. The resulting property change updates the visible text through the same binding.
- [ ] **MVVM-04**: A missing property, missing command or incompatible binding produces a diagnostic that names the member and target in the view.

### First-use experience and reliability

- [ ] **USE-01**: A developer can follow the repository's example instructions from the existing checkout, run the counter, and trace the SXML, public trait implementation and changing Rust value.
- [ ] **REL-01**: Regression tests exercise invalid documents, binding failures, unavailable surfaces and stale window state on the supported path. Recoverable cases return the documented outcome without unwinding. Any remaining reachable panic assumption on that path has a recorded reason.
- [ ] **PERF-01**: A repeatable check records layout or draw counts for the mounted example at idle and after a property change. Idling alone starts no new frames. A change updates the view without reparsing the document or rebuilding its root.

## Later Milestones

Consider two-way binding when an editable control needs it. A two-window sample can expand the window lifecycle tests into independent focus, input and view-model demonstrations. Further candidates include derive macros for repetitive trait implementations and the README's clipping, ordered primitives and overlay hooks.

## Out of Scope

This milestone demonstrates the counter on the existing desktop backend. A broader controls catalog, general expression language, backend comparison and throughput targets need separate use cases.

## Traceability

Phase ownership is recorded here and in [the roadmap](ROADMAP.md).

| Requirement | Phase | Status |
|---|---|---|
| API-01 | Phase 1 | Complete |
| API-02 | Phase 1 | Complete |
| WIN-01 | Phase 1 | Native visual check pending |
| WIN-02 | Phase 1 | Complete |
| WIN-03 | Phase 1 | Native visual check pending |
| SXML-01 | Phase 2 | Pending |
| SXML-02 | Phase 2 | Pending |
| SXML-03 | Phase 2 | Pending |
| MVVM-01 | Phase 3 | Pending |
| MVVM-02 | Phase 3 | Pending |
| MVVM-03 | Phase 3 | Pending |
| MVVM-04 | Phase 3 | Pending |
| USE-01 | Phase 4 | Pending |
| REL-01 | Phase 4 | Pending |
| PERF-01 | Phase 3 | Pending |

*Defined 2026-12-01.*
