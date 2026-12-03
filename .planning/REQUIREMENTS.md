# Requirements — Slate UI v0.2

**Defined** 2026-12-02

**Core value** — A Rust developer can describe a view in SXML, bind it to testable Rust state, and understand what went wrong when the view cannot be built or updated.

## v0.2 Requirements

### Headless test framework

- [x] **TEST-01**: A consumer can mount a real SXML view and Rust view model in an ordinary Cargo test without opening a native window.
- [x] **TEST-02**: A test can send logical pointer input through the production handlers, advance pending work explicitly, and inspect rendered text, geometry, and frame counts.
- [x] **TEST-03**: Counter tests verify that a click increments once, a cancelled gesture does nothing, a model write updates the view, idle work produces no extra frames, and an invalid replacement leaves the current view usable.

### Code generation

- [x] **MVVM-05**: A derive generates the existing `ViewModel` member lookup for opted-in properties and commands. Invalid declarations produce actionable compiler diagnostics, and handwritten implementations remain supported.
- [x] **SXML-04**: A Cargo build can turn SXML into Rust construction code. Editing the SXML regenerates the module, and the compiled view mounts without reading or parsing XML at runtime.
- [x] **SXML-05**: The same SXML can be loaded explicitly at runtime as a virtual UI, with source-located errors for invalid markup.
- [x] **SXML-06**: The same styled counter produces equivalent rendered output, model updates, and command behavior through both paths.

### SXML styling

- [x] **STYLE-01**: An author can replace a control's full visual tree with nested SXML elements using the framework's rendering path. The milestone demonstrates this on `Button`.
- [x] **STYLE-02**: The same template can be reused across control instances and can read each owning control's content and interaction state.
- [x] **STYLE-03**: A templated button retains its click, cancellation, and command behavior.

## Future Requirements

- File watching and automatic hot reload. v0.2 covers explicit runtime loading and replacement.

## Traceability

| Requirement | Phase | Status |
|-------------|-------|--------|
| TEST-01 | Phase 5 | Complete |
| TEST-02 | Phase 5 | Complete |
| TEST-03 | Phase 5 | Complete |
| MVVM-05 | Phase 6 | Complete |
| SXML-04 | Phase 7 | Complete |
| SXML-05 | Phase 7 | Complete |
| SXML-06 | Phase 8 | Complete |
| STYLE-01 | Phase 8 | Complete |
| STYLE-02 | Phase 8 | Complete |
| STYLE-03 | Phase 8 | Complete |

All 10 requirements map to one phase each.
