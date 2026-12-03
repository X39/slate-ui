# Phase 6 — View-Model Derive

Gathered 2026-12-02. Ready for planning.

<domain>
## Phase boundary

Deliver MVVM-05. A Rust consumer can derive the existing `ViewModel::resolve` lookup for opted-in properties and commands. The retained SXML counter uses the derive and passes its existing graphics-free binding and interaction checks. Invalid declarations receive actionable compiler diagnostics, and at least one handwritten model continues to work through the same SXML contract. Phase 6 also moves command invocation behind a public trait so the derive can expose user-defined commands.
</domain>

<decisions>
## Field annotations

- **D-01:** Use `#[derive(ViewModel)]` with `#[view_model(property)]` or `#[view_model(command)]` to opt in and state the field's role. Unmarked fields stay private to the Rust model's SXML lookup regardless of Rust visibility. Marked fields may have any Rust visibility.
- **D-02:** Support named-field and unit structs. A supported struct with zero marked fields resolves every name to `None`. Tuple structs are outside the first release.

## Names exposed to SXML

- **D-03:** Default to the Rust field name with its casing and underscores preserved. Allow an exact override with `name = "…"` on either field annotation. Match exposed names case-sensitively as the existing counter does.
- **D-04:** Accept explicit names that the existing SXML member expression can pass to `resolve` as one token. Reject empty names, whitespace, and braces at compile time. Property and command names share one lookup namespace because `resolve` receives only the name. Report duplicate exposed names at compile time.

## Property and command types

- **D-05:** Support `Observable<T>` and custom implementations of `DisplayProperty`. A directly stored custom property can be cloned when the clone shares the state the view observes. An `Rc`-wrapped property can share the original instance without requiring `Clone` on the inner type.
- **D-06:** Support generic view models when their exposed fields meet the required bounds. Unexposed state remains outside the generated member lookup.
- **D-07:** Replace the concrete `Command` wrapper with a public, object-safe `Command` trait. Phase 6 needs parameterless invocation through `invoke(&self)`. Compatible `Fn()` closures implement the trait automatically, and consumers can implement it on named types. The resolved command must remain usable by the button through an owned handle. Migrate Rust callers of `Command::new` and update how handwritten models construct command members. Keep `ViewModel::resolve`, SXML `{Callback name}`, and counter click and cancellation behavior.

## Cargo and documentation

- **D-08:** Add an explicit, non-default `derive` feature that works with graphics disabled. Re-export the derive from `slate-ui` alongside the `ViewModel` trait. The runtime crate remains usable for handwritten models with `derive` disabled.
- **D-09:** Find the runtime crate automatically when a consumer renames the `slate-ui` Cargo dependency. Consumers can use their chosen crate name without an extra annotation.
- **D-10:** Lead the guide with the derived counter as the standard authoring example. Show how to enable the feature and link to a working handwritten model. Update the example and test commands to enable the features each target needs.

## Delegated implementation choices

- The user delegated the default name for a raw Rust identifier. Strip the Rust `r#` escape so a field such as `r#type` resolves as `type`.
- Planning can choose how to store and convert owned command handles, enforce field bounds, and locate the runtime crate. These choices must preserve shared state and the agreed consumer API.
</decisions>

<canonical_refs>
## Canonical references

Read these before planning or implementing.

- `AGENTS.md` — Unattended verification uses Rust tests and a recording renderer. Native Windows tests require an agreed live run.
- `.planning/ROADMAP.md` and `.planning/REQUIREMENTS.md` — Phase 6 scope, MVVM-05, and the headless counter acceptance baseline.
- `.planning/PROJECT.md` — Consumer ergonomics, diagnostics, and independence from native and renderer handles.
- `.planning/phases/05-headless-ui-test-framework/05-CONTEXT.md` — Retained headless fixture, input routing, explicit frame advances, and render assertions.
- `.planning/milestones/v0.1-phases/03-bound-counter-interaction/03-CONTEXT.md` — Typed observables, retained bindings, and subscription lifetime.
- `src/mvvm.rs` and `src/lib.rs` — Public MVVM types, lookup contract, and re-exports.
- `src/sxml/parser.rs`, `src/sxml/parser/tests.rs`, and `src/components/button.rs` — Member grammar, binding diagnostics, and command activation.
- `examples/retained_counter/model.rs`, `examples/retained_counter/bound_counter.sxml`, and `tests/headless_counter.rs` — Derived counter migration target and acceptance suite.
- `examples/counter/view_model.rs` and `src/application/binding_tests.rs` — Handwritten lookup examples and command dispatch coverage.
- `Cargo.toml`, `.github/workflows/rust.yml`, and `ReadMe.md` — Features, graphics-free CI, and consumer instructions.
- [Microsoft's ICommand interface](https://learn.microsoft.com/en-us/dotnet/api/system.windows.input.icommand) — Reference for deferred command capabilities.
</canonical_refs>

<code_context>
## Existing code

- `ViewModel::resolve(&self, name: &str) -> Option<Member>` is the integration point for both authoring paths. The SXML parser forwards a name token verbatim and then checks the member kind against `Binding` or `Callback`.
- `Observable<T>` already shares its value and listeners across clones. Its `DisplayProperty` implementation is the baseline for preserving observations after resolution. Mounted bindings retain the resolved property and own their subscriptions.
- The concrete `Command` currently wraps an `Rc<dyn Fn()>`. SXML resolves an owned command, and `Button` retains it for activation. Existing `Command::new` callers include examples, tests, and the guide.
- `tests/headless_counter.rs` imports the retained counter's model and uses the real SXML through the graphics-free fixture. Reuse its checks for click, cancellation, external writes, idle frames, and rejected replacement recovery. Keep a graphics-free build that exercises the runtime without the macro feature.
</code_context>

<specifics>
## Example

A field named `count` annotated as `#[view_model(property, name = "value")]` still resolves from `{Binding value}`. A field named `increment` annotated as `#[view_model(command)]` resolves from `{Callback increment}`. The actual counter can keep its existing Rust field names and SXML.
</specifics>

<deferred>
## Deferred ideas

- Use `ICommand` as a capability reference for command parameters, querying whether a command can execute, and notifying controls when command availability changes.
</deferred>
