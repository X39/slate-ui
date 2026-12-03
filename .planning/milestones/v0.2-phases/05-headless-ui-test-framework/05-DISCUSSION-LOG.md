# Phase 5 — Headless UI Test Framework Discussion Log

> This log records the alternatives discussed. The phase context contains the planning decisions.

Discussed on 2026-12-02. The user selected all three areas.

## Consumer API

| Question | Options discussed | Decision |
| --- | --- | --- |
| How should a typical Cargo test mount and drive an SXML view? | One fixture, Composable helpers, Fixture with customization | A fixture, customizable fixture, and lower-level pieces can each be valid depending on the test. |
| Which path should the counter demonstrate first? | Start with the fixture, Start with the pieces, Show both side by side | Lead with the standard fixture. Document customization and lower-level access where they solve a concrete need. |
| How should the counter guide introduce the two kinds of tests? | Start with the model test, Start with the headless test | Lead with the headless counter integration test and link to plain Rust model tests. Model tests invoke commands directly and do not load SXML. |
| How should consumers access the fixture in Phase 5? | Dedicated module in slate-ui, Opt-in Cargo feature, Separate test-support crate | User delegated with the requirement to omit test code from final release builds. Use an opt-in Cargo feature for the public fixture and recorder, enabled on the consumer dev-dependency. |

## Input and pending work

| Question | Options discussed | Decision |
| --- | --- | --- |
| How should the counter test express pointer gestures? | Explicit events only, Explicit events plus a click helper | Plain Rust view-model tests invoke the command directly. Prefer control-targeted interactions in SXML tests. Keep explicit movement for routing, hit testing, and cancellation. |
| Should a control-targeted click send logical pointer events through production routing? | Control-targeted click with logical pointer fallback, Logical pointer input only for Phase 5 | Use a control-targeted click that resolves the control bounds and sends logical pointer events through production handlers. Preserve explicit logical input. |
| What should a test use to identify the control? | Explicit control name, Control type and visible caption | Use a stable explicit SXML control name. Name the increment button in the real counter. |
| When should the fixture process pending updates after a click or an external model write? | Explicit advance, Advance automatically for common actions | User delegated. Require an explicit advance. Tests can count frames from the advance and observe zero frames on a subsequent idle advance. |

## Render assertions

| Question | Options discussed | Decision |
| --- | --- | --- |
| What should a typical counter test assert against? | Focused helpers with raw records available, Raw records only | Use focused helpers for rendered text, geometry, and frame counts. Make raw draw operations available for specialized assertions. |
| For the counter geometry checks, what should the test pin down? | Layout relationships, Exact logical rectangles | Check usable bounds, expected relative order, and containment in the viewport. Keep exact logical coordinates available for targeted layout regressions. |
| How much frame history should the fixture keep? | Latest frame and counts, Full history | Keep the latest frame and counts, including the number of frames produced by each explicit advance. Tests can inspect after each advance. |
| When a render assertion fails, how much diagnostic support should the fixture provide? | Inspectable values and ordinary Rust assertions, Dedicated assertion methods | Provide both inspectable values for ordinary Rust assertions and focused assertion helpers that include a frame summary on failure. |

The discussion distinguished plain Rust model tests from integration tests that mount SXML and drive the bound view. Viewport, scale, and text metric defaults were left for planning.

## Delegated decisions

- Use a non-default Cargo feature for the fixture and recording renderer to keep test support out of normal release builds.
- Keep advancement explicit so tests can observe frame production at each step.

## Deferred ideas

- General control event bubbling where production routing does not already provide it.
