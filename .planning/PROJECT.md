# Slate UI

## What This Is

Slate UI is a pre-alpha desktop UI framework for Rust application and component authors. Its intended authoring model pairs an SXML view with an ordinary Rust view model. Public traits give authors the same extension points that built-in controls use. The Cargo package builds a library and a native example that consumes its public API.

## Core Value

A Rust developer can describe a view in SXML, bind it to testable Rust state, and understand what went wrong when the view cannot be built or updated.

## First Milestone

**A working SXML example backed by public Rust traits.** Launch an example as a consumer of the library, see the initial counter value, activate a button, and see the updated value. The same view model and command run in a plain Rust test. The developer can introduce a typo in a binding, find it from the diagnostic, correct it and run again.

The sample's `TextBlock`, `Button`, `{Binding my_property}` and `{Callback on_button_clicked}` give us a concrete starting vocabulary. The view owns the controls and presentation. The view model owns the value and the operation that changes it. Binding connects the two, including changes initiated by the model.

## Requirements

### Validated in v0.2

- [x] A reusable SXML template replaces the button's full visual tree and reads its owning button's label and pressed state. Compiled and runtime counters produce equal headless frames and command behavior. See [Phase 8 verification](phases/08-sxml-control-templates/08-VERIFICATION.md).
- [x] Cargo generates Rust from the retained counter's SXML. The compiled and runtime counters produce equal headless frames and behavior, and malformed runtime replacement preserves the mounted view. See [Phase 7 verification](phases/07-compiled-and-runtime-sxml/07-VERIFICATION.md).
- [x] Rust authors can derive lookup for opted-in SXML properties and commands, including with a renamed Cargo dependency. The real retained counter uses the derive, and the handwritten counter works with derive disabled. See [Phase 6 verification](phases/06-view-model-derive/06-VERIFICATION.md).
- [x] A Rust consumer can mount and drive the real retained SXML counter with graphics disabled, inspect recorded frames, and verify recovery from a rejected replacement. See [Phase 5 verification](phases/05-headless-ui-test-framework/05-VERIFICATION.md).

### Validated baseline

- [x] Cargo builds a desktop binary with a default Skia/OpenGL backend. The existing six color tests pass. See [testing](codebase/TESTING.md) for what they exercise.
- [x] The prototype has Rust contracts for layout, drawing, surfaces and type registration. `ScrollBar` measures and arranges its state, then draws rectangle visuals through a renderer. See [architecture](codebase/ARCHITECTURE.md).

- [x] An application can load, validate, lay out and display a static SXML view. The Windows desktop tests verify literal text in document order, a registered Rust numeral and same-window recovery after a rejected replacement. See [Phase 2 verification](milestones/v0.1-phases/02-static-sxml-view/02-VERIFICATION.md).

### Validated in v0.1

- [x] An external crate can register and compose a custom component through documented public traits.
- [x] A view can observe a typed property and invoke a command on a Rust view model.
- [x] Recoverable failures are visible to the caller. A settled view does bounded work when idle and after a property change.

The [requirements](milestones/v0.1-REQUIREMENTS.md) define the evidence for each outcome. The [roadmap](ROADMAP.md) assigns each one to a phase.

### Out of Scope for the First Milestone

- A complete widget library, two-way editing, styles and list virtualization. The example needs text, activation and a container.
- A second production graphics backend or a cross-platform release matrix. A recording renderer can exercise the trait boundary headlessly.
- A required macro language, a complete XAML dialect or a general-purpose expression evaluator. The first example establishes which conveniences authors actually need.

## Context

| Evidence | Implication |
|---|---|
| `src/main.rs`, `src/application.rs`, `src/window.rs` | One winit application owns the component registry and window slots. Window creation draws fixed scrollbars. Assigning the requested window content reaches a placeholder. |
| `src/abstraction.rs`, `src/components/scrollbar.rs`, `ReadMe.md` | Measure, arrange and render are recognizable contracts today. The README also proposes priority-ordered primitives and pre/post drawing hooks. Their value can be assessed with a concrete control that needs them. |
| `src/sxml/parser.rs`, `src/samples/` | Registry entries can be recorded. Element construction, self-closing controls, attributes, property observation and command dispatch all need work before the samples can run. |
| Renderer and visual-tree sketch | A component draws through a renderer with primitive operations. Containers appear to mediate child relationships. Specify traversal, ownership and draw order through observable behavior before choosing a separate visual tree, a flat list of references, or another storage layout. |
| Window and event sketch | One application context receives native events. Each window is intended to own its surface, content and local input state. The first milestone exercises that boundary in one visible window. A two-window showcase is a natural follow-up. |

## Constraints

- **Authoring ergonomics.** Favor small, implementable capability traits. Try a handwritten implementation from outside the crate before committing to a macro. Keep Skia, OS handles and renderer lifetimes out of view-model code.
- **Panic resistance.** Use Rust types to make invalid states harder to construct. Give callers actionable errors for bad documents, binding failures, stale handles and recoverable backend failures. Review reachable panic paths on the supported example path, including indexing, numeric conversions, placeholders and native callbacks. Record unavoidable backend assumptions at their boundary.
- **Performance.** Favor a clear MVVM API when tradeoffs arise. Retain the mounted view across updates, measure work on the example, and use that evidence before introducing caches or imposing frame-time targets.

## Key Decisions

| Decision | Basis | Status |
|---|---|---|
| Demonstrate SXML and public Rust traits together in the first milestone. | Selected explicitly by the project owner. | Confirmed |
| Give usability, MVVM and panic resistance priority while tracking rendering work. | Project owner's stated priorities. | Confirmed |
| Keep winit and Skia/OpenGL for the first visible example. | Both are wired into the prototype. Reusing them leaves the milestone focused on authoring. | Planning assumption |
| Start with one-way observable properties and a command. | Together they cover both directions of interaction in the sample. Two-way editing can be evaluated with an editable control. | Planning assumption |
| Make the view-model derive opt-in and generate lookup for explicitly marked fields. | Phase 6 verifies the retained counter, compiler diagnostics and the handwritten runtime independently. | Confirmed |
| Store resolved actions as `Rc<dyn Command>` and retain shared property state across observable clones. | Phase 6 verifies named commands, closures, shared subscriptions and handle identity. | Confirmed |
| Resolve the exact binding syntax, child storage and notification mechanism as the example takes shape. | The sketches and commented samples show several possible APIs. | Open |
| Share retained view behavior between the native window and the opt-in headless fixture. | Phase 5 verifies input and model updates through the real counter with graphics disabled. | Confirmed |
| Advance at most one frame per explicit headless test step. | Tests can inspect each frame and verify that idle advances produce zero frames. | Confirmed |

## Current Milestone: v0.2 Headless testing, code generation, and SXML styling

**Goal** — A Rust developer can test a retained SXML view headlessly, choose native Rust generation or runtime markup loading, and define the full visual structure of controls in SXML.

**Target features**

- Reusable headless Rust test framework for real SXML views and view models. Drive framework input and pending work deterministically. Inspect rendered text, geometry, and frame counts.
- Rust derive for exposed view-model properties and commands, plus a build-time SXML generator that emits Rust construction code. Runtime SXML loading remains available, with equivalent bindings, commands, and styling for the shared features.
- SXML control templates that replace the complete visual structure while retaining the control's behavior. Use XAML-style templating as a capability reference and aim for simpler authoring.

## Evolution

At each phase boundary, move verified capabilities into the baseline, link the evidence, and update any decision that changed. At milestone review, use experience implementing and consuming the example to choose the next controls and MVVM features.

*Updated 2026-12-03 after Phase 8.*
