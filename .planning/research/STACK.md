# Stack research

## Headless tests

Slate already has a fake surface and recording renderer in `src/application.rs`. Reuse the production window lifecycle, pointer routing and binding callbacks from `src/window.rs`. Run consumer tests through Cargo with graphics features disabled. Keep the existing winit/Skia host for native presentation.

## Generation

Use a companion Rust procedural-macro crate to emit the existing `ViewModel` implementation from opted-in members. The Rust Reference requires a separate proc-macro crate and describes source spans and diagnostics. Keep macro output compatible with handwritten implementations and keep renderer dependencies out of the macro.

Cargo build scripts can generate a Rust module in `OUT_DIR` before compiling the application. Track markup inputs through Cargo change detection. Slint provides a working example of generated Rust via Cargo and a separate runtime loader for the same markup language. For Slate, keep the SXML tool independent of window creation and target graphics libraries. Choose packaging and the token-emission library during phase planning.

## Sources

- [Rust procedural macros](https://doc.rust-lang.org/reference/procedural-macros.html)
- [Cargo build scripts](https://doc.rust-lang.org/cargo/reference/build-scripts.html)
- [Slint build integration](https://docs.slint.dev/latest/docs/rust/slint_build/)
- [Slint runtime interpreter](https://docs.slint.dev/latest/docs/rust/slint_interpreter/)
