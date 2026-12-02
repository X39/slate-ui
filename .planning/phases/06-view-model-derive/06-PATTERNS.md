# Phase 06 — View-Model Derive Pattern Map

**Mapped** 2026-12-02  
**Files classified** 16 planned targets  
**Analogs found** 14 of 16, including partial analogs

## File Classification

| New or modified file | Role | Data flow | Closest tracked analog | Match |
|---|---|---|---|---|
| `src/mvvm.rs` | model | request-response, event-driven | `src/mvvm.rs:29-116` | exact |
| `src/lib.rs` | provider | transform | `src/lib.rs:1-26` | exact |
| `src/sxml/parser.rs` | utility | transform | `src/sxml/parser.rs:156-235` | exact |
| `src/components/button.rs` | component | event-driven | `src/components/button.rs:3-11,91-113,233-242` | exact |
| `src/sxml/parser/tests.rs` | test | request-response | `src/sxml/parser/tests.rs:346-456` | exact |
| `src/application/binding_tests.rs` | test | event-driven | `src/application/binding_tests.rs:310-329` | exact |
| `examples/counter/view_model.rs` | model | request-response, event-driven | `examples/counter/view_model.rs:1-39` | exact |
| `examples/retained_counter/model.rs` | model | request-response, event-driven | `examples/retained_counter/model.rs:1-49` | exact |
| `examples/retained_counter.rs` | test | event-driven | `examples/retained_counter.rs:572-585` | exact |
| `tests/headless_counter.rs` | test | event-driven | `tests/headless_counter.rs:1-16,63-192` | exact |
| `tests/view_model_derive.rs` | test | request-response, event-driven | `examples/counter/tests.rs:19-35,68-108` | exact |
| Derive package `Cargo.toml`, root `Cargo.toml` and `Cargo.lock` | config | transform | Root `Cargo.toml:1-26` and `Cargo.lock` | exact for root files, partial for derive manifest |
| Derive package `src/lib.rs` with unit tests | utility, test | transform | See No Analog Found | none |
| Renamed-consumer fixture manifest and test entry | config, test | request-response | See No Analog Found | none for the Cargo alias, partial for the test body |
| `.github/workflows/rust.yml` and `tests/e2e/retained_counter_windows.py` | config, test | batch | `.github/workflows/rust.yml:13-22` and `tests/e2e/retained_counter_windows.py:49-57,494` | exact |
| `ReadMe.md` | guide | file-I/O | `ReadMe.md:5-80,120-134,182-201,312-320` | exact |

The count is by target row. Grouped manifests, lockfile, harness and workflow are listed together by responsibility. New package directory names are planning choices.

## Pattern Assignments

### Runtime ownership and public exports

Use the existing single-threaded property handle as the model for retained commands. The current observable holds its value and listener registry by shared pointer. A manual clone can copy those pointers even when the displayed value has no `Clone` implementation. The returned property stays observable through the original model and through any resolved handle.

```rust
// src/mvvm.rs:29-33,82-86
#[derive(Clone)]
pub struct Observable<T> {
    value: Rc<RefCell<T>>,
    listeners: Listeners,
}

pub trait DisplayProperty {
    fn text(&self) -> String;
    fn observe(&self, invalidated: Rc<dyn Fn()>) -> Subscription;
}
```

`src/mvvm.rs:97-116` is the migration boundary. Keep the existing `resolve(&self, name: &str) -> Option<Member>` signature, using the property's `Rc<dyn DisplayProperty>` pattern for `Rc<dyn Command>`. Follow research's field conversion sketch for direct clones, typed Rc handles, and erased Rc handles. The two Rc paths clone the pointer. The direct path depends on shared state in the clone. The runtime keeps ownership helpers available to generated consumer code.

```rust
// src/lib.rs:8-17
pub mod mvvm;
pub mod sxml;
pub use mvvm::{Command, DisplayProperty, Member, Observable, Subscription, ViewModel};
pub mod visuals;
#[cfg(any(feature = "skia-gl", feature = "headless-test"))]
mod view_host;

#[cfg(feature = "headless-test")]
pub use view_host::{
```

Mirror the conditional public export for the macro and keep the trait export available in every build. The current test self-alias at `src/lib.rs:1-2` is the anchor for derive expansion inside the library. Research explains why same-package examples require an absolute `::slate_ui` path for the locator's `Itself` case.

### SXML command dispatch, name validation, and migration fixtures

```rust
// src/sxml/parser.rs:164-170
    attribute: &Property,
    target: &str,
) -> Result<std::rc::Rc<dyn crate::DisplayProperty>, ConstructionError> {
    match self.member(attribute, target, "Binding", "property")? {
        crate::Member::Property(property) => {
            self.properties.push(property.clone());
            Ok(property)
```

Use this result type shape for `Bindings::command` at lines 179–191. Preserve the command-kind match and token-located errors. The parser trims the expression, strips outer braces, uses `.split_whitespace()`, rejects braces within the member token, then forwards the name unchanged at lines 199–218. Attribute decoding precedes that lookup at `src/sxml/parser.rs:450-459`. XML character validation is in `src/sxml/parser/syntax.rs:4-6,25-61`. These boundaries define the derive's exact, case-sensitive name rules, including legal punctuation and Unicode whitespace rejection. `BoundView::subscribe` at parser lines 228–235 retains the existing property observation path.

At `src/components/button.rs:3-11`, store the owned command. At lines 100–110 retain the activation gate and cancellation reset.

```rust
// src/components/button.rs:100-107
PointerEvent::PrimaryUp(x, y) => {
    let activate = self.armed && self.contains(x, y);
    self.armed = false;
    self.pressed = false;
    if activate {
        self.command.invoke()
    }
}
```

Change the constructor in its unit fixture at lines 233–242. Migrate the parser fake command at `src/sxml/parser/tests.rs:346-359` and the fake-surface delegated command at `src/application/binding_tests.rs:310-329` to owned handles. Keep the parser table's diagnostic assertions at lines 436–456. Update the retained example pointer test at `examples/retained_counter.rs:572-585`, where a counting closure replaces the model's command.

### Derived and handwritten consumers

```rust
// examples/retained_counter/model.rs:20-28
impl ViewModel for CounterModel {
    fn resolve(&self, name: &str) -> Option<Member> {
        match name {
            "value" => Some(Member::Property(Rc::new(self.value.clone()))),
            "increment" => Some(Member::Command(self.increment.clone())),
            _ => None,
        }
    }
}
```

This match is the expansion's behavioral analog. Build it from marked fields only, using field-role conversion and one lookup namespace. Keep the retained example's closure over the observable clone and saturation behavior at lines 9–16 and 30–49. The SXML contract is visible at `examples/retained_counter/bound_counter.sxml:7-8`. Keep the handwritten match at `examples/counter/view_model.rs:31-39`, with the command storing an owned handle at lines 5–27. `examples/counter/tests.rs:19-35,68-108` exercises both direct member resolution and SXML behavior through the public crate.

Use public imports like those at `tests/headless_counter.rs:8-15` for `tests/view_model_derive.rs`. Reuse the handwritten test's pattern of matching `Member` variants, invoking the returned handle, inspecting the source state, and loading real SXML for an explicit punctuation override. Verify derived behavior for privately opted-in fields, public ignored fields, unit and empty lookups, raw identifiers, case, generics with original bounds, and owned property and command identity. `tests/headless_counter.rs:1-16,63-192` already imports the real model and verifies recorded frames, click, cancellation, external writes, idle-zero work, and recovery after rejected replacement. Its Cargo gate can carry the derive dependency for that imported example.

### Cargo, CI, launch commands, and guide

```toml
# Cargo.toml:17-20
[[test]]
name = "headless_counter"
path = "tests/headless_counter.rs"
required-features = ["headless-test"]
```

Copy the manifest's existing `required-features` pattern for the retained example and derive integration test. Scope the public headless test to `derive,headless-test`. Use the optional-dependency convention at root lines 22–26 for the path derive package and keep the default feature list at lines 12–15 graphics-only. Use the existing locked crate entries recorded in research when resolving the shared lock. Explicitly select the macro package and alias fixture in CI, keeping the root package as the workspace default so feature-off checks establish isolation.

```yaml
# .github/workflows/rust.yml:15-22
    - name: Run all target tests
      run: cargo test --locked --all-targets --verbose
    - name: Test public headless fixture without graphics
      run: cargo test --locked --no-default-features --features headless-test --test headless_counter --verbose
    - name: Check release without graphics or test support
      run: cargo check --locked --release --no-default-features --lib --example retained_counter
    - name: Check default release without test support
      run: cargo check --locked --release --lib
```

Keep the locked split between desktop-feature, graphics-free, and release invocations. Use `derive,headless-test` for all-target and headless-counter coverage, and the handwritten `counter` example for the graphics-free release check with derive disabled. Add the separate derive doctest, macro package, public derive test, and alias package invocations from validation.

```python
# tests/e2e/retained_counter_windows.py:49-52
def build_example():
    result = subprocess.run(["cargo", "build", "--locked", "--example", "retained_counter",
                             "--message-format=json-render-diagnostics"],
                            cwd=ROOT, check=True, stdout=subprocess.PIPE, text=True)
```

Add `"--features", "derive"` to these build arguments. Preserve default graphics and JSON artifact selection at lines 53–57. Update the unattended command in the harness help at line 494 to include the feature selection used by CI. The harness launches foreground windows and moves the physical cursor. Validation for this change is source inspection.

Follow `ReadMe.md:5-80` for the sequence from running the example to explaining model, view, binding, invocation, and Rust tests. Lead with the retained derived example and its SXML, show opt-in installation and annotated fields, and link the service-backed handwritten model. Update the obsolete constructor snippet at lines 58–68 and reconcile the run, release, and verification flags at lines 120–134 and 182–201 with Cargo and CI.

## Shared Patterns

- **Owned value delivered once per lookup.** Copy the type-erased property handle in `src/mvvm.rs:109-116` and subscriber retention in `src/sxml/parser.rs:166-170,228-235`. Share the state across resolved handles.
- **Actionable errors at the originating input.** Use the diagnostic shape in `src/sxml/parser.rs:179-218` and substring assertions in `src/sxml/parser/tests.rs:436-456`. The derive reports spans for the invalid declaration and both declarations of a duplicate where available.
- **Unattended test assertions use public Rust API and recorded frames.** Use `tests/headless_counter.rs:63-106` and `examples/counter/tests.rs:68-108` as the acceptance pattern. Native testing requires cases and timing agreed with the user under `AGENTS.md:9-11`.

## No Analog Found

| Target | Role | Data flow | Planning reference |
|---|---|---|---|
| Proc-macro implementation, diagnostic unit fixtures, and compiler-rejection doctests | utility, test | transform | No tracked local procedural derive or compiler-failure suite. Use research's derive-input, span, ownership, and hygiene patterns. Preserve the generated match shown above. Place compile-fail cases in the derive-gated public documentation and pair them with successful consumer coverage. |
| Renamed dependency package | config, test | request-response | No tracked workspace consumer tests a manifest alias. Use research's nonpublishable fixture with a hyphenated alias, graphics defaults disabled, and only the Cargo-visible alias in Rust. Reuse the direct member resolution and invocation assertions from `examples/counter/tests.rs:19-35`. |

## Metadata

Source search covered tracked root manifests, runtime MVVM and SXML, components, examples, integration and native tests, CI, and the consumer guide. Analog paths were checked against Git's tracked file list.
