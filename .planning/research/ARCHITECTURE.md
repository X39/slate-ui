# Architecture research

- **Test host.** The current application tests reach fake surfaces, recorded draw operations, replacement and wake processing. Extract a reusable test entry point that mounts and advances the same retained view logic the native host uses. Keep logical input coordinates and the transition from pending work to presentation observable. Start from `src/application.rs`, `src/application/replacement_tests.rs`, `src/application/work_counts.rs` and `src/window.rs`.
- **Generation.** `src/sxml/parser/syntax.rs` and `src/sxml/parser.rs` already separate portions of syntax handling and construction. Evaluate a shared validated representation carrying source locations. The runtime adapter uses it with the existing registry. The build adapter emits Rust construction calls. Keep runtime-dependent resolution available where the build cannot see registered consumer types or model members. Validate parity at the public mount boundary.
- **View model.** Derive member lookup at the existing `ViewModel::resolve` boundary in `src/mvvm.rs`. The current handwritten counter is a small behavioral oracle for member ownership, names, and kinds.
- **Templates.** `src/components/button.rs` currently implements pointer behavior and its visuals together. Keep the control responsible for activation and state. Have an instantiated template provide the nested layout and rendering subtree and read explicit properties or state from its owning control. Give each control its own template instance. Apply validation before swapping a mounted runtime view, using the existing replacement contract.
- **Integration.** Establish the headless harness first. Start generation with the existing SXML vocabulary, then run one styled document through both public paths as a final integration check.

## Sources

- [Avalonia XAML compilation](https://docs.avaloniaui.net/docs/xaml/compilation)
- [WPF customizable control contract](https://learn.microsoft.com/en-us/dotnet/desktop/wpf/controls/creating-a-control-that-has-a-customizable-appearance)
