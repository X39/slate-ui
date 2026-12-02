# Roadmap: Slate UI

## v0.1 — Working SXML example

An application author first mounts a Rust component using the library's public traits. The same example then loads its view from SXML and binds it to a counter. The final phase verifies that a new user can run the example, trace a button press to the Rust state change, and diagnose errors.

## Phases

- [x] **Phase 1: Retained Component Host** - Mount and retain a programmatic component tree through public layout and rendering contracts in a resilient desktop window. (completed 2026-12-01)
- [x] **Phase 2: Static SXML View** - Load the sample's static component tree from validated SXML with actionable, non-destructive errors. (completed 2026-12-01)
- [x] **Phase 3: Bound Counter Interaction** - Bind typed Rust state and a command to the SXML counter without reparsing or remounting the view. (completed 2026-12-02)
- [x] **Phase 4: Consumer Example and Reliability** - Prove an external crate can follow the documented path and recover from supported failures without unwinding. (completed 2026-12-02)

## Phase Details

### Phase 1: Retained Component Host
**Goal**: As a Rust application author, I want to mount and retain a component I own through Slate UI's public traits, so that I can test it headlessly and render it safely in a real desktop window.
**Mode:** mvp
**Depends on**: Nothing
**Requirements**: API-01, API-02, WIN-01, WIN-02, WIN-03
**Success Criteria** (what must be TRUE):
  1. An example target outside the library implements a component using only the public traits it needs. Its headless test verifies measure, arrange, nested draw order, and rendered primitives through a recording renderer.
  2. A desktop application can mount its programmatic root, see it on the Skia surface, and keep the same root across redraws and a non-square resize.
  3. Closing a window or delivering a late event cannot corrupt live content, and a stale public handle cannot address a replacement window that reuses its slot.
  4. A recoverable surface creation or presentation failure identifies the failed operation and leaves the caller in a documented state.
  5. Minimizing to zero drawable size and restoring has defined behavior and returns the sample to a usable rendered state.
**Plans:** 4/4 plans complete

Plans:
**Wave 1**
- [x] 01-01-PLAN.md — Establish the public component contract and exact recording-renderer proof.

**Wave 2** *(blocked on Wave 1 completion)*
- [x] 01-02-PLAN.md — Mount and resize the retained application root through the real redraw-driven host.

**Wave 3** *(blocked on Wave 2 completion)*
- [x] 01-03-PLAN.md — Enforce generation-safe window lifecycle and harmless late events.

**Wave 4** *(blocked on Wave 3 completion)*
- [x] 01-04-PLAN.md — Define terminal surface failures, zero-size restore, and real-window verification.
**UI hint**: yes

### Phase 2: Static SXML View
**Goal**: As a Rust application developer, I want to express the sample’s static component tree in SXML, including an application-defined Rust component, so that I can safely replace the displayed view.
**Mode:** mvp
**Depends on**: Phase 1
**Requirements**: SXML-01, SXML-02, SXML-03
**Success Criteria** (what must be TRUE):
  1. A document with an XML declaration, declared namespace, container, nested elements, self-closing elements, and literal attributes loads and displays its text in document order.
  2. SXML can resolve a registered application-defined Rust component by namespace and local name and mount it within the visible sample.
  3. Malformed XML, unknown elements or attributes, and invalid property values return diagnostics that identify the source location and offending construct.
  4. Loading a broken replacement leaves the previously mounted view visible and usable.
**Plans**: 4/4 plans complete
**UI hint**: yes

- [x] 02-01-PLAN.md — Mount the registered application numeral from a checked-in document.
- [x] 02-02-PLAN.md — Diagnose invalid XML, namespaces and typed properties at the source.
- [x] 02-03-PLAN.md — Render literal caption words with the approved geometry and overflow behavior.
- [x] 02-04-PLAN.md — Verify atomic replacement and the actual Windows desktop lifecycle.

### Phase 3: Bound Counter Interaction
**Goal**: As a Rust application author, I want to bind my SXML counter to typed Rust state and an increment command through public MVVM contracts, so that a click or model write updates the displayed value while the mounted view is retained.
**Mode:** mvp
**Depends on**: Phase 2
**Requirements**: MVVM-01, MVVM-02, MVVM-03, MVVM-04, PERF-01
**Success Criteria** (what must be TRUE):
  1. A view-model author can expose and exercise the typed counter property and increment command in a plain Rust unit test with no UI or backend handles.
  2. The SXML text shows the initial property value and reflects a later model-originated change without application code setting label text or remounting the view.
  3. One button activation invokes the bound command exactly once, and the resulting property change updates the visible text through the same binding.
  4. A missing property, missing command, or incompatible binding produces a diagnostic that names both the member and target in the view.
  5. A repeatable check shows that idle time starts no frames and a property change updates the retained view without reparsing the document or rebuilding its root, while recording the resulting layout or draw counts.
**Plans**: 5/5 plans complete
**UI hint**: yes

- [x] 03-01-PLAN.md — Paint an observed SXML property through the retained host and exercise the public counter model.
- [x] 03-02-PLAN.md — Preserve active bindings on rejection and detach retired observations across the window lifecycle.
- [x] 03-03-PLAN.md — Mount the bound default counter with its responsive layout, button and located diagnostics.
- [x] 03-04-PLAN.md — Route real desktop input and cancel stale gestures.
- [x] 03-05-PLAN.md — Measure idle and update work and verify the actual Windows counter.

### Phase 4: Consumer Example and Reliability
**Goal**: As a Rust developer, I want to run the counter from outside the library and trace its public API calls, so that I can build on the example and diagnose recoverable failures.
**Mode:** mvp
**Depends on**: Phase 3
**Requirements**: USE-01, REL-01
**Success Criteria** (what must be TRUE):
  1. The finished counter runs from the documented example command using the same public component API exercised in Phase 1.
  2. A developer can follow the repository instructions from the existing checkout, run the counter, and trace the SXML declaration, public trait implementation, command, and changing Rust value.
  3. Regression checks cover invalid documents, binding failures, unavailable surfaces, and stale window state on the supported example path, with recoverable cases returning documented outcomes without unwinding.
  4. Any remaining reachable panic assumption on the supported path is recorded with its boundary and reason so a consumer can distinguish it from a recoverable failure.
**Plans**: 1/1 plans complete
**UI hint**: yes

Plans:
**Wave 1**
- [x] 04-01-PLAN.md — Document and reverify the existing consumer counter and its supported reliability contract.

## Progress

| Phase | Plans Complete | Status | Completed |
|-------|----------------|--------|-----------|
| 1. Retained Component Host | 4/4 | Complete    | 2026-12-01 |
| 2. Static SXML View | 4/4 | Complete    | 2026-12-01 |
| 3. Bound Counter Interaction | 5/5 | Complete    | 2026-12-02 |
| 4. Consumer Example and Reliability | 1/1 | Complete    | 2026-12-02 |
