# Phase 3 — Bound Counter Interaction research

Researched 2026-12-01. Domain: single-threaded Rust MVVM in a retained native desktop UI. Confidence: HIGH for the baseline, MEDIUM for integration proposals.

<user_constraints>

## User Constraints

### Public MVVM contract
- D-03: MVVM is core to Slate UI. The owner delegated the notification mechanism after asking for a comparison with WPF-style property-changed notifications. Use a typed Observable<T> for stored properties. The setter owns change detection and notification. Keep model mutation and commands independent of native or renderer handles. — **Reversibility:** costly — replacing this changes the types and setters used by application authors.
- D-04: Bindings resolve SXML names when the view is built and retain the resolved property or command. The mounted binding owns a subscription whose lifetime ends on detach, replacement or close. Mutating a retained model after detach must be safe.

### Decided autonomously
- Release internal borrows before invoking external callbacks. Verify safe reentrant reads and subscription teardown.
- Exercise external model writes as well as button activation, unchanged counter writes, and idle frame counts. Exercise the actual counter through the native Windows test harness.

### Deferred Ideas

Two-way editing, generated property boilerplate, and cross-thread model mutation are outside this counter milestone.

Source: [VERIFIED: 03-CONTEXT.md:7-15,22-24].

</user_constraints>

## Summary

Keep the typed counter and its command in ordinary Rust. At SXML construction time, resolve a member into either a retained display-property adapter or a callable command. Attach a disposable observer to the mounted view. Let notifications mark layout dirty and wake the event loop. Arrange before drawing the next frame, including when a value changes width. A simple whole-root layout on change is appropriate to measure first. These are implementation recommendations derived from D-03/D-04 and the approved interaction and verification contract. [VERIFIED: 03-CONTEXT.md:7-17] [CITED: 03-UI-SPEC.md, Interaction and Verification]

The current atomic swap is the right boundary: `let candidate = registry.load(source_name, xml).map_err(AppError::Sxml)?;` precedes `window.mount(candidate);`. Close currently calls `return self.release_surface();` while destroy clears `self.root = None;`. End subscriptions when close starts and when programmatic mount replaces the root. Preserve a suspended window’s mount until restore. [VERIFIED: src/application.rs:230-251] [VERIFIED: src/window.rs:98-119,142-161]

## Architectural Responsibility Map

| Capability | Owner | Collaborator | Planned responsibility |
|---|---|---|---|
| Typed value and increment | Application model | Core public MVVM contracts | Store a typed integer, publish only actual changes, expose a command and resolve supported member names. |
| Binding diagnostics | SXML factory/loader | Model resolver | Parse the attribute’s decoded expression, check expected kind and return a located error before swapping the root. |
| Value display and interaction | Retained components | Application containers | Cache arranged text and hit rectangles. Route local pointer input through the same translations used to draw. |
| Lifecycle and redraw | Window host | Event-loop adapter | Own mount identity, input cancellation, dirty work and native redraw scheduling. Ignore stale wakeups. |
| Pixel proof and work counts | Windows harness and Rust recording tests | Actual example document and model | Exercise native messages, check pixels against independent glyphs, count events and construction at actual work sites. |

These assignments implement the approved design. [CITED: 03-UI-SPEC.md, Design System, Interaction and Verification]

## Project Constraints (from AGENTS.md)

Reuse the existing checkout. Specific permission is required for worktrees or duplicate directories. A Podman machine, VM or equivalent requires an explicit instruction, and must not be proposed. On signing timeout retry with `git commit --no-gpg-sign`. Exercise public traits from an application target outside the library, keep the model independently testable, return actionable errors and measure work on the retained sample. Follow roadmap outcomes and requirements, consult state and use the architecture and testing maps as historical baselines. [VERIFIED: AGENTS.md:3-26]

<phase_requirements>

## Phase Requirements

| ID | Description from REQUIREMENTS.md | Research support |
|---|---|---|
| MVVM-01 | A view-model author exposes a typed observable property and a command through public Rust contracts and can exercise both in a unit test with no UI or backend handles. | Typed observable, command and scoped-observation tests |
| MVVM-02 | SXML displays the initial bound property value and reflects a subsequent model-originated change without the application setting label text or remounting the view. | Eager resolution, retained source, dirty layout and external-write tests |
| MVVM-03 | One activation of the SXML button invokes its bound view-model command once. The resulting property change updates the visible text through the same binding. | Per-window pointer routing, half-open hit tests, independent call count and native glyph evidence |
| MVVM-04 | A missing property, missing command or incompatible binding produces a diagnostic that names the member and target in the view. | Attribute token, target-specific kind validation and conditional mount |
| PERF-01 | A repeatable check records layout or draw counts for the mounted example at idle and after a property change. Idling alone starts no new frames. A change updates the view without reparsing the document or rebuilding its root. | Event-driven recording test, deltas and OS paint separation |

[VERIFIED: .planning/REQUIREMENTS.md:26-29,35]

</phase_requirements>

## Standard Stack

| Existing tool | Evidence | Planning decision |
|---|---|---|
| Rust standard library | `Weak` does not keep its target alive. A `RefCell` borrow lasts until its guard is dropped. [CITED: https://doc.rust-lang.org/std/rc/struct.Weak.html] [CITED: https://doc.rust-lang.org/std/cell/struct.RefCell.html] | Model and callbacks stay on the owning thread. Use scoped ownership and short borrows. |
| winit | `name = "winit"`, `version = "0.30.5"`. [VERIFIED: Cargo.lock:2310-2312] | Use the locked window event and proxy APIs. |
| Skia | `name = "skia-safe"`, `version = "0.80.1"`. Current metrics use `self.font(scale).measure_str(text, None).0`. [VERIFIED: Cargo.lock:1599-1601] [VERIFIED: src/renderers/skia/renderer.rs:185-221] | Use the same face, baseline and measured advance as the caption for value and button. |
| XML reader | `name = "fast-xml"`, `version = "0.23.1"`. [VERIFIED: Cargo.lock:540-542] | Keep XML decoding and namespace resolution in the existing loader. |

No new package installation is proposed. Locked Windows dependencies were resolved with platform-filtered offline Cargo metadata and compiled in both test configurations. [VERIFIED: cargo metadata --filter-platform x86_64-pc-windows-msvc --offline --locked; Cargo test runs below]

## Architecture Patterns

### Observable and public model

1. Give the public observable a cloning getter and a setter with equality comparison. Store the new value before observing. A no-change write exits before dispatch. Give the application a handwritten member resolver returning a displayable property or a command. Keep the underlying typed getter/setter available directly. Use an owned, cloneable closure handle for a parameterless command. Start the sample at zero and use a defined integer increment at the representable boundary, e.g. saturating addition. [CITED: 03-CONTEXT.md, D-03 and D-04]
2. Return an RAII subscription. Store weak callbacks on the observable side. Let the guard own the live callback and unlink it on drop. Snapshot weak references during notification, release both registry and value guards, and upgrade each weak reference immediately before invoking it. This handles a listener reading the property or removing a later listener during delivery. An invalidation-only callback lets the view fetch the latest value during the next layout. [CITED: https://doc.rust-lang.org/std/rc/struct.Weak.html] [CITED: https://doc.rust-lang.org/std/cell/struct.RefCell.html]
3. Keep the native wake function outside the model. Bind on a per-load basis so different windows and replacements can use the same component registrations with different models. Build a candidate with inactive invalidation until published. Retain the successful subscription in the view; dropping a partly built candidate must release any guards it acquired. [VERIFIED: src/sxml/parser.rs:425-440, `element.finish()?;`] [CITED: 03-CONTEXT.md, D-04]

### Factory and diagnostic boundary

Preserve the static loader and registration entry points. Add a model-aware load entry point, providing a scoped build context to factories that need it. Keep literal Text handling for the caption. At a supported target, parse a complete brace expression with one directive and one member. Validate unknown directive, missing member, extra words or trailing content at that attribute. Report wrong directive or member kind in both directions. Reject an unknown member by naming the expected target, member, reason and correction. A marker on the attribute name is sufficient to locate the target. Preserve existing CRLF and Unicode column handling. The parser already creates `Property { name, value, token }` after decoding and later supplies `construct: error.token.spelling` and `reason: error.reason`. Its existing `check_binding` diagnoses `"reserved XML namespace binding"`. Keep that namespace check separate. [VERIFIED: src/sxml/parser.rs:229-243,317-332,452-459]

Use an explicit focused factory for the button. The current component module literally has `// mod button;`, and the counter factory currently requires `"expected a Zero child"`. Support the original two-child caption/registered-zero document and the new caption/bound-text/button document; reject unexpected children at their tokens. Keep the caption’s literal prefix-fitting behavior independent from bound-number overflow. [VERIFIED: src/components.rs:1-6] [VERIFIED: examples/retained_counter.rs:296-328] [CITED: 03-UI-SPEC.md, Design System and UI Considerations]

### Scheduling and teardown

Use one dirty flag for geometry/content and one pending wake marker per mount. On the first change, mark dirty and schedule a mount-targeted event, using an injectable queue in headless tests and winit’s proxy in production. Payload should contain only window handle and mount identity. Handle the pending event only if both still match. Handle a closed loop as benign teardown. Coalesce successive writes and arrange/read the latest model before presenting the retained tree. Keep OS redraw independent of dirtiness for cover/uncover. A click can invalidate paint for pressed feedback without recomputing layout. Never call present from the observer, inside the input handler, or on every idle tick. [VERIFIED: src/application.rs:96-104,211-219,294-305,336-336, `window.generation == handle.generation`, `WindowEvent::RedrawRequested`] [CITED: winit 0.30.5 src/event_loop.rs:548-570]

Cancel input on resize/scale change, minimize, replacement attempt, loss of focus and close. A rejected candidate keeps the original model and guard usable. Replacing successfully makes already-queued work for the old mount stale even though the window generation matches. Drop or disable the binding immediately on close, destroy and terminal surface failure. Keep the binding while suspended, suppress native frames there, and perform a fresh layout on positive restore. [VERIFIED: src/window.rs:98-110,133-160,204-224, `self.state = WindowState::Suspended;`, `self.state = WindowState::Failed;`] [CITED: 03-UI-SPEC.md, Interaction]

### Pointer and layout

In pinned winit, movement carries `position: PhysicalPosition<f64>` and the button event is `MouseInput { device_id: DeviceId, state: ElementState, button: MouseButton }`. Cache the latest position per window. On leave, mark position unknown and remove inside feedback while retaining the original press until release or cancellation. Normalize physical client coordinates with current scale once, then subtract the same parent translations that arrangement supplied to rendering. Missing position cannot arm or invoke. Give old components a default no-op input hook, or an optional object-safe capability reached through the boxed component, so old public implementors compile. Clear armed state before invoking a cloned command outside mutable callback storage. [VERIFIED: winit-0.30.5/src/event.rs:242-249,261-278] [CITED: 03-UI-SPEC.md, Interaction]

Use the approved rectangle and row priority directly. Text that changes must have its visible string, measured width and cached layout recomputed together; an old byte index in a new string is unsafe. The current render calls `&self.text[..self.visible_end]`. Store the complete arranged output string or an equally coherent snapshot. Draw and hit-test from the same arranged button rectangle. Give omitted children zero allocations and empty hit bounds. Exercise signed/two-digit values and the ellipsis at a size where it fits, then restore to full width. [VERIFIED: src/components/text_block.rs:35-97, `self.visible_end = end;`] [CITED: 03-UI-SPEC.md, Spacing Scale, Typography and UI Considerations]

### Data flow

```mermaid
flowchart TD
    XML[SXML plus model] --> Resolve[Resolve members and check target kinds]
    Resolve -->|error| Report[Return located diagnostic and keep current mount]
    Resolve -->|success| Mount[Publish root with scoped subscriptions]
    Mouse[Native press or release] --> Hit[Route using current arranged geometry]
    Hit -->|completed primary click| Command[Invoke resolved command once]
    Command --> Write[Set model value]
    External[External model write] --> Write
    Write -->|changed| Dirty[Mark current mount dirty and wake host]
    Dirty -->|matching active mount| Frame[Request native redraw]
    Mount --> Frame
    Frame --> Paint[Arrange if dirty and paint current model]
    OS[OS uncover or restore] --> Frame
```

## Don't Hand-Roll

| Problem | Reuse | Application |
|---|---|---|
| String-to-XML offsets | Attribute token and `Token::error` [VERIFIED: src/sxml/parser.rs:12-31,229-243, `pub fn error(&self, reason: impl Into<String>) -> ConstructionError`] | Return errors from the consuming factory; keep one diagnostic formatter. |
| Glyph sizing | `SkiaTextMetrics` [VERIFIED: src/renderers/skia/renderer.rs:185-221, `pub struct SkiaTextMetrics(sb::Typeface);`] | Use measured advance and baseline at current scale for button and value. |
| Window/input automation | Current PID-scoped window lookup, screenshot capture, independent font mask and timed predicate in Windows suite. [VERIFIED: tests/e2e/retained_counter_windows.py:62-137,158-208, `ImageGrab.grab`] | Run the compiled example; add a numeric matcher with negative controls and drive the same native window. |

## Common Pitfalls

- A rejected candidate can leave an observer behind even though it never drew. Test a valid property followed by a missing command. Verify previous root identity and callback count, then write to the candidate’s distinct retained model after rejection. [CITED: 03-CONTEXT.md, D-04]
- Avoid a false performance pass from a harness that simply never dispatches events. Exercise the production idle callback or scheduling seam for a fixed number of idle turns, drain all pending events, then write externally and demand the changed frame without an injected resize or synthetic redraw request. Instrument parser entry, root construction, layout, draw and finished frames at their real sites. Increment semantics must run once independently of frame coalescing. [CITED: .planning/REQUIREMENTS.md, PERF-01 and MVVM-03]
- Preserve the Phase 2 stock file in a static fixture before changing it. The native harness currently mutates `'<app:Zero/>'` and expects `7:6: app:Missing`; after changing the default document those substitutions could become no-ops. Run its static initial/replacement cases with that fixture and make each negative input demonstrably different from its source. Use separate numeric glyph assertions for the live bound default. [VERIFIED: tests/e2e/retained_counter_windows.py:263-287] [CITED: 03-UI-SPEC.md, Verification]

## Code Examples

The repository’s implemented vocabulary reference is the sample markup `<TextBlock Text="{Binding my_property}"/>` and `<Button onClick="{Callback on_button_clicked}"/>`. It documents the spellings; live dispatch is the Phase 3 deliverable. Use equivalent syntax for the new model’s value and increment members. [VERIFIED: src/samples/MyComponent.sxml:3-4]

The following pseudocode is a proposed test sequence, with proposed operation names. Use the actual mounted example and a queue that accepts the wake sent by its binding. [CITED: 03-UI-SPEC.md, Verification]

```text
mount_and_settle(counter_document, model)
baseline = observed_work()
advance_idle_turns_and_drain()
assert_zero_work_since(baseline)
model.value.set(model.value.get())
drain()
assert_zero_work_since(baseline)
model.value.set(42)
dispatch_requested_work_until_settled()
assert_last_recorded_value("42")
report_layout_draw_and_frame_deltas(baseline)
assert_no_new_parses_or_root_constructions(baseline)
```

## Validation Architecture

Run the focused Cargo tests during implementation, both complete configurations per integration wave, and the desktop suite after UI changes. Before Phase 3, `cargo test --locked --all-targets` passed 39 library and eight example tests. `cargo test --locked --no-default-features --lib --example retained_counter` passed 19 library and eight example tests in this checkout. [VERIFIED: Cargo commands run 2026-12-01]

| Requirement | Test placement and proposed quick command | Required assertion |
|---|---|---|
| MVVM-01 | New core model tests plus public example model tests, `cargo test --locked --no-default-features --lib --example retained_counter observable` | Typed reads, once per changed write, equal write, reentrant read and dropping a later callback in notification. Command works without window/renderer. |
| MVVM-02 | Real example recording test, `cargo test --locked --no-default-features --example retained_counter bound_value` | Initial zero, 9 to 10, external 42, contraction and restore. Verify retained child/root identities and geometry. |
| MVVM-03 | Example headless input and fake-host tests, `cargo test --locked --all-targets pointer` | Full press/release/cancel matrix, half-open edges, nested offsets, non-unit DPI, hidden button, per-window isolation and direct command count. |
| MVVM-04 | Loader/host tests, `cargo test --locked --lib binding` | Missing property, missing command, both mismatches, malformed expression, source/line/column, target, reason and correction. Failed replacement remains interactive. Successful replacement, direct mount and close unsubscribe. |
| PERF-01 | Example test, `cargo test --locked --example retained_counter work_counts -- --nocapture` | Print actual deltas including parse/build/layout/draw/frame. Settled idle and equal writes add zero work; an ordinary external change repaints with zero parse/build. Measure pointer paint and OS expose separately. |
| MVVM-02/03/04 native | Extend `python tests/e2e/retained_counter_windows.py -v` | Capture zero, primary click to one, external write to 42, translated click, release outside, refresh/restore and valid/invalid replacement. Require same native window and correct glyphs. |

Wave 0 gaps are the new cases above, their counters and a deterministic external-write trigger for the actual Windows example. A one-shot optional example argument can set the model on the first *portrait* resize via the existing `on_resized` callback. Use ordinary model setters only. Include a stationary-window external-write test in the event harness to distinguish observer scheduling from resize-induced painting. Keep the normal sample free of timers, hotkeys or extra controls. Verify focused filters actually execute the newly named tests. The previous native baseline reported five passing cases. [VERIFIED: examples/retained_counter.rs:416-444, `builder.on_resized`] [CITED: 02-VERIFICATION.md, Behavioral Spot-Checks]

## Environment Availability

Windows Rust/Cargo 1.93.0-nightly, Python 3.11.9 and Pillow 12.1.1 were available in the checkout environment. The existing lockfile compiled both supported Rust test modes. The desktop suite requires an unlocked interactive Windows desktop; run one native harness at a time to keep capture/cover assertions independent. During research only the Rust suites were rerun. [VERIFIED: rustc --version, cargo --version, python --version, PIL.__version__, and Cargo test runs] [VERIFIED: tests/e2e/retained_counter_windows.py:1-13, `Run on an unlocked desktop with Python 3 and Pillow.`]

## Security Domain

Apply input validation to local SXML: accept only registered member/target pairs and the supported syntax; return a located error without executing a command during construction. Protect lifecycle integrity by discarding stale handles, old mount notifications and input after close. Test these as invalid input, unintended command execution and tampering with retained state. Authentication, session, network access control and cryptographic controls have no role in this local counter phase. ASVS is a web-application standard, so the case here is input-validation guidance, not a web compliance claim. [CITED: https://asvs.owasp.org/] [CITED: 03-UI-SPEC.md, Copywriting Contract and Interaction]

## Assumptions Log and Open Questions

No unverified compatibility or package claims are needed. The public adapter names, storage layout, scheduler payload and exact example test switch are implementation decisions. This research proposes a single-threaded design and concrete tests for each; the observable semantics, replacement contract, UI behavior and work-count criteria are locked. [CITED: 03-CONTEXT.md, D-03/D-04] [CITED: 03-UI-SPEC.md, Verification]

## Sources and Confidence

High confidence in repository behavior and pinned upstream APIs from reading source and running both Rust suites. The relevant upstream definitions are in winit 0.30.5 event.rs lines 242–278 and event_loop.rs lines 548–570, and skia-safe 0.80.1 core/font.rs lines 271–279. Medium confidence in proposed integration details pending implementation tests. Rust ownership and borrow constraints were checked against the official standard library documentation. [VERIFIED: local locked winit and skia-safe sources; Cargo test runs] [CITED: https://doc.rust-lang.org/std/rc/struct.Weak.html] [CITED: https://doc.rust-lang.org/std/cell/struct.RefCell.html]
