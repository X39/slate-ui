# Phase 06 — View-Model Derive Research

**Researched** 2026-12-02

**Domain** Rust derive macros, owned MVVM members, and graphics-free consumer validation

**Confidence** HIGH for the existing runtime and verified Rust ownership design, MEDIUM for the unimplemented macro and Cargo integration

<user_constraints>

## User Constraints

[VERIFIED: .planning/phases/06-view-model-derive/06-CONTEXT.md:12-37,74-76]

### Locked Decisions

<!-- DATA_T8wN3p2K_START -->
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
<!-- DATA_T8wN3p2K_END -->

### The Agent's Discretion

<!-- DATA_R4gP9m6C_START -->
- The user delegated the default name for a raw Rust identifier. Strip the Rust `r#` escape so a field such as `r#type` resolves as `type`.
- Planning can choose how to store and convert owned command handles, enforce field bounds, and locate the runtime crate. These choices must preserve shared state and the agreed consumer API.
<!-- DATA_R4gP9m6C_END -->

### Deferred Ideas (Out of Scope)

<!-- DATA_W9kL2s5D_START -->
- Use `ICommand` as a capability reference for command parameters, querying whether a command can execute, and notifying controls when command availability changes.
<!-- DATA_W9kL2s5D_END -->

</user_constraints>

## Project Constraints (from AGENTS.md)

- Use the existing checkout. Each new worktree or duplicate project directory requires explicit permission for that specific copy. Create a Podman machine, VM, or equivalent only on explicit instruction for that environment. [VERIFIED: AGENTS.md:3-5]
- On a GPG signing timeout, retry with `git commit --no-gpg-sign`. [VERIFIED: AGENTS.md:7]
- Use Rust tests and a recording renderer for unattended pointer, layout, and model verification. Agree on cases and timing before native desktop testing when specifically needed. Reuse native evidence across reviewers and phases. [VERIFIED: AGENTS.md:9-11]
- Exercise the public traits from an application target outside the library, keep the model independently testable, return actionable recoverable errors, and preserve the mounted view and measured idle/update behavior. [VERIFIED: AGENTS.md:16-20]
- Use the roadmap, archived requirements, project state, and codebase maps as navigation. State records `status: planning` and `stopped_at: Phase 6 context gathered`. The phase uses the current source, workflow, and Phase 5 tests for the executable baseline. [VERIFIED: AGENTS.md:25-30] [VERIFIED: .planning/STATE.md:2-11]

<phase_requirements>

## Phase Requirements

| ID | Description | Research support |
|---|---|---|
| MVVM-05 | A derive generates the existing `ViewModel` member lookup for opted-in properties and commands. Invalid declarations produce actionable compiler diagnostics, and handwritten implementations remain supported. [VERIFIED: .planning/REQUIREMENTS.md:15-17] | Owned conversion design, grammar parity, dependency-alias resolution, compile diagnostics, and paired derived/handwritten SXML regression gates. [VERIFIED: .planning/ROADMAP.md:35-44] |

</phase_requirements>

## Summary

Keep the parser and mounted view on the existing lookup boundary `fn resolve(&self, name: &str) -> Option<Member>;`. Define a public dyn-compatible `Command` with `invoke(&self)` and retain each command in an `Rc<dyn Command>` through the parser and button. Generate a direct match from validated exposed names to owned members. This preserves the property subscription and pointer activation paths. [VERIFIED: src/mvvm.rs:82-116] [VERIFIED: src/sxml/parser.rs:156-235] [VERIFIED: src/components/button.rs:84-113] [CITED: https://doc.rust-lang.org/reference/items/traits.html#dyn-compatibility]

Use field-conversion traits in the runtime and a separate optional derive crate. Clone direct values that share their state and clone the actual pointer for `Rc<T>` or `Rc<dyn Trait>`. Rustc accepted the plain, shared, and erased variants in the same trait design, including a non-Clone inner type and a generic model with borrowed, unmarked state. Drive the migrated retained counter through the existing headless suite and continue testing the handwritten counter with the derive feature off. [VERIFIED: local rustc 1.93.0-nightly edition-2018 metadata probes] [VERIFIED: tests/headless_counter.rs:1-16,63-192] [VERIFIED: examples/counter/tests.rs:19-108]

**Primary recommendation** Implement owned members first, generate lookup with field-local bounds and spans, then wire the existing retained counter and separate feature-matrix checks. [VERIFIED: src/mvvm.rs:82-116] [VERIFIED: Cargo.toml:7-20] [CITED: https://doc.rust-lang.org/reference/procedural-macros.html]

## Architectural Responsibility Map

| Capability | Primary tier | Secondary tier | Rationale |
|---|---|---|---|
| Parse role/name helpers and emit a trait impl | Rust compilation | Cargo host proc-macro crate | Declaration syntax and duplicates are compile-time input. Published Rust code should contain a plain lookup. [CITED: https://doc.rust-lang.org/reference/procedural-macros.html] |
| Convert a marked field to a retained member | Runtime MVVM library | Application-owned state | The runtime owns the public trait contract and the handle types. Existing property erasure is `Property(Rc<dyn DisplayProperty>)`. [VERIFIED: src/mvvm.rs:82-116] |
| Resolve and validate SXML bindings | Runtime SXML construction | Runtime MVVM library | `model.resolve(name)` is the bridge. The parser checks `"Binding"` or `"Callback"` and member kind. [VERIFIED: src/sxml/parser.rs:161-218] |
| Keep observations and invoke commands | Desktop client component tree | Retained view host | `property.observe(invalidated.clone())` creates subscriptions. The button calls `self.command.invoke()` through its existing pointer handling. [VERIFIED: src/sxml/parser.rs:222-235] [VERIFIED: src/components/button.rs:84-113] |
| Prove the public contract | Rust consumer targets | CI | Use separate example, external integration, and dependency-alias builds, including graphics-free tests and feature-off checks. [VERIFIED: .github/workflows/rust.yml:15-22] [CITED: https://doc.rust-lang.org/cargo/reference/workspaces.html] |

## Standard Stack

| Library | Recommended line and current lock | Role |
|---|---|---|
| Rust standard library | Existing Cargo edition `edition = "2018"`. Local compiler is 1.93.0-nightly. [VERIFIED: Cargo.toml:1-5] [VERIFIED: rustc --version] | `Rc` for retained commands/properties, `Fn()` blanket, `Option` lookup. [CITED: https://doc.rust-lang.org/std/rc/struct.Rc.html] |
| `syn` | Major 2, locked `name = "syn"` and `version = "2.0.79"`. Release 2024-09-27. [VERIFIED: Cargo.lock:1679-1688] [VERIFIED: crates.io registry, cargo info and GSD legitimacy OK] | Parse `DeriveInput`, attributes, and generics. Use the existing locked major and APIs. [CITED: https://github.com/dtolnay/syn/blob/2.0.79/src/attr.rs] |
| `quote` | Major 1, locked `name = "quote"` and `version = "1.0.37"`. Release 2024-08-22. [VERIFIED: Cargo.lock:1374-1381] [VERIFIED: crates.io registry, cargo info and GSD legitimacy OK] | Token interpolation and field/attribute spans. [CITED: https://github.com/dtolnay/quote/blob/1.0.37/src/lib.rs] |
| `proc-macro2` | Major 1, locked `name = "proc-macro2"` and `version = "1.0.88"`. Release 2024-10-16. [VERIFIED: Cargo.lock:1356-1363] [VERIFIED: crates.io registry, cargo info and GSD legitimacy OK] | Testable expansion functions and spans. [CITED: https://github.com/dtolnay/proc-macro2/blob/1.0.88/src/lib.rs] |
| `proc-macro-crate` | Major 3 with workspace lookup present in 3.2, locked `name = "proc-macro-crate"` and `version = "3.2.0"`. Release 2024-08-27. [VERIFIED: Cargo.lock:1347-1354] [VERIFIED: crates.io registry, cargo info and GSD legitimacy OK] | Resolve Cargo-renamed and workspace-inherited dependencies. [CITED: https://github.com/bkchr/proc-macro-crate/blob/v3.2.0/src/lib.rs] |
| Cargo and rustdoc | Existing test runners. [VERIFIED: .github/workflows/rust.yml:15-22] | Use macro expansion unit tests for precise errors and individual rustdoc `compile_fail` examples for real compiler rejection. [CITED: https://doc.rust-lang.org/rustdoc/write-documentation/documentation-tests.html#attributes] |

Add these four dependencies only to the proc-macro package. Keep existing locked versions when adding direct references and update the committed lockfile intentionally. All four package/version pairs are already recorded in the lock, so inspect the diff for unexpected transitive churn. Use a one-way optional path dependency from the runtime to the macro and re-export the macro under `derive`. [VERIFIED: Cargo.lock:1347-1381,1679-1688] [CITED: https://doc.rust-lang.org/cargo/reference/features.html#optional-dependencies]

## Package Legitimacy Audit

GSD's crates-ecosystem package-legitimacy check returned `OK` on 2026-12-02 for the four direct dependencies. `cargo info <crate>@<version>`, `cargo search <crate> --limit 1`, crates.io version metadata, and the maintainers' docs/source confirmed identity and version. [VERIFIED: GSD package-legitimacy and crates.io registry]

| Package | Registry | First published | Weekly downloads (audit snapshot) | Source repo | Verdict | Disposition |
|---|---|---|---:|---|---|---|
| `syn` | crates.io | 2016-09-07 | 78,598,851 | [dtolnay/syn](https://github.com/dtolnay/syn) | OK | Use locked major/version |
| `quote` | crates.io | 2016-09-03 | 42,031,946 | [dtolnay/quote](https://github.com/dtolnay/quote) | OK | Use locked major/version |
| `proc-macro2` | crates.io | 2017-07-06 | 41,513,421 | [dtolnay/proc-macro2](https://github.com/dtolnay/proc-macro2) | OK | Use locked major/version |
| `proc-macro-crate` | crates.io | 2019-02-11 | 15,357,390 | [bkchr/proc-macro-crate](https://github.com/bkchr/proc-macro-crate) | OK | Use locked major/version |

All cells above are backed by [VERIFIED: GSD package-legitimacy check --ecosystem crates]. The audit returned no `SUS` or `SLOP` verdicts. The scope of the audit is package identity and screening signals.

## Architecture Patterns

```mermaid
flowchart LR
    A["Rust model and field attributes"] --> B["Cargo host derive"]
    B --> C{"Valid roles and unique names?"}
    C -->|No| D["Spanned compiler diagnostics"]
    C -->|Yes| E["Generated lookup and marked-field bounds"]
    F["SXML property or callback expression"] --> G["Existing parser and kind checks"]
    G --> E
    E --> H{"Resolved member"}
    H -->|Property| I["Observe and render retained property"]
    H -->|Command| J["Retain command and invoke on valid activation"]
    H -->|Missing or wrong kind| K["Located SXML diagnostic"]
```

[CITED: https://doc.rust-lang.org/reference/procedural-macros.html] [VERIFIED: src/sxml/parser.rs:156-235] [VERIFIED: src/components/button.rs:84-113]

| Component | Implementation ownership |
|---|---|
| Runtime MVVM | Rework the existing `pub struct Command(Rc<dyn Fn()>);` and `Command(Command),` into the public trait and owned trait-object member. Implement field conversions and manual `Clone` for `Observable<T>` at the same boundary. [VERIFIED: src/mvvm.rs:29-33,82-116] |
| Macro and re-export | Add a sibling path package inside the current checkout with `[lib] proc-macro = true`. The existing public re-export includes `pub use mvvm::{Command, DisplayProperty, Member, Observable, Subscription, ViewModel};`. Add the gated proc-macro re-export in that crate root. [VERIFIED: src/lib.rs:1-15] [CITED: https://doc.rust-lang.org/reference/procedural-macros.html] |
| Runtime invocation | Update the parser's owned command return and the button's field from `Result<crate::Command, ConstructionError>` and `command: Command,` to Rc handles. Preserve the parser's kind diagnostics and the button's input state machine. [VERIFIED: src/sxml/parser.rs:179-218] [VERIFIED: src/components/button.rs:6-11,84-113] |
| Consumers | Change the retained counter's `pub increment: Command,` to an owned command handle and derive lookup in place. Keep `impl ViewModel for CounterViewModel` in the service-backed example as the handwritten reference. [VERIFIED: examples/retained_counter/model.rs:1-27] [VERIFIED: examples/counter/view_model.rs:5-39] |

### Owned Handles and Generics

Use public, doc-hidden helper traits in the runtime crate for the generated code. For each role, implement conversion for (1) a directly stored `T: DisplayProperty + Clone + 'static` or `T: Command + Clone + 'static`, (2) `Rc<T>` with the respective trait bound and a sized inner type, and (3) the corresponding erased `Rc<dyn DisplayProperty>` or `Rc<dyn Command>`. The first path wraps the cloned field in `Rc::new`. The second and third paths clone the existing pointer. A separate erased implementation is needed because an unsized generic `T` cannot use the concrete-to-trait-object coercion. Use `Rc<T>` for a named non-Clone command or property, and document the shared-state requirement for direct clones. Rustc accepted the mutually exclusive impls, Rc aliases, non-Clone pointees, and the generic marked-field predicates. [VERIFIED: local rustc 1.93.0-nightly edition-2018 metadata probes] [CITED: https://doc.rust-lang.org/reference/items/implementations.html#trait-implementation-coherence] [CITED: https://doc.rust-lang.org/reference/type-coercions.html#unsized-coercions]

Keep the `Fn()` blanket on `Command` and pointer handling in conversion traits. Rustc accepted a command-forwarding `impl<T: Command + ?Sized> Command for Rc<T>` with the closure blanket. Adding forwarding to the proposed conversion blanket would make `Rc<T>` eligible for both conversions. A bare `Rc<closure>` passed directly to a command-bound function produced the error below. Use an owned `Rc<dyn Command>` annotation at named struct construction, or a concrete `Rc<C>` field in a generic model. [VERIFIED: local rustc 1.93.0-nightly edition-2018 metadata probes] [CITED: https://doc.rust-lang.org/reference/items/implementations.html#trait-implementation-coherence]

```text
error[E0277]: the trait bound `Rc<{closure@<anon>:1:172: 1:174}>: Command` is not satisfied
```

Add a where predicate on each marked **field type** using the corresponding helper trait, preserving all original where predicates, lifetimes, const parameters, and type parameters. Leave unmarked field types out of the generated where clause. Use `make_where_clause` then `split_for_impl`, and emit the bound and conversion at the field type span so unsupported concrete fields yield a useful trait-bound diagnostic. A lifetime parameter on the model need not be static if only ignored state borrows it. [VERIFIED: local rustc 1.93.0-nightly edition-2018 metadata probes] [CITED: https://github.com/dtolnay/syn/blob/2.0.79/src/generics.rs] [CITED: https://github.com/dtolnay/quote/blob/1.0.37/src/lib.rs]

Implement `Clone` manually on `Observable<T>` by cloning `value: Rc<RefCell<T>>,` and `listeners: Listeners,`. Its current `#[derive(Clone)]` adds a `T: Clone` bound while `impl<T: Display + 'static> DisplayProperty for Observable<T>` can display non-Clone values. Manual shared-handle cloning leaves the value and listener registry shared and keeps the existing `get` and `set` bounds local to those methods. [VERIFIED: src/mvvm.rs:29-67,82-95] [CITED: https://doc.rust-lang.org/std/clone/trait.Clone.html#derivable]

### Derive Input and SXML Names

- Register `view_model` with the derive, accept named-field and unit structs, and build one record per marked field. Parse a single role and optional string value with `Attribute::parse_nested_meta`. Report unsupported shapes, misplaced helpers, duplicate or contradictory roles and options, unknown options, missing roles, and invalid string literals using `syn::Error`. Combine errors where useful and emit `compile_error!` at the offending identifier, attribute, or literal. [CITED: https://doc.rust-lang.org/reference/procedural-macros.html] [CITED: https://github.com/dtolnay/syn/blob/2.0.79/src/attr.rs]
- Unraw the Rust identifier for the default key. For an explicit override, use the literal's decoded string as the key. Mirror the parser's `.split_whitespace()` and `!s.contains(['{', '}'])` with a nonempty string, Rust Unicode whitespace rejection, and brace rejection. An XML-illegal scalar is also unreachable from SXML. The parser validates input and numeric entities against `matches!(c, '\t' | '\r' | '\n' | '\u{20}'..='\u{d7ff}' | '\u{e000}'..='\u{fffd}' | '\u{10000}'..='\u{10ffff}')`. Accept valid punctuation, digits, and non-ASCII names. XML entities can carry legal characters such as `&` because the parser calls `syntax::decode(attr.raw, &attr.token)?` before tokenization. [VERIFIED: src/sxml/parser.rs:199-218,383-385,450-459] [VERIFIED: src/sxml/parser/syntax.rs:4-6,25-61]
- Detect duplicates across both roles with one case-sensitive table before generating code. Point to the later declaration and, where possible, the original one. Emit a single string `match` with a wildcard `None` for unknown names and empty models. Use the renamed runtime path and qualified standard-library paths so local imports and bindings do not shadow generated code. [VERIFIED: src/mvvm.rs:109-116] [VERIFIED: .planning/phases/06-view-model-derive/06-CONTEXT.md:14-20,34-36] [CITED: https://doc.rust-lang.org/reference/procedural-macros.html#procedural-macro-hygiene]

### Renamed Dependency Resolution

Use `proc_macro_crate::crate_name("slate-ui")`. On `FoundCrate::Name(name)`, generate an absolute path using the Cargo-visible identifier. Handle valid keyword aliases with raw identifier support and let invalid alias/path errors become a spanned compiler diagnostic. `proc-macro-crate 3.2.0` normalizes hyphens and consults the workspace manifest, but detects same-package integration/bench targets through `CARGO_TARGET_TMPDIR`. Cargo documents that variable only for integration tests/benchmarks. A same-package example can therefore yield `Itself` even though `crate` is the example root. Use `::slate_ui` for `Itself` and keep the runtime's `extern crate self as slate_ui;` available when derive is enabled in the library. It is currently guarded by `#[cfg(test)]`. A consumer regression must rename the dependency in its own Cargo manifest, for example `slate-widgets = { package = "slate-ui", ... }`, and exercise the re-export without an extra annotation. [CITED: https://github.com/bkchr/proc-macro-crate/blob/v3.2.0/src/lib.rs] [CITED: https://doc.rust-lang.org/cargo/reference/environment-variables.html] [CITED: https://doc.rust-lang.org/cargo/reference/specifying-dependencies.html#renaming-dependencies-in-cargotoml] [VERIFIED: Cargo.toml:1-5] [VERIFIED: src/lib.rs:1-10]

Use a small nonpublishable alias-test package inside the existing checkout. A workspace member shares the root lock and target directory. Keep the root as the default member and run the alias package explicitly so its `derive` request does not weaken the feature-off test. The existing example and integration target cover same-package expansion, while the alias package covers the foreign manifest branch. [CITED: https://doc.rust-lang.org/cargo/reference/workspaces.html] [CITED: https://doc.rust-lang.org/cargo/reference/features.html#feature-unification]

## Don't Hand-Roll

| Problem | Use | Reason |
|---|---|---|
| Rust AST and attribute syntax | `syn` and `quote` | Parse role and literal syntax with spans and preserve all Rust generics. [CITED: https://github.com/dtolnay/syn/blob/2.0.79/src/attr.rs] [CITED: https://github.com/dtolnay/quote/blob/1.0.37/src/lib.rs] |
| Cargo dependency alias discovery | `proc-macro-crate` plus the Slate self-path rule | Reuse manifest discovery and workspace dependency extraction. [CITED: https://github.com/bkchr/proc-macro-crate/blob/v3.2.0/src/lib.rs] |
| Observation and activation in tests | Actual SXML and the existing recording/retained fixtures | The acceptance suite already checks changed frames, idle advances, cancellation, and recovery. [VERIFIED: tests/headless_counter.rs:63-192] |
| Compiler-rejection harness | Macro unit tests plus rustdoc `compile_fail` | Assert error text from expansion tests and prove actual compiler failure with rustdoc. A rustdoc failure snippet alone does not assert error text. [CITED: https://doc.rust-lang.org/rustdoc/write-documentation/documentation-tests.html#attributes] |

## Runtime State Inventory

The replacement affects the Rust member representation and built examples. [VERIFIED: src/mvvm.rs:97-116] [VERIFIED: examples/retained_counter/model.rs:1-27]

| Category | Observed scope | Action |
|---|---|---|
| Stored data | The retained model starts with `Observable::new(0i32)`. The handwritten counter uses an in-memory sample store at startup. [VERIFIED: examples/retained_counter/model.rs:9-17] [VERIFIED: examples/counter/main.rs:5-14] | Rebuild code. Keep the exposed SXML keys so saved or embedded SXML continues to bind. |
| Live service configuration | The verified path exercises embedded SXML and local commands through Cargo. [VERIFIED: examples/retained_counter/bound_counter.sxml:1-9] [VERIFIED: .github/workflows/rust.yml:14-22] | No service change in phase scope. |
| OS-registered state | The Windows test selects a Cargo-built executable from an artifact message. [VERIFIED: tests/e2e/retained_counter_windows.py:49-57] | Update its build flags if the derived example gets target-level feature gating. |
| Secrets/environment | Alias discovery uses Cargo build metadata and the manifests. [CITED: https://github.com/bkchr/proc-macro-crate/blob/v3.2.0/src/lib.rs] | No secret rename or environment migration in the planned design. |
| Build artifacts/installed packages | The runtime, examples, and integration tests are Cargo targets. [VERIFIED: Cargo.toml:1-20] [VERIFIED: cargo metadata --locked --no-deps --format-version 1] | Rebuild from the lockfile. Downstream Rust callers migrate the constructor/type, while the SXML spellings stay `{Binding value}` and `{Callback increment}`. [VERIFIED: examples/retained_counter/bound_counter.sxml:7-8] |

## Common Pitfalls

| Pitfall | Prevention and check |
|---|---|
| Two independent property instances, or a new allocation around an existing erased handle | Verify a model write affects the property returned from `resolve` and sends exactly one notification. Assert pointer identity with erased Rc fields and use a non-Clone custom inner type. [VERIFIED: src/mvvm.rs:29-33,50-95] [CITED: https://doc.rust-lang.org/std/rc/struct.Rc.html#method.ptr_eq] |
| Changing pointer timing or accidentally invoking a command during validation | Change the stored command type and retain the existing activate/cancel sequencing. Run `binding_diagnostic` and the real headless counter acceptance. [VERIFIED: src/sxml/parser/tests.rs:346-359] [VERIFIED: src/components/button.rs:84-113] [VERIFIED: tests/headless_counter.rs:97-169] |
| False success from local import aliases or skipped targets | Use a renamed Cargo dependency and a same-package example. Invoke required-feature targets explicitly in CI. The current `required-features = ["headless-test"]` for the headless target must include `derive` after the model migration. [VERIFIED: Cargo.toml:17-20] [VERIFIED: tests/headless_counter.rs:1-8] [CITED: https://doc.rust-lang.org/cargo/reference/features.html#required-features] |
| Existing default and release jobs silently lose sample coverage or explicitly request a gated example | Keep the default release library gate. Move the runtime-only example check to `counter` and opt in to `derive` for `retained_counter` where applicable. Update the native harness build arguments and README commands without running the live test. Current workflow runs `cargo test --locked --all-targets --verbose` and `cargo check --locked --release --no-default-features --lib --example retained_counter`. The native harness passes `"cargo", "build", "--locked", "--example", "retained_counter"`. [VERIFIED: .github/workflows/rust.yml:15-22] [VERIFIED: tests/e2e/retained_counter_windows.py:49-57] |
| Missing migration callers | Update the parser's command result, button storage and constructor test, parser diagnostic model, fake-surface application binding model, both examples, retained pointer-test wrapper, and guide text. Grep for the old `Command::new` constructor after migration. [VERIFIED: src/sxml/parser.rs:179-185] [VERIFIED: src/components/button.rs:3-11,234-242] [VERIFIED: src/sxml/parser/tests.rs:346-359] [VERIFIED: src/application/binding_tests.rs:310-329] [VERIFIED: examples/retained_counter.rs:573-585] [VERIFIED: examples/retained_counter/model.rs:1-27] [VERIFIED: examples/counter/view_model.rs:5-39] [VERIFIED: ReadMe.md:58-68] |

## Code Examples

The following owned-command skeleton is a **proposed API implementation**. Its three conversion impls and the closure blanket compiled together in a local Rustc probe. Use the analogous conversion for display properties. [VERIFIED: local rustc 1.93.0-nightly edition-2018 metadata probes] [CITED: https://doc.rust-lang.org/reference/type-coercions.html#unsized-coercions]

```rust
use std::rc::Rc;

pub trait Command {
    fn invoke(&self);
}

impl<F: Fn()> Command for F {
    fn invoke(&self) {
        self();
    }
}

#[doc(hidden)]
pub trait OwnedCommand {
    fn owned_command(&self) -> Rc<dyn Command>;
}

impl<T: Command + Clone + 'static> OwnedCommand for T {
    fn owned_command(&self) -> Rc<dyn Command> {
        Rc::new(T::clone(self))
    }
}

impl<T: Command + 'static> OwnedCommand for Rc<T> {
    fn owned_command(&self) -> Rc<dyn Command> {
        self.clone()
    }
}

impl OwnedCommand for Rc<dyn Command> {
    fn owned_command(&self) -> Rc<dyn Command> {
        self.clone()
    }
}
```

The existing SXML binds `{Binding value}` and `{Callback increment}`, and the model currently stores fields named `value` and `increment`. Preserve these spellings and exercise an explicit override separately in the consumer regression so the sample keeps its public names. [VERIFIED: examples/retained_counter/bound_counter.sxml:7-8] [VERIFIED: examples/retained_counter/model.rs:4-7,20-26]

## State of the Art

| Current implementation | Phase 06 target | Impact |
|---|---|---|
| `pub struct Command(Rc<dyn Fn()>);` and `pub fn new(invoke: impl Fn() + 'static) -> Self` | Public object-safe command and owned Rc member | Named consumer types and closures can drive the same button activation. [VERIFIED: src/mvvm.rs:97-112] [VERIFIED: .planning/phases/06-view-model-derive/06-CONTEXT.md:24-26] |
| `impl ViewModel for CounterModel` | Derive the retained counter lookup and keep the handwritten `impl ViewModel for CounterViewModel` for the service-backed sample | Both paths retain the existing member contract. [VERIFIED: examples/retained_counter/model.rs:20-27] [VERIFIED: examples/counter/view_model.rs:31-39] |

## Assumptions Log

The design recommendations are implementation choices delegated by the phase context. The API sketch and validation commands for new targets describe planned work. The research does not claim that the macro or renamed-consumer fixture already builds. [VERIFIED: .planning/phases/06-view-model-derive/06-CONTEXT.md:34-37] [VERIFIED: cargo metadata --locked --no-deps --format-version 1]

## Open Questions (RESOLVED)

- **Runtime conversion and fixture names — resolved in planning.** Use the doc-hidden public traits `OwnedProperty::owned_property` and `OwnedCommand::owned_command` in `slate_ui::mvvm`, the Cargo proc-macro package `slate-ui-derive`, and the fixture package `slate-ui-renamed-consumer` under `tests/renamed-consumer`. Its manifest key is `slate-widgets` and its Rust import is `slate_widgets`. Tasks 06-01-01, 06-01-02, 06-02-01, and 06-03-02 carry those choices into runtime, expansion, CI, and consumer tests. [VERIFIED: .planning/phases/06-view-model-derive/06-CONTEXT.md:34-37]
- **Alias, diagnostics, and test-matrix evidence — execution gates assigned.** Task 06-02-01 proves the same-package example and existing headless path. Task 06-03-01 runs macro assertions, real compile-fail doctests, and positive public consumer tests. Task 06-03-02 proves the real dependency alias and compares both Cargo feature graphs and release builds. The verification map in 06-VALIDATION.md holds the runnable commands. Current evidence covers the baseline and isolated Rust ownership and coherence probes. [VERIFIED: local Cargo baseline and rustc probes]

## Environment Availability

| Dependency | Required by | Available / observed |
|---|---|---|
| Rustc | Runtime and host proc-macro compilation | 1.93.0-nightly `b33119ffd 2025-12-04`. [VERIFIED: rustc --version] |
| Cargo | Lock, feature selection, testing, dependency metadata | 1.93.0-nightly `bd979347d 2025-12-02`. [VERIFIED: cargo --version] |
| Crates.io | Macro dependency legitimacy and version metadata | All four existing locked versions resolved by `cargo info`, with successful crates.io metadata requests. [VERIFIED: crates.io registry] |
| Context7 | Preferred research documentation lookup | MCP lookup and the installed `ctx7` command were unavailable. Used maintainer sources and primary Rust/Cargo documentation. [VERIFIED: session tool discovery and Get-Command ctx7] |

Graphics-free baseline on this checkout passed 23 library unit tests, 3 handwritten-counter example tests, 13 retained-counter example tests, and 3 public headless integration tests. Native graphical tests were not run. [VERIFIED: cargo test --locked --no-default-features --lib --example retained_counter --example counter] [VERIFIED: cargo test --locked --no-default-features --features headless-test --test headless_counter]

## Validation Architecture

The workflow explicitly sets `"nyquist_validation": true`. Use the Cargo test harness for runtime and macro tests and rustdoc for compile-fail checks. Existing target definitions are the test configuration. [VERIFIED: .planning/config.json:22-27] [VERIFIED: Cargo.toml:7-20] [CITED: https://doc.rust-lang.org/rustdoc/write-documentation/documentation-tests.html#attributes]

Commands below assume the proposed Cargo names `slate-ui-derive`, `view_model_derive`, and `slate-ui-renamed-consumer`. Align the names when scaffolding the targets. [CITED: https://doc.rust-lang.org/cargo/reference/workspaces.html]

| Task | Req | Evidence and command | Existing evidence |
|---|---|---|---|
| Runtime command and property conversion | MVVM-05 / D-05–07 | `cargo test --locked --no-default-features --lib --example counter`. Cover both named and closure commands and shared observations. Preserve handwritten command, SXML click, and misspelling diagnostics. | Existing handwritten/diagnostic tests. Add focused conversion assertions with the derive tests. [VERIFIED: examples/counter/tests.rs:19-108] [VERIFIED: src/sxml/parser/tests.rs:346-456] |
| Derive structure and diagnostics | MVVM-05 / D-01–06 | `cargo test --locked -p slate-ui-derive` checks rejection messages from parsed fixtures. `cargo test --locked --no-default-features --features derive --doc` proves compiler rejection. Cover enum, union, tuple, bad or missing role, repeated attributes/options, malformed values, empty/Unicode whitespace/brace names, same-role and cross-role collisions, and unsupported field types. | Add focused macro unit tests and compiler-rejection snippets in Wave 0. [CITED: https://github.com/dtolnay/syn/blob/2.0.79/src/attr.rs] [CITED: https://doc.rust-lang.org/rustdoc/write-documentation/documentation-tests.html#attributes] |
| Public derive behavior | MVVM-05 / D-01–06, D-08 | `cargo test --locked --no-default-features --features derive --test view_model_derive`. Cover private opted-ins, ignored public fields, unit/zero-marked models, case mismatch, raw identifier, exact punctuation override through SXML, generic type/lifetime/const with original where clause, directly held state-sharing property, Rc alias and erased field identity, and both command forms. | New consumer integration test in Wave 0. [VERIFIED: .planning/phases/06-view-model-derive/06-CONTEXT.md:12-37] |
| Real Cargo alias | MVVM-05 / D-09 | `cargo test --locked -p slate-ui-renamed-consumer`. Declare a hyphenated alias in the manifest, disable dependency defaults, and use only the alias in Rust. Assert actual lookup and invocation. | New workspace fixture in Wave 0. [CITED: https://doc.rust-lang.org/cargo/reference/specifying-dependencies.html#renaming-dependencies-in-cargotoml] |
| Retained sample | MVVM-05 / D-07–10, Phase 5 regression | `cargo test --locked --no-default-features --features derive,headless-test --example retained_counter --test headless_counter`. Preserve valid click, cancelled gesture, external writes, idle-zero frames, and recovery after a rejected replacement. | Existing retained/example tests; change feature gating and model implementation. [VERIFIED: tests/headless_counter.rs:63-192] [VERIFIED: examples/retained_counter/model.rs:30-49] |
| CI and release boundary | MVVM-05 / D-08–10 | `cargo test --locked --all-targets --features derive,headless-test` for default desktop-feature source plus test targets. `cargo check --locked --release --no-default-features --lib --example counter` and `cargo check --locked --release --lib` preserve feature-off builds. Inspect `cargo tree --locked --no-default-features -p slate-ui` for opt-in derive dependency isolation. | Existing workflow scaffold. Adjust jobs so all new opt-in targets actually run. [VERIFIED: .github/workflows/rust.yml:15-22] [CITED: https://doc.rust-lang.org/cargo/reference/features.html#required-features] |

**Wave 0 gaps**

- Scaffold the optional macro package and shared lock. Keep default Cargo invocations scoped to the existing root package. [CITED: https://doc.rust-lang.org/cargo/reference/workspaces.html]
- Add focused macro diagnostics and real compiler-rejection examples. Include corresponding positive imports so a bad re-export cannot make all the negative examples pass for an unrelated error. [CITED: https://doc.rust-lang.org/rustdoc/write-documentation/documentation-tests.html#attributes]
- Add the public derive consumer and the real manifest-alias fixture. Existing fixtures cover retained behavior, so extend those in place. [VERIFIED: tests/headless_counter.rs:1-16,63-192] [CITED: https://doc.rust-lang.org/cargo/reference/specifying-dependencies.html#renaming-dependencies-in-cargotoml]

**Sampling** Use the focused task command after its change, run the graphics-free matrix before merging implementation waves, then finish the locked phase CI matrix. CI also runs doctests explicitly. The existing unattended gates run in the current checkout. [VERIFIED: AGENTS.md:3-11] [VERIFIED: .github/workflows/rust.yml:15-22] [CITED: https://doc.rust-lang.org/rustdoc/write-documentation/documentation-tests.html]

## Security Domain

Planning enables `"security_enforcement": true` with `"security_asvs_level": 1` and `"security_block_on": "high"`. ASVS 5.0 is a web-application standard, so use the relevant controls as guidance for the compile-time trust boundary. [VERIFIED: .planning/config.json:51-53] [CITED: https://asvs.owasp.org/]

| ASVS 5.0 category | Applies to phase | Control |
|---|---|---|
| V1 Encoding and Sanitization / V2 Validation and Business Logic | Applicable by analogy to generated Rust and helper attribute data | Preserve parsed spans, interpolate validated names as string tokens, reject duplicate names and invalid grammar, and keep lookup limited to explicit opt-ins. [CITED: https://github.com/OWASP/ASVS/blob/master/5.0/docs_en/OWASP_Application_Security_Verification_Standard_5.0.0_en.json] [CITED: https://github.com/dtolnay/quote/blob/1.0.37/src/lib.rs] |
| V6 Authentication, V7 Session Management, V8 Authorization, V11 Cryptography | Out of scope for the proposed local derive and binding change | Preserve the opt-in boundary. This lookup accepts a local member name and emits no credential, session, or cryptographic functionality. [VERIFIED: src/mvvm.rs:109-116] [VERIFIED: .planning/phases/06-view-model-derive/06-CONTEXT.md:12-32] |
| V15.2 Security Architecture and Dependencies | Applicable to macro and transitive build inputs | Commit and review the lockfile, verify package provenance, and retain separate locked CI jobs. [CITED: https://github.com/OWASP/ASVS/blob/master/5.0/en/0x24-V15-Secure-Coding-and-Architecture.md] |

| Threat | STRIDE / significance | Mitigation and verification |
|---|---|---|
| Compromised or confused host-side proc-macro dependency runs during compilation | Tampering and elevation of privilege / high potential impact | Use the audited dependency identities and existing locked versions, review registry source/checksum and transitive lock changes, and use `--locked` in CI. Keep the dependency optional and confirm omission in the runtime-only tree. The alias helper reads Cargo manifests and uses Cargo's locator. Keep the local expansion limited to those inputs and syntax generation. [CITED: https://doc.rust-lang.org/reference/procedural-macros.html] [CITED: https://github.com/bkchr/proc-macro-crate/blob/v3.2.0/src/lib.rs] [VERIFIED: Cargo.lock:1347-1381,1679-1688] |
| Malformed name or generated token exposes the wrong member or makes compilation fail unexpectedly | Tampering / limited to compile-time input and local binding | Validate the single namespace, emit string literals via token interpolation, and test punctuation, case, raw identifiers, ignored fields, and malformed names. [VERIFIED: src/sxml/parser.rs:199-218] [CITED: https://github.com/dtolnay/quote/blob/1.0.37/src/lib.rs] |

## Sources

- **Primary local evidence:** Read the project and phase context, MVVM and SXML implementations, both consumer examples, the headless acceptance test, CI, and the relevant Cargo.lock definitions. Verified local compiler probes and the existing graphics-free tests.
- **Primary public evidence:** [Rust procedural macros](https://doc.rust-lang.org/reference/procedural-macros.html), [trait coherence](https://doc.rust-lang.org/reference/items/implementations.html#trait-implementation-coherence), [dyn compatibility](https://doc.rust-lang.org/reference/items/traits.html#dyn-compatibility), [unsizing](https://doc.rust-lang.org/reference/type-coercions.html#unsized-coercions), [Cargo feature selection](https://doc.rust-lang.org/cargo/reference/features.html), [Cargo workspaces](https://doc.rust-lang.org/cargo/reference/workspaces.html), [rustdoc tests](https://doc.rust-lang.org/rustdoc/write-documentation/documentation-tests.html), [syn 2.0.79](https://github.com/dtolnay/syn/tree/2.0.79), [proc-macro-crate 3.2.0](https://github.com/bkchr/proc-macro-crate/blob/v3.2.0/src/lib.rs), and [OWASP ASVS](https://asvs.owasp.org/).

## Metadata

| Area | Confidence | Grounding |
|---|---|---|
| Standard stack | HIGH | Existing lock, registry metadata, maintainers' sources, and GSD legitimacy checks. |
| Architecture | HIGH | Source reads and local Rust ownership/coherence typechecking. |
| End-to-end feature wiring | MEDIUM | Official Cargo docs and existing target configuration. Verify the proposed arrangement after implementation. |
| Validation baseline | HIGH | Existing graphics-free Cargo gates passed in the current checkout. |

**Research date** 2026-12-02. **Review by** 2026-12-09 for dependency metadata, or sooner if the lock or target definitions change.
