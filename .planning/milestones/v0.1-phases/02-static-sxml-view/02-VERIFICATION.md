---
phase: 02-static-sxml-view
verified: 2026-12-02T11:00:18Z
status: passed
score: 13/14 must-haves verified
covered_files: [".planning/phases/02-static-sxml-view/02-01-PLAN.md", ".planning/phases/02-static-sxml-view/02-01-SUMMARY.md", ".planning/phases/02-static-sxml-view/02-02-PLAN.md", ".planning/phases/02-static-sxml-view/02-02-SUMMARY.md", ".planning/phases/02-static-sxml-view/02-03-PLAN.md", ".planning/phases/02-static-sxml-view/02-03-SUMMARY.md", ".planning/phases/02-static-sxml-view/02-04-PLAN.md", ".planning/phases/02-static-sxml-view/02-04-SUMMARY.md", "examples/retained_counter.rs", "examples/retained_counter/bound_counter.sxml", "examples/retained_counter/caption.rs", "examples/retained_counter/static_counter.sxml", "examples/retained_counter/view.rs", "src/abstraction.rs", "src/application.rs", "src/application/replacement_tests.rs", "src/components.rs", "src/components/text_block.rs", "src/renderers/skia/renderer.rs", "src/samples/MyWindow.sxml", "src/sxml/parser.rs", "src/sxml/parser/syntax.rs", "src/sxml/parser/tests.rs", "src/window.rs", "tests/e2e/retained_counter_windows.py"]
covered_digest: "v4:sha256:99201035fbe344676c5974dbfefd7e465de71c2fda0735823073992bfded9033"
behavior_unverified: 0
overrides_applied: 0
decision_coverage:
  honored: 1
  total: 1
  not_honored: []
re_verification:
  previous_status: passed
  previous_score: 14/14
  gaps_closed: []
  gaps_remaining: []
  regressions: []
deferred:
  - truth: "The normal retained_counter default document mounts the four-stroke app:Zero tracer."
    addressed_in: "Phase 3"
    evidence: "03-03-PLAN.md explicitly replaces the default with bound TextBlock/Button content while preserving the previous Phase 2 document as examples/retained_counter/static_counter.sxml and routing Phase 2 Rust/Python regressions to it."
---

# Phase 2: Static SXML View Verification Report

**Phase Goal:** As a Rust application developer, I want to express the sample’s static component tree in SXML, including an application-defined Rust component, so that I can safely replace the displayed view.

**Verified:** 2026-12-02T11:00:18Z
**Status:** passed
**Re-verification:** Yes — fresh goal-backward review of a prior passed report; it had no open gaps.

## User Flow Coverage

| Step | Expected | Evidence in the current codebase | Status |
| --- | --- | --- | --- |
| Express the tree | A checked-in XML document declares namespaces and nests literal, paired, and self-closing elements. | `examples/retained_counter/static_counter.sxml` contains the retained Phase 2 document; `tests::caption_order_positions_and_truncation_follow_source` loads it through the public registry. | VERIFIED |
| Include application code | A URI/local-name application component is selected and mounted within the visible tree. | `counter_context` registers `CounterView`, `Caption`, and `Zero`; `register_view` validates their expanded child names; the static test requires all four `Zero` strokes and fails if `app:Zero` is unregistered. | VERIFIED |
| Receive actionable failure | Invalid markup, names, and values identify their source. | Parser tests assert source name, scalar line/column, construct, and reason for malformed structure, namespaces, properties, and values. | VERIFIED |
| Safely replace the view | A rejected replacement cannot replace the mounted root. | `App::load_and_mount` builds with `SlateContext::load` before `AppWindow::mount`; the named rollback test redraws/resizes after failures and checks root/drop/layout evidence. | VERIFIED |
| Outcome | The developer can keep using the displayed view after a failed SXML replacement. | The atomic rollback test passed; the same-turn Windows evidence reported 11/11 E2E cases, including retained static replacement and recovery cases. | VERIFIED |

## Goal Achievement

### Observable Truths

| # | Truth | Status | Evidence |
| --- | --- | --- | --- |
| 1 | The Phase 2 document has an XML declaration, namespace declarations, container, nested/pair/self-closing elements, literal attributes, and renders caption text in document order. | VERIFIED | `static_counter.sxml` plus `tests::caption_order_positions_and_truncation_follow_source` (passed) exercise `Counter`, then `value`, swapped order, both reference sizes, fractional scale, and clipping. |
| 2 | A registered application-defined component resolves by namespace and local name and mounts in the visible sample. | VERIFIED | `view.rs` registers `CounterView`/`Caption`/`Zero`; `embedded_document_supplies_the_four_zero_strokes` loads the static document and asserts its four rendered strokes. |
| 3 | Malformed XML, unknown names/properties, and invalid values return owned source-located diagnostics. | VERIFIED | `SlateContext::load_document` constructs `SxmlError`; 22 parser-library tests passed, including `whole_document_errors_locate_token_or_eof` and `namespace_and_property_diagnostics`. |
| 4 | A broken replacement leaves the mounted view visible and usable. | VERIFIED | `application::tests::replacement_tests::replacement_is_atomic_across_error_redraw_resize_and_retry` passed; it checks late-child/trailing failures, redraw, resize, retry, and drops. |
| 5 | Default names, aliases, and nested rebinding select the correct URI-specific factory. | VERIFIED | `namespaces_select_factories_and_restore_shadowed_bindings` and `namespace_declaration_order_and_literal_equivalence` passed in the full headless target. |
| 6 | Both registry constructors expose the canonical built-in and the generic declarative registration remains usable. | VERIFIED | `constructors_register_canonical_builtin` and the retained-text/comment tests passed. |
| 7 | The www namespace error offers the canonical URI, and invalid literals identify their expected form/range. | VERIFIED | Parser checks the www spelling against `SLATE_NAMESPACE`; `namespace_and_property_diagnostics` asserts typed-value and canonical-URI reasons. |
| 8 | Extra roots, trailing malformed content, and late child errors never reach mount. | VERIFIED | Parser EOF/root tests passed; the atomic-mount test proves a loaded candidate is committed only after complete successful construction. |
| 9 | The static panel preserves its approved landscape/portrait geometry, palette, common baseline, and numeral geometry. | VERIFIED | Static recorder tests assert positions, baseline, accent, panel geometry, and the four-stroke numeral at both reference sizes. |
| 10 | Long captions truncate at scalar boundaries and captions disappear when vertical/width clearance is insufficient. | VERIFIED | `caption_order_positions_and_truncation_follow_source` asserts the Unicode prefix `é日a`, omitted later text, and short/narrow suppression. |
| 11 | A changed static document changes rendered text and positions, with one fractional-scale conversion boundary. | VERIFIED | The same recorder test swaps literals and checks positions at 1x and 1.75x; it passed. |
| 12 | A valid replacement commits the complete candidate once and releases the previous root once; an invalid initial document fails diagnostically. | VERIFIED | The atomic test checks prior-root drops and a successful retry; the observed Windows suite includes initial-diagnostic scenarios. |
| 13 | Zero-size suspension performs no presentation and restores the retained tree at the current drawable dimensions. | VERIFIED | `window::tests::zero_size_suspend_restore_reuses_root` passed. |
| 14 | The *normal default* executable continues to use `app:Zero` as the visible value tracer. | DEFERRED | Phase 3 intentionally made `examples/counter.sxml` bound/interactive and moved the original Phase 2 document to the explicit, tested static compatibility fixture. This is a documented successor change, not an unimplemented Phase 2 capability. |

**Score:** 13/14 truths verified; 1 successor-owned deferred compatibility detail; 0 present-but-behavior-unverified.

### Deferred Items

| # | Item | Addressed In | Evidence |
| --- | --- | --- | --- |
| 1 | Default executable’s four-stroke `Zero` tracer | Phase 3 | `03-03-PLAN.md` says the default becomes the bound counter and the Phase 2 document is retained as `static_counter.sxml`; current Phase 3 E2E/static tests use that fixture. |

## Required Artifacts

| Artifact | Expected | Status | Details |
| --- | --- | --- | --- |
| `src/sxml/parser.rs` | Public registry, detached complete-document loader, diagnostics | VERIFIED | 3-level artifact checker passed; manual source trace reaches factory dispatch and `SxmlError`. |
| `src/sxml/parser/tests.rs` | Positive/negative public-load proof | VERIFIED | Artifact checker passed; 22 headless library tests passed. |
| `examples/counter.sxml` | Current bound successor document | VERIFIED | Embedded by `view.rs` and mounted through the public bound path. |
| `examples/retained_counter/static_counter.sxml` | Preserved Phase 2 static source | VERIFIED | Directly loaded by the Rust static tests and the legacy Windows lifecycle/replacement cases. |
| `examples/retained_counter.rs` and `view.rs` | Startup, registration, composition, recorder evidence | VERIFIED | Startup calls `load_and_mount_bound`; `view.rs` registers application factories and includes the default document. |
| `src/components.rs` and `src/components/text_block.rs` | Registered text leaf with injectable metrics | VERIFIED | `TextBlock::register` resolves literals/bindings and renders through the object-safe renderer capability. |
| `src/renderers/skia/renderer.rs` | Native text drawing | VERIFIED | Implements `Renderer::draw_text` with the selected system face. |
| `src/application.rs` and `replacement_tests.rs` | Atomic load-and-mount recovery | VERIFIED | Candidate load precedes mount; the targeted rollback test passed. |
| `src/window.rs` | Retained-tree zero-size restore | VERIFIED | Targeted zero-size test passed. |
| `tests/e2e/retained_counter_windows.py` | Independent native frame/lifecycle evidence | VERIFIED | Uses PID-owned HWNDs and Pillow masks; same-turn desktop run reported 11/11 passes. |

## Key Link Verification

`verify.key-links` reported filename-reference false negatives for all 11 Rust/Python links; it does not understand Rust module/import and `include_str!` edges. Manual call-path tracing resolves each link below.

| From | To | Via | Status | Details |
| --- | --- | --- | --- | --- |
| `counter.sxml` / static fixture | `view.rs` | `include_str!` and explicit test fixture load | WIRED | `COUNTER_DOCUMENT` embeds the current default; static tests and legacy E2E read `static_counter.sxml`. |
| `retained_counter.rs` | parser registry | factory registration and public load | WIRED | `counter_context` builds `SlateContext`; startup calls `load_and_mount_bound`. |
| `retained_counter.rs` | application | load before mount | WIRED | All launch/replacement paths use `App::load_and_mount_bound`; legacy atomic behavior remains in `load_and_mount`. |
| parser | sample/app | owned diagnostic before mount | WIRED | `load_document` returns `SxmlError`; application maps it to `AppError::Sxml` before `window.mount`. |
| parser tests | parser | public registry and loader | WIRED | Tests use `SlateContext::{new,default,load,load_bound}` rather than private parser hooks. |
| sample view | text components | registered text factory | WIRED | `TextBlock::register` is invoked in `counter_context`; caption factory consumes its constructed child components. |
| text component | Skia renderer | renderer text capability | WIRED | `TextBlock::render` calls `Renderer::draw_text`; Skia implements it with `canvas.draw_str`. |
| application | window | live handle then single commit | WIRED | `resolve_mut(...is_operable)` succeeds before candidate construction; `window.mount` occurs only after load success. |
| Windows harness | external example | cargo-discovered executable, PID-owned window, capture | WIRED | `build_example`, `locate`, and native image checks operate on the spawned process window. |

## Data-Flow Trace (Level 4)

| Artifact | Data variable | Source | Produces real data | Status |
| --- | --- | --- | --- | --- |
| Static SXML → caption | literal `Text` values | checked-in static XML parsed by `SlateContext` | `Counter`/`value` flow into constructed `TextBlock`s and recorder/native render paths | FLOWING |
| Static SXML → numeral | `app:Zero` child | namespace/local-name factory in `counter_context` | Concrete `Zero` component renders four non-empty rectangle strokes | FLOWING |
| Replacement API → mount | candidate root | caller XML parsed through EOF | Candidate is passed to `AppWindow::mount` only on success; failed data leaves old root intact | FLOWING |

## Behavioral Spot-Checks

| Behavior | Command | Result | Status |
| --- | --- | --- | --- |
| Source-located whole-document errors | `cargo test --locked --no-default-features --lib sxml::parser::tests::whole_document_errors_locate_token_or_eof -- --exact` | 1 passed | PASS |
| Static literal order, scale, and clipping | `cargo test --locked --no-default-features --example retained_counter tests::caption_order_positions_and_truncation_follow_source -- --exact` | 1 passed | PASS |
| Replacement rollback, redraw, resize, retry | `cargo test --locked --lib application::tests::replacement_tests::replacement_is_atomic_across_error_redraw_resize_and_retry -- --exact` | 1 passed | PASS |
| Zero-size retention/restore | `cargo test --locked --lib window::tests::zero_size_suspend_restore_reuses_root -- --exact` | 1 passed | PASS |
| Headless parser and static-example regression target | `cargo test --locked --no-default-features --lib --example retained_counter` | 22 library + 13 example tests passed | PASS |
| Native desktop paths | `python tests/e2e/retained_counter_windows.py -v` | Parent directly observed 11/11 same-turn passes; not rerun to avoid concurrent GUI use | PASS (observed) |

## Probe Execution

SKIPPED — no `scripts/` probe directory and no Phase 2 PLAN/SUMMARY probe declaration.

## Requirements Coverage

| Requirement | Source Plan | Description | Status | Evidence |
| --- | --- | --- | --- | --- |
| SXML-01 | 02-01, 02-03, 02-04 | SXML declaration/namespace/container/nesting/literals render in order | SATISFIED | Static fixture recorder checks and observed desktop static lifecycle path. |
| SXML-02 | 02-01, 02-03, 02-04 | Registered application-defined component selected by namespace/local name | SATISFIED | `CounterView`/`Caption`/`Zero` registrations and static four-stroke test. |
| SXML-03 | 02-01, 02-02, 02-04 | Located diagnostics and non-destructive broken replacement | SATISFIED | Parser tables plus passing atomic rollback test and observed desktop recovery cases. |

No Phase 2 requirement is orphaned: all three roadmap IDs are declared by Phase 2 plans.

### Decision Coverage

All trackable CONTEXT.md decisions are honored by shipped artifacts. D-02 is implemented by `SLATE_NAMESPACE`, the canonical sample documents, and the www-spelling diagnostic. The decision-coverage query returned 1/1 honored.

## Test Quality Audit

| Test File | Linked Req | Active | Skipped | Circular | Assertion Level | Verdict |
| --- | --- | --- | --- | --- | --- | --- |
| `src/sxml/parser/tests.rs` | SXML-01, SXML-02, SXML-03 | 14 relevant parser tests | 0 | No | Value | PASS |
| `src/application/replacement_tests.rs` | SXML-03 | 1 targeted workflow test | 0 | No | Behavioral | PASS |
| `examples/retained_counter.rs` | SXML-01, SXML-02 | static recorder cases within 13 active example tests | 0 | No | Value/behavioral | PASS |
| `tests/e2e/retained_counter_windows.py` | SXML-01, SXML-02, SXML-03 | static and successor desktop cases within 11 observed tests | 0 | No | Behavioral | PASS |

No disabled requirement-linked tests were found. Python temporary documents are intentionally authored input fixtures; expected glyph masks come independently from Pillow/system-font rendering rather than from the SUT, so they are not circular expected-output generation.

## Anti-Patterns Found

No `TBD`, `FIXME`, `XXX`, placeholder, or disabled-test markers were found in the Phase 2 implementation/evidence files. Cargo emitted four unused-import/unused-variable warnings during headless checks; they do not affect the SXML data path or test verdict.

## Human Verification Required

None. The UI-facing requirements have current behavioral evidence: focused headless assertions plus the parent-observed same-turn native desktop run. No deferred human-check blocks are present in Phase 2 plans.

## Gaps Summary

No blocking gaps remain. The only literal plan assertion not true for the modern default document is deliberately superseded by Phase 3, which retains the exact Phase 2 static source and directs its Rust/Python regressions through it. The Phase 2 roadmap contract itself remains demonstrated in current code and tests.

---

_Verified: 2026-12-02T11:00:18Z_
_Verifier: the agent (gsd-verifier)_

## Desktop harness follow-up

Reviewed the test-only placement and opt-in changes in e471d96 and 768f743. The full 11-case Windows suite passed after positioning the window. The subsequent opt-in guard was verified without touching the desktop. Existing pixel and gesture assertions remain intact. One intermittent initial screenshot failure has an unconfirmed cause.

## Acceptance regression check

Reviewed the additive control registry and desktop runner changes. The custom-component fixture now embeds examples/retained_counter/bound_counter.sxml. The accepted example lives under examples/counter. The locked all-target run passed all 67 tests, including earlier host and fixture regressions. Native evidence above is historical.
