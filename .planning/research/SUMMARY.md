# Project Research Summary

## Key Findings

**Stack.** Slate's recording renderer and fake surface provide a starting point for the headless host. Cargo can emit Rust into `OUT_DIR`, and a companion procedural-macro crate can implement the existing view-model trait. Slint demonstrates separate build-time and runtime entry points for the same markup language. [Cargo build scripts](https://doc.rust-lang.org/cargo/reference/build-scripts.html) · [Rust procedural macros](https://doc.rust-lang.org/reference/procedural-macros.html) · [Slint Rust documentation](https://docs.slint.dev/latest/docs/rust/slint/)

**Features.** WPF demonstrates replacing the complete control visual tree and reading properties from the control inside a template. Slate can target the same structural capability in a focused authoring model. The first example should exercise independent uses of a reusable button template and preserve normal command and cancellation semantics. [WPF styles and templates](https://learn.microsoft.com/en-us/dotnet/desktop/wpf/controls/styles-templates-overview)

**Architecture.** Share parsing and validation rules where possible, then use Rust construction output for compiled views and the registry for runtime loading. Reuse the retained runtime and headless interactions to validate the same example through both paths. This is a recommendation inferred from the current Slate code and the documented compilation patterns. [Avalonia XAML compilation](https://docs.avaloniaui.net/docs/xaml/compilation)

**Watch out for.** Build-time generation and runtime loading each have different information available. Report file locations for errors detectable at build time and preserve mount diagnostics for members or types resolved later. Keep state, pointer handling, and command dispatch with the control while a template owns its presentation.

## Implications for Roadmap

1. Establish the public headless test entry point and counter coverage.
2. Add the derive and prove it with the existing counter.
3. Produce an SXML-generated Rust view and use the headless harness to compare it with the runtime-loaded view.
4. Compose and reuse a complete button template, then verify the styled counter in both modes.

Phase planning should decide the precise SXML syntax, the boundary for application-defined types, and the smallest supported template contract. The milestone can demonstrate Rust construction without runtime XML parsing. Any speed claim requires measurement.

## Sources

- [Stack](STACK.md)
- [Features](FEATURES.md)
- [Architecture](ARCHITECTURE.md)
- [Pitfalls](PITFALLS.md)
