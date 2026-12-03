# Phase 08 Technical Research

- `slate-ui-sxml/src/lib.rs` and `src/sxml/compiled.rs` already provide equivalent located events. Capture and instantiate template definitions inside `SlateContext` so both modes resolve them through the same component factories.
- `src/components/button.rs` owns the activation gesture, name recording and command handle. A visual subtree can participate in measure, arrange and render while Button continues to handle input.
- `src/components/stack_panel.rs` and `src/components/text_block.rs` supply existing layout and text. A centered Border expresses the sample's fill and conditional outline. A fresh template owner supplies the text and pressed flag to each visual instance.
- `tests/headless_counter.rs` already uses the public host and compares recorded frames. A two-button variant with a different fill distinguishes the template's rendering from the fallback.
