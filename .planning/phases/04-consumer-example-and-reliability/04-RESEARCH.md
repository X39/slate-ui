# Phase 4: Consumer Example and Reliability - Research

**Researched:** 2026-12-02
**Domain:** Rust example consumption, first-use documentation, recoverable failure contracts, and panic-boundary auditing
**Confidence:** HIGH

<user_constraints>
## User Constraints (from CONTEXT.md)

### Locked Decisions
- D-01: Lead with a quickstart. Show launch and activation before a source trace and a reproducible binding typo and repair.
- D-02: Reuse the retained_counter Cargo example and existing checkout. Preserve the existing theory discussion as historical design context.
- D-03: Verify supported failure outcomes, record concrete panic boundaries, and add focused tests or fixes wherever current evidence falls short.

### the agent's Discretion
None stated in CONTEXT.md.

### Deferred Ideas (OUT OF SCOPE)
None stated in CONTEXT.md.
</user_constraints>

<phase_requirements>
## Phase Requirements

| ID | Description | Research Support |
|----|-------------|------------------|
| USE-01 | A developer can follow the repository's example instructions from the existing checkout, run the counter, and trace the SXML, public trait implementation and changing Rust value. | Use the exact locked launch command, put it before the historical theory, then trace `counter.sxml` → application factories and `Component` implementation → `CounterModel` → bound command/update → retained host. The current README has no launch quickstart. [VERIFIED: ReadMe.md:1-6,115-123] [VERIFIED: examples/counter.sxml:1-9] [VERIFIED: examples/retained_counter/model.rs:1-27] [VERIFIED: examples/retained_counter/view.rs:283-368,371-410] [VERIFIED: examples/retained_counter.rs:167-205] |
| REL-01 | Regression tests exercise invalid documents, binding failures, unavailable surfaces and stale window state on the supported path. Recoverable cases return the documented outcome without unwinding. Any remaining reachable panic assumption on that path has a recorded reason. | Existing tests already cover each failure family, but they are distributed and do not state one supported-path/no-unwind contract. Add a focused reliability matrix, retain the native checks, and document the three internal invariant unwrap/expect sites plus application-supplied callback and native-backend boundaries. [VERIFIED: src/sxml/parser/tests.rs:367-455] [VERIFIED: src/application/replacement_tests.rs:87-152] [VERIFIED: src/application.rs:564-593,632-671,695-722,724-864] [VERIFIED: src/application/binding_tests.rs:154-308] [VERIFIED: tests/e2e/retained_counter_windows.py:400-478] |
</phase_requirements>

## Summary

Phase 4 should package and prove the system that already exists, not introduce another sample or dependency. The normal consumer command is `cargo run --locked --example retained_counter`; Cargo documents that `--example` selects that example target and `--locked` refuses dependency-resolution changes. The example is a separate crate target that imports `slate_ui` through public exports, embeds `examples/counter.sxml`, creates the Skia surface, and mounts the bound view. The build half of that command succeeded in this checkout on the current Windows MSVC toolchain. [CITED: https://doc.rust-lang.org/cargo/commands/cargo-run.html] [VERIFIED: examples/retained_counter.rs:1-17,92-205] [VERIFIED: src/lib.rs:4-23] [VERIFIED: `cargo build --locked --example retained_counter`, run 2026-12-02]

The code already returns typed outcomes for document, binding, surface, event-loop and stale-handle failures. Initial-load failures exit non-zero after printing the error; replacement-load failures print the error while preserving the previous mount; zero drawable size suspends rather than failing; resize/presentation failures mark the surface terminal; stale public handles return `StaleWindowHandle`; unknown and late native events are harmless. These distinctions need to be written down because “recoverable” does not mean “continue rendering after every error.” [VERIFIED: examples/retained_counter.rs:137-205] [VERIFIED: src/application.rs:27-55,149-280,319-396] [VERIFIED: src/window.rs:176-231,253-360] [VERIFIED: src/application.rs:724-864]

The main gap is explicit reliability evidence. `cargo test --locked --all-targets` currently passes 51 library tests and 13 example tests, while the feature-free public boundary passes 23 library and 13 example tests. Those suites cover the required behaviors, but there is no consolidated no-unwind contract and no consumer-facing panic-boundary section. Add a small focused test module that runs the pure fake-surface/parser/stale-handle cases through `std::panic::catch_unwind` as a test oracle, while keeping production failures `Result`-based. Rust explicitly says `Result` is appropriate for regular failure and that `catch_unwind` does not catch aborting panics or every foreign exception. [VERIFIED: Cargo test commands run 2026-12-02] [CITED: https://doc.rust-lang.org/std/panic/fn.catch_unwind.html]

**Primary recommendation:** Add a quickstart-and-trace section plus a supported failure/panic-boundary section to `ReadMe.md`, then add one focused reliability contract test over existing production paths; do not add a package, alternate sample, or production panic-catching layer.

## Project Constraints (from AGENTS.md)

- Reuse this checkout. Do not create a worktree or duplicate project directory without explicit permission for that specific copy. [VERIFIED: AGENTS.md, “Working in this checkout”]
- Do not create or propose a Podman machine, VM, or equivalent environment unless explicitly instructed. [VERIFIED: AGENTS.md, “Working in this checkout”]
- If a GPG-signed commit times out, retry with `git commit --no-gpg-sign`; this phase research was explicitly requested without a commit. [VERIFIED: AGENTS.md, “Working in this checkout”]
- Exercise public component traits from an application target outside the library, keep the view model usable in an ordinary Rust test, return actionable diagnostics for recoverable input/binding/backend errors, preserve the mounted view across updates, and measure idle/update work. [VERIFIED: AGENTS.md, “Project”]

## Architectural Responsibility Map

| Capability | Primary Tier | Secondary Tier | Rationale |
|------------|--------------|----------------|-----------|
| Quickstart and source trace | Consumer documentation | Cargo example target | Documentation owns the ordered first-use path; the existing example is the executable truth behind it. [VERIFIED: ReadMe.md:1-123] [VERIFIED: examples/retained_counter.rs:92-205] |
| SXML and binding validation | Application/library boundary | Retained window host | `SlateContext` constructs and validates the whole candidate before `AppWindow` publishes it. [VERIFIED: src/sxml/parser.rs:322-365,367-535] [VERIFIED: src/application.rs:244-280] |
| Counter state and command | Consumer/application crate | Library MVVM contracts | The example owns `CounterModel`; the library supplies public `Observable`, `Command`, `Member`, and `ViewModel`. [VERIFIED: examples/retained_counter/model.rs:1-27] [VERIFIED: src/lib.rs:8-10] |
| Window/surface failure policy | Desktop host/backend | Example process boundary | `App`/`AppWindow` convert backend failures into typed errors and terminal state; `main` prints the final error and exits non-zero. [VERIFIED: src/application.rs:149-240,304-396] [VERIFIED: src/window.rs:205-231,253-360] [VERIFIED: examples/retained_counter.rs:198-205] |
| Reliability verification | Rust test targets | Native Windows E2E | Fake surfaces give deterministic failure injection; the native harness proves the actual executable and desktop lifecycle. [VERIFIED: src/application.rs:404-864] [VERIFIED: tests/e2e/retained_counter_windows.py:31-48,315-478] |

## Standard Stack

No new package should be installed in Phase 4. Use the repository's existing locked stack and standard library test facilities. [VERIFIED: Cargo.toml:12-28] [CITED: https://doc.rust-lang.org/std/panic/fn.catch_unwind.html]

### Core

| Library/tool | Version | Purpose | Why Standard Here |
|--------------|---------|---------|-------------------|
| Rust/Cargo | 1.93.0-nightly in this environment | Build, run and test the example | This is the verified local toolchain; the repository does not declare a minimum `rust-version`, so do not turn this observed version into a support floor. [VERIFIED: `rustc -vV`, `cargo --version`, run 2026-12-02] [ASSUMED: minimum supported Rust version is intentionally unspecified] |
| `slate-ui` | `0.1.0`, edition `2018` | Public UI/MVVM/SXML contracts | The example imports the library as a consumer crate target. [VERIFIED: Cargo.toml:1-5] [VERIFIED: examples/retained_counter.rs:10-17] |
| `skia-safe` | `0.80.1` with default + `gl` features | Desktop text and OpenGL rendering | This is the existing backend selected by the default `skia-gl` feature. [VERIFIED: Cargo.toml:12-20] |
| `winit` / `glutin` / `glutin-winit` | `0.30.5` / `0.32.1` / `0.5.0` | Window/event loop and GL surface | These are the existing manifest versions behind the supported example path. [VERIFIED: Cargo.toml:19-23] |
| `fast-xml` | `0.23.1` | Event parsing under Slate UI's validating SXML layer | Keep the current parser; Phase 4 documents and tests its outcomes rather than replacing it. [VERIFIED: Cargo.toml:28] [VERIFIED: src/sxml/parser.rs:1-6,367-535] |
| `std::panic::catch_unwind` | Standard library | Test-only no-unwind oracle | Use only around deterministic pure-Rust failure probes; regular failures remain `Result` values. [CITED: https://doc.rust-lang.org/std/panic/fn.catch_unwind.html] |

### Supporting

| Tool | Version | Purpose | When to Use |
|------|---------|---------|-------------|
| Python | `3.11.9` available | Native Windows E2E harness | Only for the optional/phase-gate desktop suite, not for launching the counter. [VERIFIED: Python version probe, 2026-12-02] [VERIFIED: tests/e2e/retained_counter_windows.py:1-13] |
| Pillow | `12.1.1` available | Screenshot and glyph assertions | Only in `tests/e2e/retained_counter_windows.py`. [VERIFIED: Pillow version probe, 2026-12-02] [VERIFIED: tests/e2e/retained_counter_windows.py:12-13] |

### Alternatives Considered

| Instead of | Could Use | Tradeoff |
|------------|-----------|----------|
| Existing `retained_counter` Cargo example | New workspace consumer crate | Rejected by locked D-02 and unnecessary: the existing example is already compiled as a consumer target using public exports. [VERIFIED: 04-CONTEXT.md, D-02] [VERIFIED: examples/retained_counter.rs:1-17] |
| Focused standard-library no-unwind tests | Production `catch_unwind` wrapper | Rejected: Rust documents `Result` as the regular-failure mechanism and warns that `catch_unwind` is not a general try/catch and cannot cover aborts. [CITED: https://doc.rust-lang.org/std/panic/fn.catch_unwind.html] |
| Existing SXML parser and fake-surface harness | A new parser/error framework or native fault injector | Rejected: current production paths already expose deterministic injection seams and located diagnostics. [VERIFIED: src/sxml/parser/tests.rs:367-455] [VERIFIED: src/application.rs:404-524,632-864] |

**Installation:** none. Build from the existing lockfile:

```powershell
cargo build --locked --example retained_counter
```

This command passed in the checkout on 2026-12-02. [VERIFIED: command run 2026-12-02]

**Version verification:** `cargo metadata --locked --format-version 1` resolved the manifest to `skia-safe 0.80.1`, `skia-bindings 0.80.0`, `glutin 0.32.1`, and `winit 0.30.5` on 2026-12-02. The manifest's exact relevant declarations are: [VERIFIED: Cargo.toml:18-23] [VERIFIED: cargo metadata command run 2026-12-02]

```toml
skia-safe = { version = "0.80.1", optional = true, features = ["default"] }
glutin-winit = { version = "0.5.0", optional = true, features = ["default"] }
glutin = { version = "0.32.1", optional = true, features = ["default"] }
winit = {version = "0.30.5"}
```

## Package Legitimacy Audit

Not applicable: Phase 4 should install no external package. All recommended crates are already declared and locked in the repository. [VERIFIED: Cargo.toml:12-28] [VERIFIED: 04-CONTEXT.md, D-02]

## Architecture Patterns

### System Architecture Diagram

```text
Developer in existing checkout
  │
  ├─ cargo run --locked --example retained_counter
  │       │
  │       ├─ argument/file error ───────────────► stderr + FAILURE exit
  │       │
  │       └─ AppBuilder / SkiaRenderer::create
  │               │
  │               ├─ surface/event-loop error ─► typed error + event-loop exit
  │               │
  │               └─ counter_context + embedded counter.sxml
  │                       │
  │                       ├─ SXML/binding error ─► located SxmlError
  │                       │                         initial: FAILURE exit
  │                       │                         replacement: retain old mount
  │                       │
  │                       └─ retained AppWindow mount
  │                               │
  │                         native pointer input
  │                               ▼
  │                         Button command
  │                               ▼
  │                    CounterModel.value Observable
  │                               ▼
  │                     BindingWake → layout/redraw
  │                               ▼
  └────────────────────── retained updated view
```

The diagram follows the production startup, binding, input and update paths; no duplicate implementation is needed for Phase 4. [VERIFIED: examples/retained_counter.rs:95-205] [VERIFIED: examples/retained_counter/model.rs:9-27] [VERIFIED: src/application.rs:244-286,319-401] [VERIFIED: src/window.rs:86-174,308-360]

### Recommended Project Structure

```text
ReadMe.md                                      # quickstart, trace, failures, panic boundaries, then existing theory
examples/
├── counter.sxml                              # default bound document
├── retained_counter.rs                       # consumer entry point and process-level outcomes
└── retained_counter/
    ├── model.rs                              # public MVVM consumer
    ├── view.rs                               # public Component consumer and factories
    └── caption.rs                            # application-owned child component
src/
├── application.rs                            # host error/lifecycle policy and test includes
├── application/reliability_tests.rs          # recommended focused REL-01 contract matrix
├── sxml/parser.rs                            # located construction/binding diagnostics
└── window.rs                                 # retained state and terminal surface behavior
tests/e2e/retained_counter_windows.py          # actual Windows process/UI verification
```

All listed existing paths were opened during this research; `src/application/reliability_tests.rs` is a recommended new test-only file, not a current artifact. [VERIFIED: repository file inventory and source reads, 2026-12-02]

### Pattern 1: Documentation as an Executable Trace

**What:** Put the exact launch command first, describe the visible activation (`0` → click → `1`), then link the reader through the four source anchors in execution order. [VERIFIED: tests/e2e/retained_counter_windows.py:315-327]

**When to use:** For USE-01, because the reader must both run and understand the same checked-in sample. [VERIFIED: REQUIREMENTS.md, USE-01]

Recommended source trace:

1. `examples/counter.sxml` declares `Text="{Binding value}"` and `onClick="{Callback increment}"`. [VERIFIED: examples/counter.sxml:7-8]
2. `examples/retained_counter/view.rs` registers the application namespace and implements `Component` for `CounterRoot`. [VERIFIED: examples/retained_counter/view.rs:283-368,371-410]
3. `examples/retained_counter/model.rs` resolves the exact member names. The source values are quoted verbatim: `"value"` and `"increment"`. [VERIFIED: examples/retained_counter/model.rs:20-25]
4. `examples/retained_counter.rs` creates the window and calls `load_and_mount_bound`; `AppWindow` retains the root and turns an observable invalidation into a redraw. [VERIFIED: examples/retained_counter.rs:167-194] [VERIFIED: src/application.rs:259-286] [VERIFIED: src/window.rs:86-126]

### Pattern 2: Validate Before Publish

**What:** Fully parse and bind a candidate before replacing the current mount. [VERIFIED: src/application.rs:244-280]

**When to use:** Every initial/replacement document operation. This is why a bad replacement can report an error while the prior view remains usable. [VERIFIED: src/application/replacement_tests.rs:87-152] [VERIFIED: src/application/binding_tests.rs:154-202]

### Pattern 3: Typed Failure + Explicit Postcondition

**What:** A test should assert both the returned error and the state after it. Surface operations use the following exact vocabulary: [VERIFIED: src/abstraction.rs:41-47]

```rust
pub enum SurfaceOperation {
    CreateSurface,
    ResizeSurface,
    PresentFrame,
    CloseSurface,
}
```

Application errors use the following exact vocabulary: [VERIFIED: src/application.rs:26-33]

```rust
pub enum AppError {
    Sxml(SxmlError),
    EventLoop(EventLoopError),
    Surface(SurfaceError),
    StaleWindowHandle,
    WindowLimit,
}
```

Window lifecycle uses the following exact internal states: [VERIFIED: src/window.rs:5-12]

```rust
pub(crate) enum WindowState {
    Live,
    Closing,
    Vacant,
    Suspended,
    Failed,
}
```

**When to use:** In REL-01 tests and documentation, because an error name without its state postcondition is insufficient for a consumer. [VERIFIED: src/window.rs:205-231,253-360]

### Pattern 4: Test-Only No-Unwind Boundary

**What:** Wrap only deterministic pure-Rust failure probes with `catch_unwind(AssertUnwindSafe(...))`, assert that the outer result is `Ok`, then assert the inner `Result`/state. Do not add this wrapper to production. [CITED: https://doc.rust-lang.org/std/panic/fn.catch_unwind.html]

**When to use:** Invalid SXML, missing/wrong-kind bindings, fake unavailable surface, resize/present failure, stale handle and late-event probes. The native Skia/driver path remains a separate process/E2E boundary. [VERIFIED: src/sxml/parser/tests.rs:367-455] [VERIFIED: src/application.rs:564-593,632-671,724-864]

### Anti-Patterns to Avoid

- **A second sample or consumer workspace:** conflicts with D-02 and splits the source trace. [VERIFIED: 04-CONTEXT.md, D-02]
- **Catching panics in production and calling them recoverable:** `catch_unwind` cannot catch aborting panics or guarantee handling of foreign exceptions. [CITED: https://doc.rust-lang.org/std/panic/fn.catch_unwind.html]
- **Replacing the historical theory:** D-02 explicitly preserves it; add first-use material before `# The Theory`. [VERIFIED: 04-CONTEXT.md, D-02] [VERIFIED: ReadMe.md:1-6]
- **Treating all surface errors alike:** zero size is a reversible suspension, while resize and presentation failures are terminal for that surface. [VERIFIED: src/window.rs:253-282,328-360]
- **Using `cargo run` without `--example retained_counter`:** the package also declares a `slate-ui` binary, so the exact target selector is part of the quickstart contract. [VERIFIED: Cargo.toml:7-14] [CITED: https://doc.rust-lang.org/cargo/commands/cargo-run.html]

## Supported Failure Outcomes

The planner should turn this table into the consumer-facing reliability section and a focused regression matrix.

| Failure/input | Returned or process outcome | State after outcome | Current evidence |
|---------------|-----------------------------|---------------------|------------------|
| Unknown/duplicate/missing CLI argument or invalid `--set-on-portrait` integer | `run()` returns `Err`; `main` prints it and returns `ExitCode::FAILURE`. The exact CLI spellings in source are `"--set-on-portrait"`, `"--initial"`, and `"--replacement"`. [VERIFIED: examples/retained_counter.rs:102-132,198-205] | No supported mount is published. [VERIFIED: examples/retained_counter.rs:133-190] | Native test checks invalid integer forms. [VERIFIED: tests/e2e/retained_counter_windows.py:419-434] |
| Initial file read error | Path-prefixed `Err`, stderr, failure exit. [VERIFIED: examples/retained_counter.rs:167-179,198-205] | The event loop exits from the resumed callback failure. [VERIFIED: src/application.rs:371-377] | Add a focused CLI/process case if the guide documents this outcome; current native tests focus malformed/binding input. [VERIFIED: tests/e2e/retained_counter_windows.py:419-434,468-478] |
| Initial malformed/unknown SXML or binding failure | Located `SxmlError` formatted as `source:line:column: construct: reason`, then failure exit. [VERIFIED: src/sxml/parser.rs:43-60,336-365] [VERIFIED: examples/retained_counter.rs:167-205] | Candidate is not mounted. [VERIFIED: src/application.rs:259-280] | Parser and native initial-diagnostic cases exist. [VERIFIED: src/sxml/parser/tests.rs:367-455] [VERIFIED: tests/e2e/retained_counter_windows.py:419-434,468-478] |
| Replacement file/SXML/binding failure | Error is printed by the resize callback; process continues. [VERIFIED: examples/retained_counter.rs:137-165] | Previously mounted view and observers remain usable; no redraw/layout is scheduled by the rejection. [VERIFIED: src/application/replacement_tests.rs:87-152] [VERIFIED: src/application/binding_tests.rs:154-202] | Rust and native replacement tests exist. [VERIFIED: tests/e2e/retained_counter_windows.py:400-417,460-466] |
| Surface creation unavailable | `AppError::Surface(SurfaceError { operation: CreateSurface, ... })`; the example exits after printing the actionable diagnostic. [VERIFIED: src/application.rs:149-165,371-396] [VERIFIED: src/abstraction.rs:65-84] | No window slot is inserted. [VERIFIED: src/application.rs:843-864] | Fake creation failure and empty-config backend tests exist. [VERIFIED: src/application.rs:843-864] [VERIFIED: src/renderers/skia/renderer.rs:87-97,522-540] |
| Zero drawable size/minimize | `Ok(())`, not an error. [VERIFIED: src/window.rs:253-270,328-334] | State is `Suspended`; the retained root survives and positive restore relayouts/redraws it. [VERIFIED: src/window.rs:253-282] | Window and native lifecycle tests exist. [VERIFIED: src/window.rs:588-610] [VERIFIED: tests/e2e/retained_counter_windows.py:347-380,448-466] |
| Surface resize failure | `SurfaceError` with `ResizeSurface`. [VERIFIED: src/window.rs:272-277] | Observers detach; state becomes `Failed`; later mount/resize/redraw through the handle return stale/non-operable errors, but close is allowed. [VERIFIED: src/window.rs:180-203,253-282] [VERIFIED: src/application.rs:753-787] | Deterministic fake-surface test exists. [VERIFIED: src/application.rs:753-787] |
| Start/present failure | `SurfaceError` with `PresentFrame`. [VERIFIED: src/window.rs:328-359] | Observers detach; state becomes `Failed`; later frames are no-ops; close/destroy remains possible. [VERIFIED: src/window.rs:176-231,328-360] [VERIFIED: src/application.rs:632-671,724-751] | Deterministic fake-surface tests exist. [VERIFIED: src/application.rs:632-671,724-751] |
| Close failure | `SurfaceError` with `CloseSurface`. [VERIFIED: src/window.rs:205-230] | Surface ownership has already been taken; the closing slot can still be destroyed. [VERIFIED: src/window.rs:217-230] [VERIFIED: src/application.rs:660-671] | Fake close failure test exists. [VERIFIED: src/application.rs:660-671] |
| Stale public handle or exhausted generation | Public operations return `AppError::StaleWindowHandle`; exhausted slot is not reused. [VERIFIED: src/application.rs:173-197,225-234] | Replacement window is untouched. [VERIFIED: src/application.rs:564-593,695-722] | Both reuse and generation-exhaustion tests exist. [VERIFIED: src/application.rs:564-593,695-722] |
| Unknown/late native event | Handler returns `Ok(false)` or ignores the event. [VERIFIED: src/application.rs:319-368] | Other live windows and active count remain correct. [VERIFIED: src/application.rs:789-841] | Late-event test exists. [VERIFIED: src/application.rs:789-841] |

## Reachable Panic and Abort Assumptions

The production quickstart path contains no direct `panic!`, `todo!`, `unreachable!`, or `unimplemented!` macro after excluding test code, but macro-only search is not enough: three invariant unwrap/expect patterns and external/native boundaries remain. [VERIFIED: `rg` panic-like scan run 2026-12-02]

| Boundary | Concrete assumption | Why it remains / recommended treatment |
|----------|---------------------|----------------------------------------|
| Cursor conversion | `cursor_moved` stores `Some((x, y))` and immediately calls `self.logical_cursor().unwrap()`. [VERIFIED: src/window.rs:135-149] | Internal same-function invariant; consumer input cannot make the just-written `Option` be `None`. Record this reason. Replacing with an `if let` is cheap if the phase prefers zero production unwraps, but it does not close a currently reachable consumer failure. [VERIFIED: src/window.rs:135-149] |
| XML byte-to-text conversion | Start-tag names and text call `from_utf8(...).expect("source is UTF-8")`. [VERIFIED: src/sxml/parser.rs:421-424,498-503] | Public input is `&str`, so the original source is valid UTF-8; the assumption is that `fast-xml` returns borrowed slices from that source without introducing invalid bytes. Record it as a parser dependency invariant. [VERIFIED: src/sxml/parser.rs:336-380] |
| XML declaration iterator | `rest.next().unwrap()` follows a `peek().is_some_and(...)` for `encoding` and `standalone`. [VERIFIED: src/sxml/parser/syntax.rs:119-143] | Internal iterator invariant in one function; malformed declaration values return `ConstructionError` instead. Record or trivially rewrite if the team wants an unwrap-free supported parser path. [VERIFIED: src/sxml/parser/syntax.rs:119-143] |
| Consumer-supplied traits/callbacks | `Component::{measure, arrange, render, pointer}`, `ViewModel::resolve`, `DisplayProperty`, `Command`, factories, and surface implementations are invoked directly; the host does not catch a consumer panic. [VERIFIED: src/abstraction.rs:123-204] [VERIFIED: src/mvvm.rs:55-112] [VERIFIED: src/sxml/parser.rs:238-319] [VERIFIED: src/window.rs:129-132,308-360] | This is the normal Rust contract boundary: recoverable framework failures use `Result`; panics in application code are not converted into framework diagnostics. Document this explicitly. [CITED: https://doc.rust-lang.org/std/panic/fn.catch_unwind.html] |
| Skia/glutin/driver and FFI | The renderer calls native GL/Skia APIs and loads `glGetIntegerv` through an unsafe function-pointer transmute. [VERIFIED: src/renderers/skia/renderer.rs:386-518] | Rust `catch_unwind` cannot guarantee recovery from aborts or foreign exceptions. Keep this as a process/backend boundary; verify ordinary returned backend errors with fake/native tests. [CITED: https://doc.rust-lang.org/std/panic/fn.catch_unwind.html] |
| Test assertion code | Numerous test-only `unwrap`, `assert!`, and deliberate `panic!` sites fail the test when expectations are violated. [VERIFIED: `rg` panic-like scan run 2026-12-02] | These are oracles, not consumer production paths. Do not list them as framework panic assumptions. [VERIFIED: examples/retained_counter/model.rs:30-48] [VERIFIED: src/application.rs:404-864] |

## Don't Hand-Roll

| Problem | Don't Build | Use Instead | Why |
|---------|-------------|-------------|-----|
| Dependency reproducibility | Custom lockfile/version checker | Cargo `--locked` | Cargo already errors if the lockfile is missing or would change. [CITED: https://doc.rust-lang.org/cargo/commands/cargo-run.html] |
| XML parsing/diagnostic offsets | Another XML tokenizer or regex validator | Existing `SlateContext` + `fast-xml` validation layer | It already covers encoding, XML subset rules, namespaces, location mapping and construction errors. [VERIFIED: src/sxml/parser.rs:336-535] [VERIFIED: src/sxml/parser/syntax.rs:1-145] |
| Panic-as-error conversion | Production try/catch abstraction | Existing `Result`/`AppError`/`SurfaceError`; `catch_unwind` only in focused tests | Regular failures are already typed, and panic catching cannot cover aborting/foreign failures. [VERIFIED: src/application.rs:26-55] [VERIFIED: src/abstraction.rs:41-91] [CITED: https://doc.rust-lang.org/std/panic/fn.catch_unwind.html] |
| Native failure injection | Driver sabotage or second backend | Existing `FakeSurface` and production `App`/`AppWindow` methods | The harness deterministically injects create/start/resize/present/close errors through the same host path. [VERIFIED: src/application.rs:404-524,632-864] |
| Documentation sample | New toy counter snippets | Link and quote the existing checked-in SXML/model/view/entry point | D-02 requires one source of truth. [VERIFIED: 04-CONTEXT.md, D-02] |

**Key insight:** Phase 4 should consolidate and explain existing contracts. A second implementation would create divergence precisely where the requirement asks a new consumer to trace one supported path. [VERIFIED: 04-CONTEXT.md, D-01 to D-03]

## Common Pitfalls

### Pitfall 1: Launching the Wrong Target

**What goes wrong:** `cargo run` selects the package binary, while the required sample is the `retained_counter` example. [VERIFIED: Cargo.toml:7-14] [CITED: https://doc.rust-lang.org/cargo/commands/cargo-run.html]

**How to avoid:** Make `cargo run --locked --example retained_counter` the first copyable command and repeat it in troubleshooting. [CITED: https://doc.rust-lang.org/cargo/commands/cargo-run.html]

### Pitfall 2: Using the Feature-Free Mode as a Launch Command

**What goes wrong:** With `skia-gl` disabled, the example's `main` is intentionally empty, so `--no-default-features` proves the public headless boundary but does not open a window. [VERIFIED: examples/retained_counter.rs:92-96]

**How to avoid:** Separate “run the app” from “test the public/headless model and component boundary.” [VERIFIED: `.github/workflows/rust.yml`:15-18]

### Pitfall 3: Calling Every Surface Outcome Recoverable in the Same Way

**What goes wrong:** A reader may expect rendering to continue after resize/presentation failure, although those failures transition to `Failed`; conversely, minimize/zero size is a normal `Suspended` state. [VERIFIED: src/window.rs:253-282,328-360]

**How to avoid:** Document both the returned error and postcondition from the failure matrix above. [VERIFIED: src/application.rs:724-787]

### Pitfall 4: Claiming “No Panic” from a Macro Grep

**What goes wrong:** `expect`, `unwrap`, user callbacks and native/FFI aborts are missed. [VERIFIED: src/window.rs:135-149] [VERIFIED: src/sxml/parser.rs:421-424,498-503] [VERIFIED: src/sxml/parser/syntax.rs:119-143] [VERIFIED: src/renderers/skia/renderer.rs:386-518]

**How to avoid:** Publish the boundary inventory and verify only the stated recoverable cases with no-unwind tests. [CITED: https://doc.rust-lang.org/std/panic/fn.catch_unwind.html]

### Pitfall 5: Making Python/Pillow Look Required for First Use

**What goes wrong:** The native E2E prerequisites are mistaken for runtime prerequisites. [VERIFIED: ReadMe.md:115-123]

**How to avoid:** Put Rust/Cargo/Windows build prerequisites in quickstart; put Python/Pillow under “optional verification.” [VERIFIED: tests/e2e/retained_counter_windows.py:1-13]

### Pitfall 6: Demonstrating the Typo by Dirtying the Canonical SXML

**What goes wrong:** The reader can leave `examples/counter.sxml` modified and then mistake the resulting failure for a build problem. [ASSUMED]

**How to avoid:** Copy the document to a temporary path, change only `Callback increment` to `Callback incremnt`, run `--initial <temp-file>` to see the located diagnostic, repair the spelling, rerun, then delete the temporary file. The native suite already proves this exact typo and diagnostic. [VERIFIED: tests/e2e/retained_counter_windows.py:400-417]

### Pitfall 7: Inventing a Minimum Rust Version

**What goes wrong:** There is no `rust-version` in the package manifest and no checked-in toolchain file, so an asserted minimum would rest on absent metadata. [VERIFIED: Cargo.toml:1-28 and repository file inventory, 2026-12-02]

**How to avoid:** State the verified environment and required host/target, not an untested minimum. [ASSUMED: a formal MSRV is outside Phase 4 unless the user chooses one]

## Code Examples

### Quickstart

```powershell
cargo run --locked --example retained_counter
```

Cargo's documented semantics are: `--example retained_counter` selects the example target and `--locked` requires the existing lockfile resolution. [CITED: https://doc.rust-lang.org/cargo/commands/cargo-run.html]

Expected activation: the window initially shows `0`; one complete primary click on “Increment counter” shows `1` on the same window. [VERIFIED: tests/e2e/retained_counter_windows.py:315-327]

### Headless Public-Consumer Check

```powershell
cargo test --locked --no-default-features --lib --example retained_counter
```

This command passed 23 library and 13 example tests on 2026-12-02; it exercises the model, public component boundary, parser and binding diagnostics without requiring the Skia window feature. [VERIFIED: command run 2026-12-02] [VERIFIED: examples/retained_counter.rs:92-96]

### Full Locked Regression

```powershell
cargo test --locked --all-targets
```

This command passed 51 library and 13 example tests on 2026-12-02. [VERIFIED: command run 2026-12-02]

### Native Windows Gate

```powershell
python tests/e2e/retained_counter_windows.py -v
```

Run this only on an unlocked visible Windows desktop with Python 3 and Pillow. The current harness builds the locked example, launches its executable, scopes window lookup to its PID, drives input/resizes/minimize/restore, checks diagnostics and asserts clean exit. [VERIFIED: tests/e2e/retained_counter_windows.py:1-48,138-478]

## State of the Art

| Old/currently visible approach | Phase 4 approach | Impact |
|--------------------------------|------------------|--------|
| README opens with project/theory and only later documents the native E2E command. [VERIFIED: ReadMe.md:1-123] | Lead with launch/activation, source trace, typo/repair and supported outcomes; keep theory afterward. [VERIFIED: 04-CONTEXT.md, D-01 and D-02] | A first-time consumer reaches a running counter before design history. |
| Failure coverage is distributed across parser, host, window, example and native tests. [VERIFIED: src/sxml/parser/tests.rs:1-455] [VERIFIED: src/application.rs:404-864] [VERIFIED: tests/e2e/retained_counter_windows.py:400-478] | Add one named REL-01 matrix and document each postcondition. [VERIFIED: REQUIREMENTS.md, REL-01] | The planner/verifier can map every required failure family to one gate. |
| Existing tests fail naturally if code panics, but there is no explicit no-unwind assertion or panic-boundary record. [VERIFIED: `rg` search for `catch_unwind`, run 2026-12-02] | Add focused test-only `catch_unwind` probes and a boundary inventory, with abort/FFI limitations stated. [CITED: https://doc.rust-lang.org/std/panic/fn.catch_unwind.html] | “Recoverable without unwinding” becomes a visible contract rather than inference. |

**Deprecated/outdated:** The architecture/testing maps describe the pre-Phase-1 codebase and are stale for Phase 4; use current source and Phase 3 verification as the implementation baseline. [VERIFIED: `.planning/codebase/ARCHITECTURE.md` and `.planning/codebase/TESTING.md` frontmatter `last_mapped_commit: 6656129...`, compared with current source and git HEAD `a340073`, 2026-12-02]

## Assumptions Log

| # | Claim | Section | Risk if Wrong |
|---|-------|---------|---------------|
| A1 | [ASSUMED] Phase 4's documented and verified quickstart platform is Windows on the MSVC Rust target; other platforms are not claimed unsupported, only unverified by this research. | Environment / Open Questions | If cross-platform first-use support is required now, the plan needs additional environment and native verification tasks. |
| A2 | [ASSUMED] A formal minimum supported Rust version is outside Phase 4 because the manifest declares none. | Common Pitfalls / Open Questions | If an MSRV is required, the plan needs a toolchain matrix and likely dependency/version work. |
| A3 | [ASSUMED] A temporary copy is the preferred typo/repair tutorial so the canonical example remains clean. | Common Pitfalls | If maintainers prefer an intentionally checked-in broken fixture, documentation/test file structure changes. |

## Open Questions (RESOLVED)

1. **Is Windows/MSVC the only platform that Phase 4 should call “supported” for the quickstart?**
   - What we know: This research verified `x86_64-pc-windows-msvc`, the native suite is Windows-specific, and the milestone limits itself to the existing desktop backend. [VERIFIED: rustc target probe, tests/e2e/retained_counter_windows.py:1-13, REQUIREMENTS.md “Out of Scope”]
   - What's unclear: CI runs headless checks on Ubuntu, but no current native Linux UI run was performed. [VERIFIED: `.github/workflows/rust.yml`:9-18]
   - Recommendation: Say “verified on Windows/MSVC” and avoid negative claims about other targets. [ASSUMED]

2. **Does the project want to declare an MSRV?**
   - What we know: The package manifest has no `rust-version`, and the verified machine uses Rust/Cargo 1.93.0-nightly. [VERIFIED: Cargo.toml:1-28] [VERIFIED: toolchain probe, 2026-12-02]
   - What's unclear: The oldest compatible compiler was not tested; absent metadata cannot establish it. [ASSUMED]
   - Recommendation: Do not declare an MSRV in Phase 4; record only the verified environment. [ASSUMED]

3. **Should the three invariant unwrap/expect sites be rewritten or only documented?**
   - What we know: Each is guarded by a local type/control-flow invariant and is not reached through the current malformed-input tests. [VERIFIED: src/window.rs:135-149] [VERIFIED: src/sxml/parser.rs:421-424,498-503] [VERIFIED: src/sxml/parser/syntax.rs:119-143]
   - What's unclear: D-03 permits fixes where evidence falls short but does not require an unwrap-free codebase. [VERIFIED: 04-CONTEXT.md, D-03]
   - Recommendation: Prefer tiny rewrites where they improve the auditable boundary without obscuring logic; otherwise record the reason exactly in the README. [ASSUMED]

## Environment Availability

| Dependency | Required By | Available | Version / observation | Fallback |
|------------|-------------|-----------|-----------------------|----------|
| Rust/Cargo MSVC toolchain | Build/run/tests | ✓ | `rustc 1.93.0-nightly`, `cargo 1.93.0-nightly`, host `x86_64-pc-windows-msvc`. [VERIFIED: tool probes, 2026-12-02] | No tested fallback; do not infer an MSRV. [ASSUMED] |
| Visual C++ build tools/linker | Windows MSVC native link | ✓ | Visual Studio Community 2026 with VC x64/x86 component was found by `vswhere`. [VERIFIED: environment probe, 2026-12-02] | Install a compatible MSVC build-tools workload outside this plan if absent. [ASSUMED] |
| Interactive Windows desktop + OpenGL-capable driver | Visible counter/native E2E | ✓ for prior/current project verification; not re-launched during this research | The backend creates a native window and OpenGL/Skia drawable. [VERIFIED: src/renderers/skia/renderer.rs:99-181,281-376] [VERIFIED: 03-VERIFICATION.md:139-141] | Headless tests verify most logic but cannot replace visible/native acceptance. [VERIFIED: `.github/workflows/rust.yml`:15-18] |
| Network or populated Cargo/Skia caches | First build | ✓ in this checkout | `skia-safe 0.80.1` enables `binary-cache` by default; build succeeded with the existing cache/download path. [VERIFIED: exact cached `skia-safe-0.80.1/README.md` and Cargo.toml read 2026-12-02] [VERIFIED: build command run 2026-12-02] | Official rust-skia supports local prebuilt archive selection or source build. [CITED: https://github.com/rust-skia/rust-skia/blob/master/skia-bindings/README.md] |
| `curl` | Current upstream prebuilt Skia download | ✓ | `curl 8.23.0`. [VERIFIED: environment probe, 2026-12-02] | Existing downloaded artifacts/caches. [CITED: https://github.com/rust-skia/rust-skia/blob/master/README.md] |
| Python 3 | Native E2E; Skia source-build fallback | ✓ | `3.11.9`. [VERIFIED: environment probe, 2026-12-02] | Not needed for normal cached/prebuilt quickstart; required by the E2E script. [VERIFIED: tests/e2e/retained_counter_windows.py:1-13] |
| Pillow | Native E2E only | ✓ | `12.1.1`. [VERIFIED: environment probe, 2026-12-02] | Skip E2E only; no fallback provides equivalent screenshot/glyph evidence. [VERIFIED: tests/e2e/retained_counter_windows.py:12-13] |
| Clang/LLVM | Skia source-build fallback | ✓ | `clang 18.1.6` found; rustc reports LLVM 21.1.5. [VERIFIED: environment probe, 2026-12-02] | Prebuilt Skia binary cache. [CITED: https://github.com/rust-skia/rust-skia/blob/master/README.md] |
| Ninja | Skia source-build fallback | ✗ | Not on `PATH`; normal locked example build still succeeded, proving it is not required on the successful prebuilt/cached path. [VERIFIED: environment and build probes, 2026-12-02] | Prebuilt Skia binary cache; if source build is forced, install/provide Ninja per rust-skia docs. [CITED: https://github.com/rust-skia/rust-skia/blob/master/README.md] |

**Missing dependencies with no fallback:** None for the already successful locked quickstart build in this checkout. [VERIFIED: `cargo build --locked --example retained_counter`, run 2026-12-02]

**Missing dependencies with fallback:** Ninja is absent; the default `binary-cache` path allowed the build to succeed. A forced/full Skia source build would require the documented source-build prerequisites. [VERIFIED: environment/build probes, 2026-12-02] [CITED: https://github.com/rust-skia/rust-skia/blob/master/README.md]

## Validation Architecture

### Test Framework

| Property | Value |
|----------|-------|
| Framework | Built-in Rust test harness through Cargo; Python `unittest` + Pillow/Win32 for native E2E. [VERIFIED: Cargo test output and tests/e2e/retained_counter_windows.py:1-13,481-482] |
| Config file | No separate Rust test config; Cargo targets are defined by the manifest and source layout. CI is `.github/workflows/rust.yml`. [VERIFIED: Cargo.toml:1-28] [VERIFIED: `.github/workflows/rust.yml`:1-18] |
| Quick run command | `cargo test --locked --no-default-features --lib --example retained_counter` [VERIFIED: command passed 23 + 13 tests on 2026-12-02] |
| Full suite command | `cargo test --locked --all-targets` [VERIFIED: command passed 51 + 13 tests on 2026-12-02] |
| Native phase gate | `python tests/e2e/retained_counter_windows.py -v` on an unlocked desktop. [VERIFIED: tests/e2e/retained_counter_windows.py:1-13,481-482] |

### Phase Requirements → Test Map

| Req ID | Behavior | Test Type | Automated Command | File Exists? |
|--------|----------|-----------|-------------------|--------------|
| USE-01 | Locked example target builds from existing checkout | compile smoke | `cargo build --locked --example retained_counter` | ✅ existing example |
| USE-01 | Public model/component path works without native backend | unit/consumer target | `cargo test --locked --no-default-features --lib --example retained_counter` | ✅ existing |
| USE-01 | Launch, click, visible `0` → `1`, clean close | native E2E | `python tests/e2e/retained_counter_windows.py -v RetainedCounterTest.test_bound_click` | ✅ existing |
| USE-01 | Reader can follow quickstart/source trace/typo repair | docs/manual smoke | Follow README from clean checkout; run quickstart and typo repair | ❌ Wave 0 documentation gap |
| REL-01 | Invalid documents and binding failures return located outcomes and preserve replacement | unit + native E2E | `cargo test --locked --lib` (use individual name filters while developing) | ✅ distributed existing tests [VERIFIED: full library suite passed 2026-12-02] |
| REL-01 | Unavailable/create/resize/present/close surfaces return typed outcomes and terminal postconditions | unit/fake backend | `cargo test --locked --lib surface_failures_are_terminal_and_diagnostic_creation` plus full suite | ✅ distributed existing tests |
| REL-01 | Stale handle, exhausted generation and late native events are harmless/diagnostic | unit | `cargo test --locked --lib stale_handle_cannot_reach_reused_slot` plus full suite | ✅ existing |
| REL-01 | Required recoverable matrix explicitly completes without unwinding | unit contract | `cargo test --locked --lib reliability_contract -- --exact` (recommended name/path) | ❌ Wave 0 test gap |
| REL-01 | Actual process reports initial/replacement failures correctly | native E2E | `python tests/e2e/retained_counter_windows.py -v` | ✅ existing |

### Sampling Rate

- **Per task commit:** `cargo test --locked --no-default-features --lib --example retained_counter` [VERIFIED: command passed on 2026-12-02]
- **Per wave merge:** `cargo test --locked --all-targets` [VERIFIED: command passed on 2026-12-02]
- **Phase gate:** full Rust suite green, then native Windows suite green on an unlocked desktop, then manually follow the rendered README quickstart/trace/repair path. [VERIFIED: tests/e2e/retained_counter_windows.py:1-13] [ASSUMED: manual documentation smoke remains necessary]

### Wave 0 Gaps

- [ ] `ReadMe.md` — add prerequisites, exact quickstart, activation, source trace, reproducible typo/repair, supported outcomes, and panic boundaries before preserving the historical theory. [VERIFIED: ReadMe.md:1-123] [VERIFIED: 04-CONTEXT.md, D-01 to D-03]
- [ ] `src/application/reliability_tests.rs` (or equivalently named included test module) — consolidate the REL-01 matrix and explicitly assert no unwind around deterministic pure-Rust failure calls. [VERIFIED: existing include pattern at src/application.rs:428-438] [CITED: https://doc.rust-lang.org/std/panic/fn.catch_unwind.html]
- [ ] Add/extend a test for initial file-read failure if the README promises its exact process outcome; current native initial cases cover malformed SXML and wrong-kind binding, not a missing file. [VERIFIED: tests/e2e/retained_counter_windows.py:419-434,468-478]
- [ ] No framework install is needed. [VERIFIED: current test commands passed 2026-12-02]

## Security Domain

OWASP ASVS is designed for web applications/services, while Slate UI's supported path is a local desktop example with no authentication, sessions, remote access-control boundary, database, or cryptographic protocol. The directly relevant control family is canonical single-pass parsing/validation of developer-supplied SXML and safe handling of OS/backend events. [CITED: https://asvs.owasp.org/] [VERIFIED: examples/retained_counter.rs:95-205] [VERIFIED: src/sxml/parser.rs:336-535]

### Applicable ASVS Categories

| ASVS Category | Applies | Standard Control |
|---------------|---------|------------------|
| V2 Authentication | no | No identity/login surface exists on the example path. [VERIFIED: examples/retained_counter.rs:95-205] |
| V3 Session Management | no | No session or token state exists on the example path. [VERIFIED: examples/retained_counter.rs:95-205] |
| V4 Access Control | no | The example is a local process and exposes no authorization boundary. [VERIFIED: examples/retained_counter.rs:95-205] |
| V5 Input Validation (ASVS 4 label; ASVS 5 reorganizes validation/encoding) | yes | Parse SXML once, reject unsupported/malformed constructs with located diagnostics, validate bindings/types before publish, and preserve the prior mount on rejection. [VERIFIED: src/sxml/parser.rs:193-219,336-535] [VERIFIED: src/application.rs:244-280] [CITED: https://github.com/OWASP/ASVS/blob/master/5.0/en/0x10-V1-Encoding-and-Sanitization.md] |
| V6 Cryptography | no | The example path has no keys, encryption, signatures, or security tokens. [VERIFIED: examples/retained_counter.rs:95-205] |

### Known Threat Patterns for the Stack

| Pattern | STRIDE | Standard Mitigation |
|---------|--------|---------------------|
| Malformed/unsupported XML or binding expression causes partial publication | Tampering / Denial of Service | Validate the full candidate and all bindings before replacing the retained mount; return located `SxmlError`. [VERIFIED: src/sxml/parser.rs:336-535] [VERIFIED: src/application.rs:244-280] |
| Stale OS event or stale public handle targets a replacement window | Spoofing / Tampering | Resolve native IDs against live slots and require exact handle generation/state for public operations. [VERIFIED: src/application.rs:173-197,225-240,298-368] |
| Oversized/adversarial local SXML consumes memory | Denial of Service | Current example uses `read_to_string` with no size limit; treat input as developer-authored local files in this milestone or add an explicit size policy before claiming adversarial-file hardening. [VERIFIED: examples/retained_counter.rs:147-172] [ASSUMED: adversarial file hardening is out of current scope] |
| Driver/backend failure corrupts later rendering | Tampering / Denial of Service | Convert returned backend errors to `SurfaceError`, detach observers, mark the surface `Failed`, suppress later frames, and allow close/destroy. [VERIFIED: src/window.rs:205-231,253-360] |
| Consumer callback panics inside the event path | Denial of Service | Document as an application-code panic boundary; do not mislabel it as a recoverable framework failure or catch it generically in production. [VERIFIED: src/window.rs:129-132,308-360] [CITED: https://doc.rust-lang.org/std/panic/fn.catch_unwind.html] |

## Sources

### Primary (HIGH confidence)

- Current repository source opened directly: `Cargo.toml`, `ReadMe.md`, `examples/counter.sxml`, `examples/retained_counter.rs`, `examples/retained_counter/{model,view,caption}.rs`, `src/{lib,abstraction,application,window,mvvm}.rs`, `src/sxml/parser.rs`, `src/sxml/parser/syntax.rs`, `src/application/{replacement_tests,binding_tests}.rs`, `src/renderers/skia/renderer.rs`, `tests/e2e/retained_counter_windows.py`, and `.github/workflows/rust.yml`. [VERIFIED: file reads 2026-12-02]
- Commands run 2026-12-02: `cargo metadata --locked --format-version 1`; `cargo build --locked --example retained_counter`; `cargo test --locked --all-targets`; `cargo test --locked --no-default-features --lib --example retained_counter`; focused surface/stale/binding tests; environment/version probes. [VERIFIED: direct command output]
- [Cargo run command documentation](https://doc.rust-lang.org/cargo/commands/cargo-run.html) — target selection and `--locked` semantics. [CITED: official Rust documentation]
- [Rust `catch_unwind`](https://doc.rust-lang.org/std/panic/fn.catch_unwind.html) — test-oracle semantics and abort/foreign limitations. [CITED: official Rust documentation]
- Exact locally cached registry sources for `skia-safe 0.80.1` and `skia-bindings 0.80.0` — feature defaults, binary-cache and build-support behavior. [VERIFIED: Cargo registry sources read 2026-12-02]

### Secondary (MEDIUM confidence)

- [rust-skia project README](https://github.com/rust-skia/rust-skia/blob/master/README.md) — current prebuilt/source-build prerequisites. It is current upstream documentation, not frozen to `0.80.1`; exact feature defaults were cross-checked against the cached release source. [CITED: official project documentation]
- [rust-skia skia-bindings README](https://github.com/rust-skia/rust-skia/blob/master/skia-bindings/README.md) — prebuilt archive and source-build customization. [CITED: official project documentation]
- [OWASP ASVS 5.0 overview](https://asvs.owasp.org/) and [encoding/validation chapter](https://github.com/OWASP/ASVS/blob/master/5.0/en/0x10-V1-Encoding-and-Sanitization.md) — security applicability framing. [CITED: official OWASP documentation]

### Tertiary (LOW confidence)

- None used as authoritative evidence.

## Metadata

**Confidence breakdown:**
- Standard stack: HIGH — current manifest, lock resolution, exact cached crate source and successful commands were inspected. [VERIFIED: Cargo.toml:1-28; cargo metadata/build/test commands run 2026-12-02]
- Architecture: HIGH — traced directly through current example, parser, application, window and renderer source. [VERIFIED: source reads listed above]
- Failure outcomes: HIGH — production transitions and deterministic tests were both inspected; focused tests were rerun. [VERIFIED: Cargo focused/full test commands run 2026-12-02]
- Panic boundaries: HIGH for enumerated source sites, MEDIUM for native/foreign behavior because Rust explicitly limits what `catch_unwind` can guarantee. [VERIFIED: source scan 2026-12-02] [CITED: https://doc.rust-lang.org/std/panic/fn.catch_unwind.html]
- Cross-platform support: LOW — only Windows native behavior was verified in this research; this is kept as an explicit assumption/open question. [ASSUMED]

**Research date:** 2026-12-02
**Valid until:** 2027-01-01 for codebase-specific findings, or until any example/host/parser/backend change lands.

## Execution decisions

Resolved platform scope to the verified Windows native run and portable headless checks. Leave MSRV unspecified. Document guarded internal invariants and test recoverable public outcomes. A direct Rust test that asserts the returned error and subsequent state also fails on unwind. Run and name those tests for all four required families. The suggested catch_unwind wrapper adds no detection beyond those assertions.
