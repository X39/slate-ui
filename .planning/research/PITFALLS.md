# Pitfalls research

| Risk | Observable symptom | Planning response |
|---|---|---|
| Test host has its own control or dispatcher rules | A recorded click passes while production routing differs | Let native and test entry points share handlers after native event translation |
| A generated module embeds XML for the runtime parser | The supposedly compiled view still needs XML parsing on mount | Inspect generated output and exercise compiled construction without a runtime source input |
| Build and runtime paths diverge | A template, callback or binding behaves differently depending on how the view is loaded | Use one checked example and compare the recorded interaction, geometry and draw output |
| Tool dependencies pull in target graphics | Consumer generation or headless tests need a graphics setup | Check the no-default-features consumer configuration and keep host build tooling independent of graphics |
| Build is stale after editing markup | Incremental Cargo builds reuse obsolete visuals | Track markup inputs and verify that editing an input regenerates the module |
| Templates own activation or share live state | Nested layout blocks a button click, double-triggers a callback or one instance changes another | Keep activation in the control and assert per-instance gesture and presentation behavior |
| Wrong scope for template bindings | A template reads a view-model member when it should read from its owning control | Test the distinction between ordinary view bindings and template-owner references |
| Rejected runtime replacement disturbs the active tree | The old example stops responding after a bad edit | Validate before replacement and test that the previous view remains functional |

## Sources

- [Cargo change detection and build output](https://doc.rust-lang.org/cargo/reference/build-scripts.html)
- [WPF parts and states](https://learn.microsoft.com/en-us/dotnet/desktop/wpf/controls/creating-a-control-that-has-a-customizable-appearance)
