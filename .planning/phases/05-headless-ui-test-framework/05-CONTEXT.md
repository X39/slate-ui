# Phase 5 — Headless UI Test Framework

Gathered 2026-12-02. Ready for planning.

<domain>
## Phase boundary

Deliver a reusable fixture that mounts the real SXML counter and its Rust view model in an ordinary consumer Cargo test with graphics features disabled. Cover TEST-01 through TEST-03. The acceptance test verifies one increment per click, no increment after cancellation, rendered updates after an external model write, zero extra frames when idle, and continued rendering and input after a rejected replacement.
</domain>

<decisions>
## Consumer API

- **D-01.** Lead with one fixture for the usual mount, drive, and inspect workflow. Support customization and lower-level access where they serve a concrete test need. The guide starts with the headless counter integration test and links to the existing plain Rust view-model tests. Those tests call the command directly and inspect model state.
- **D-02.** Gate the public fixture and recording renderer behind a non-default Cargo feature in `slate-ui`. Document enabling it on the consumer's dev-dependency and verify that the normal release build excludes test support. Reuse production behavior beneath that feature boundary.

## Input and pending work

- **D-03.** Give the increment button a stable explicit SXML control name. A named click resolves the control's layout bounds and sends logical pointer events through production routing. Expose individual logical pointer events for cancellation, hit testing, and other routing assertions.
- **D-04.** Advance pending UI work explicitly after an input action or external model write. Report the number of frames produced by each advance so a subsequent idle advance can be checked for zero frames.

## Render assertions

- **D-05.** Retain the latest recorded frame and expose frame counts, rendered text, and logical geometry. Keep raw draw records available for specialized assertions. Tests that need intermediate states can advance and inspect each step.
- **D-06.** Return inspectable values for ordinary Rust assertions and provide focused assertion helpers that summarize the latest frame on failure.
- **D-07.** Check usable bounds, expected relative order, and viewport containment in the counter test. Leave exact logical coordinates available for targeted layout regressions.

## Delegated implementation choices

The user delegated Cargo packaging and update timing. D-02 and D-04 record the chosen behavior. Planning can settle the feature name, fixture signatures, setup defaults, and naming syntax within the agreed behavior.
</decisions>

<canonical_refs>
## Canonical references

Read these before planning or implementing.

- `AGENTS.md` — Unattended verification uses Rust tests and a recording renderer. Native Windows tests require an agreed live run.
- `.planning/ROADMAP.md` and `.planning/REQUIREMENTS.md` — Phase 5 scope, TEST-01 through TEST-03, and the acceptance baseline that later phases reuse.
- `.planning/PROJECT.md` — Consumer ergonomics, diagnostics, and retained-view constraints.
- `.planning/milestones/v0.1-phases/03-bound-counter-interaction/03-CONTEXT.md` — Observable properties, retained bindings, and subscription lifetime.
- `Cargo.toml` and `src/lib.rs` — Current Cargo feature and public module boundaries.
- `examples/retained_counter.rs`, `examples/retained_counter/view.rs`, `examples/retained_counter/model.rs`, and `examples/retained_counter/bound_counter.sxml` — Real consumer assets, existing recorder, and logical input and layout checks.
- `src/window.rs` and `src/application/work_counts.rs` — Production mount, pointer routing, invalidation, and existing work-count evidence.
</canonical_refs>

<code_context>
## Existing code

- Reuse the counter's embedded `COUNTER_DOCUMENT` and `CounterModel`. The example already uses deterministic text metrics and records renderer calls, including text and geometry.
- Keep SXML parsing, command resolution, property observations, and pointer handling on the production paths. Use the existing retained mount and replacement behavior as the reference for preserving a live view when a new one is rejected.
- The example's existing headless tests call layout and rendering directly. The reusable fixture also needs to exercise pending work. Production mount and redraw behavior currently lives in the graphics-gated window and application modules.
- The CI workflow already checks the library and `retained_counter` without default features. Use an ordinary consumer Cargo test as acceptance evidence for the fixture in that configuration.
</code_context>

<specifics>
## Example

The routine integration test finds the named increment button, clicks it, advances pending work, and asserts the resulting text and frame count. A cancellation case sends an explicit pointer sequence. Plain Rust model tests continue to exercise commands directly.
</specifics>

<deferred>
## Deferred ideas

- General control event bubbling where production routing does not already provide it.
</deferred>
