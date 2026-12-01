---
last_mapped_commit: 66561293781f0af24fea5203650ea4d5b7f68563
last_mapped_at: 2026-12-01
---
# Coding Conventions

## Rust extension points

- The crate root in `src/main.rs` declares private modules. Module files such as `src/data.rs` and `src/components.rs` re-export selected types. Cargo currently builds a binary, so external application authors cannot yet import these traits from a public library target.
- `src/abstraction.rs` defines `Component` for measure, arrange and render, `Visual` for a drawable primitive, and `Renderer` for backend drawing operations. Components and visuals draw through `&mut dyn Renderer`. `ScrollBar` measures through a shared reference and stores geometry during mutable arrange for later use during render.
- Registration pairs a Rust type with an SXML name. `AppBuilder::register::<T>()` calls `T::register` through `ContextRegisterable`. In `src/sxml/parser.rs`, `SlateContext::register_component` stores a boxed factory under a namespace/name pair. The static factory has a `Self: Sized` bound while the stored value is a `Box<dyn Component>`. The lookup and construction path is unfinished.
- Component text and children currently use a capability query followed by a fallible setter. Even leaf implementations must supply both methods for each capability. `src/components/scrollbar.rs` has placeholders for them, a concrete example to exercise when designing the public trait contract.

## SXML authoring

`src/samples/MyComponent.sxml` pairs a `TextBlock` property binding with a `Button` callback. Its Rust companion contains commented sketches of `#[component]`, `#[property]` and `#[callback]`. The checked-in files document intended usage. They have no macro implementation or runtime binding path.

The component sample and the `ScrollBar` registration use `http://slate-ui.dev/schema`. The window sample uses `http://www.slate-ui.dev/schema`, declares a `local` prefix while using unprefixed `MyComponent`, and sketches a typed integer literal. The namespace and literal spellings are unresolved. Both sample views use XML declarations and self-closing controls, which the current parser respectively rejects and skips.

## Error handling and tests

`src/application.rs` and `src/renderers/skia/renderer.rs` define error enums implementing `Display` and `std::error::Error`. Some calls return boxed errors, while the SXML parser and frame presentation still contain explicit panics or unchecked results. New fallible authoring paths can be exercised with malformed documents, unsupported children and unknown members. Existing unit tests are inline in `src/color.rs` under `#[cfg(test)]`.
