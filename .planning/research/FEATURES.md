# Feature research

| Area | Foundation | Evidence on the counter |
|---|---|---|
| Headless test framework | Mount a real view and model from a consumer test, dispatch logical input, advance pending work explicitly and inspect draw output | Click, cancelled gesture, external model write, idle frame counts, and rejected replacement |
| View-model derive | Explicitly expose observable properties and commands through the existing trait, with compiler diagnostics for invalid annotations | The derived counter interacts with SXML and still runs as ordinary Rust |
| Two SXML paths | Load markup at runtime or emit Rust construction code during Cargo build. Carry known source locations into diagnostics | The same view exhibits equivalent rendering, binding and command behavior in both paths |
| Control templates | Author a complete, reusable nested SXML visual tree for a control. Allow the tree to read the control's content and interaction state | Apply one template to independent button instances and verify their rendering and command behavior |

For a useful WPF comparison, full control templates replace the visual structure and can read properties of the templated control. Slate can use a small explicit contract for its first control and evaluate the authoring syntax with the counter. Template application, template property access, and state-driven presentation are distinct capabilities.

## Candidates for later scope

Automatic file watching and hot reload, typed compilation of every view-model member reference, global theme cascading, animation, and broad built-in control coverage can be evaluated after the first complete styled example. Runtime loading already supports an explicit replacement path.

## Sources

- [WPF styles and templates](https://learn.microsoft.com/en-us/dotnet/desktop/wpf/controls/styles-templates-overview)
- [WPF customizable controls](https://learn.microsoft.com/en-us/dotnet/desktop/wpf/controls/creating-a-control-that-has-a-customizable-appearance)
- [Avalonia XAML compilation](https://docs.avaloniaui.net/docs/xaml/compilation)
