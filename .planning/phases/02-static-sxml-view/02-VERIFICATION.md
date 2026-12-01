---
phase: 02-static-sxml-view
verified: 2026-12-01T15:51:57Z
status: passed
score: 14/14 must-haves verified
covered_files: [".planning/phases/02-static-sxml-view/02-01-PLAN.md",".planning/phases/02-static-sxml-view/02-01-SUMMARY.md",".planning/phases/02-static-sxml-view/02-02-PLAN.md",".planning/phases/02-static-sxml-view/02-02-SUMMARY.md",".planning/phases/02-static-sxml-view/02-03-PLAN.md",".planning/phases/02-static-sxml-view/02-03-SUMMARY.md",".planning/phases/02-static-sxml-view/02-04-PLAN.md",".planning/phases/02-static-sxml-view/02-04-SUMMARY.md","examples/counter.sxml","examples/retained_counter.rs","examples/retained_counter/caption.rs","src/abstraction.rs","src/application.rs","src/application/replacement_tests.rs","src/components.rs","src/components/scrollbar.rs","src/components/text_block.rs","src/renderers/skia/renderer.rs","src/samples/MyWindow.sxml","src/sxml/parser.rs","src/sxml/parser/syntax.rs","src/sxml/parser/tests.rs","src/window.rs","tests/e2e/retained_counter_windows.py"]
covered_digest: "v4:sha256:7419237a5c20f8a7240843e52ef24a501eb71387cb8cc9b07d3210a4207cd895"
behavior_unverified: 0
overrides_applied: 0
decision_coverage: {honored: 1, total: 1, not_honored: []}
re_verification:
  previous_status: gaps_found
  previous_score: 9/14
  gaps_closed:
    - "Malformed replacements return an owned, located diagnostic and preserve the mounted view."
    - "Namespace selection and literal decoding work for valid declarations and character references."
    - "Existing declarative components receive the text value through the compatible registration API."
  gaps_remaining: []
  regressions: []
---

# Phase 2 — Static SXML View

## User Flow Coverage

**User story** — As a Rust application developer, I want to express the sample’s static component tree in SXML, including an application-defined Rust component, so that I can safely replace the displayed view.

| Step | Expected | Observed evidence | Status |
|---|---|---|---|
| Launch the external example | The first complete frame displays “Counter value” above an outlined zero. | The desktop harness located the executable’s window by title and PID. Client capture matched both independent word masks, the panel and all four numeral strokes. | VERIFIED |
| Load a valid replacement and resize to portrait | The same window shows the changed words. | `test_replacement` observed “value Counter” after supplying a document with reversed siblings. The new view survived uncover and restore. | VERIFIED |
| Try a replacement with an unknown final child | The application reports its source location and keeps the original view usable. | `test_failed_replacement` observed the original words and numeral in the same HWND through further resize, uncover and restore. Stderr identified `app:Missing` at line 7, column 6. | VERIFIED |
| Start with a broken document | The process exits unsuccessfully with a diagnostic. | `test_initial_diagnostics` checked both incomplete markup and an unknown application element. | VERIFIED |

## Observable Truths

The four roadmap criteria and fourteen plan assertions consolidate into these fourteen independently checked outcomes.

| # | Outcome | Status | Evidence |
|---|---|---|---|
| 1 | A declaration, namespace, container, paired and self-closing children and literal attributes produce text in document order on the first complete view. | VERIFIED | The checked-in document displayed both words in order. A separate native lifecycle using the formerly rejected decimal spelling for the first letter also matched the expected words at both sizes and after restore. |
| 2 | The visible numeral comes from the registered application component identified by URI and local name. | VERIFIED | `counter_context` registers `Zero`. `embedded_document_supplies_the_four_zero_strokes` checks the geometry and removes that registration to require an error. Real client pixels confirm the open center. |
| 3 | Malformed input, unknown names and invalid values return owned, source-located errors. | VERIFIED | Parser tables verify exact source, scalar coordinates, offending names and reasons. `declarations_are_rejected_at_markup_boundaries` and `complete_and_incomplete_end_tags_locate_the_required_repair` test the reviewed paths. All unsupported non-comment declarations take the same early error branch by source inspection. |
| 4 | A rejected replacement preserves the mounted root and all its content across redraw and resize. | VERIFIED | `replacement_is_atomic_across_error_redraw_resize_and_retry` verifies the same root after declaration, late-child and trailing-markup rejection. The desktop suite also checked repeated captures of the original caption and numeral in the same window. |
| 5 | Default names and aliases select by URI, including after nested rebinding. | VERIFIED | `namespaces_select_factories_and_restore_shadowed_bindings` and `namespace_declaration_order_and_literal_equivalence` verify the exact factory call sequence, same-element declaration order, aliases and restored outer bindings. |
| 6 | Both registry constructors expose the built-in and the generic declarative registration remains usable. | VERIFIED | `constructors_register_canonical_builtin` exercises both constructors. `comments_preserve_declarative_text_and_internal_whitespace` reads back the retained text through component measurement. The early external-consumer check verified interleaved text and child callbacks. |
| 7 | The www URI diagnostic points to the canonical spelling and invalid literal diagnostics give an expected form or range. | VERIFIED | `SLATE_NAMESPACE`, `check_binding`, the canonical samples, and the unknown namespace, nonnumeric and range cases in `namespace_and_property_diagnostics`. |
| 8 | Extra roots, trailing malformed content and late children fail before a candidate reaches the host. | VERIFIED | `whole_document_errors_locate_token_or_eof` exercises the document boundary. The host replacement test checks that failed loads leave layout, draw and redraw-request counts unchanged. |
| 9 | Landscape and portrait preserve the approved panel, baseline, palette and numeral geometry. | VERIFIED | Recorder assertions for common baseline, centered words and the 4-unit gap complement actual 480 × 320 and 320 × 480 client pixel checks. |
| 10 | Long captions show the longest fitting leading text at scalar boundaries and short panels omit the caption. | VERIFIED | External recorder tests cover clipping, suppressed later siblings and short height. `long_label_finds_the_longest_fitting_scalar_prefix_with_bounded_measurements` includes a multibyte scalar, zero-advance mark and 4,096-character suffix. |
| 11 | A changed document changes rendered text and positions. Fractional scale converts geometry once. | VERIFIED | The recorder checks two literal orders and both x coordinates at 1× and 1.75×. Native replacement shows the swapped words at the new positions. |
| 12 | A valid candidate replaces the complete view and releases the previous root once. Initial errors exit with failure. | VERIFIED | The host test records the prior root ID once at successful retry. Native replacement and initial-diagnostic tests exercise the normal executable. |
| 13 | The desktop preserves word order and numeral through resize, uncover, restore and recovery. | VERIFIED | All lifecycle paths use independently rasterized, word-specific masks plus palette and geometry probes. Blank, reversed, shifted-baseline and wrong-color controls fail the positive expectation. |
| 14 | A zero-size drawable suspends presentation and restores the current dimensions with the retained tree. | VERIFIED | `zero_size_suspend_restore_reuses_root` checks no zero-size draw or present, one resumed present, current dimensions and zero drops. Native minimize/restore confirms the visible result. |

**Score** — 14 of 14 verified after gap closure.

## Required Artifacts, Wiring and Data Flow

All twelve plan artifact declarations passed the artifact checker, including repeated paths across plans. The generic link checker reported no filename references for its eleven entries. The following source traces and executed tests establish the Rust symbol calls, reverse includes and native process boundary for those entries.

| Plans | From | To and evidence | Result |
|---|---|---|---|
| 01, 03 | `examples/counter.sxml` | `include_str!("counter.sxml")` in `examples/retained_counter.rs` embeds the file used by startup and the recorder. `CounterView` consumes ordered `Caption` and `Zero` children. | WIRED |
| 01, 02 | Example and parser tests | `SlateContext::register_factory` and `SlateContext::load` resolve expanded names. The parser test module calls the public registry and loader. Completed roots are returned only at EOF. | WIRED |
| 01, 02, 04 | Example launch and replacement | Both callbacks call `App::load_and_mount`. It validates the window handle, propagates `AppError::Sxml` and calls `AppWindow::mount(candidate)` exactly once on success. | WIRED |
| 03 | Source literal → renderer | `components.rs` exports `TextBlock`. The external example registers the metrics-backed factory. The leaf consumes `Text`, measures and caches a prefix, and calls `Renderer::draw_text`. `SkiaTextMetrics` and `SkiaRenderer` share the system face. Swapped inputs change actual captured glyphs. | FLOWING |
| 03 | Registry child → numeral pixels | `CounterView` receives the constructed child and passes it into the panel. Its render call reaches the app-owned `Zero` rectangle strokes. Omitting the registration produces a named diagnostic. | FLOWING |
| 04 | `tests/e2e/retained_counter_windows.py` | Cargo JSON identifies the executable. Win32 locates the process-owned window and Pillow captures its actual client. Cover/uncover and replacement drive real window events. | WIRED |

## Requirements and Decisions

| Requirement | Plans | Verified scope | Result |
|---|---|---|---|
| SXML-01 | 01–04 | Embedded static tree, literal attributes, document order and source-dependent native text. | SATISFIED |
| SXML-02 | 01–04 | Expanded-name dispatch, application factory, missing-registration negative control and mounted geometry. | SATISFIED |
| SXML-03 | 01, 02, 04 | Located markup, namespace, attribute and typed-literal errors. Rejected replacements leave the same mounted root usable. | SATISFIED |

### Decision Coverage

All trackable CONTEXT.md decisions are honored by shipped artifacts. D-02 is the single trackable decision. The sample and legacy `src/samples/MyWindow.sxml` use `http://slate-ui.dev/schema`. The www spelling has a located error and a canonical-URI hint. The Phase 2 traceability table contains exactly the three requirements above.

## Behavioral Spot-Checks

| Command or check | Observed result |
|---|---|
| `cargo test --locked --all-targets` | 39 library tests and 8 external example tests passed. |
| `cargo test --locked --no-default-features --lib --example retained_counter` | 19 library tests and 8 external example tests passed. |
| `cargo test --locked --lib application::tests::replacement_tests::replacement_is_atomic_across_error_redraw_resize_and_retry -- --exact` | 1 passed. |
| `cargo test --locked --lib window::tests::zero_size_suspend_restore_reuses_root -- --exact` | 1 passed. |
| `python tests/e2e/retained_counter_windows.py -v` | All five tests passed in 5.991 seconds. |
| Independent additional Windows capture | At 125% DPI each word contained #263B50 and both inferred baselines were at row 20 of the caption band across four native captures. |
| Independent external Rust consumer and alternate caption file | The earlier consumer established generic callback order. The corrected native binary parsed the original leading-zero numeric reference and passed the independent frame, lifecycle and clean-exit checks. |

## Test Quality and Human Verification

| Evidence | Assertion strength | Independent expected values |
|---|---|---|
| Public parser tests | Value | Named tokens, literal values, explicit coordinates and ordered dispatch logs. |
| Host tests | Behavioral | Root IDs, lifecycle counters, recorded previous and replacement frames. |
| External Rust example tests | Value and behavioral | Explicit positions, colors, glyph strings and four numeral rectangles. |
| Windows desktop suite | Behavioral | OS font rasterized through Pillow, independent panel/numeral probes, blank and reversed-word negative controls. |

The five Python cases actively executed, including the updated per-word baseline and accent-color checks. Their temporary files supply test input. Expected glyphs come from the system font. The Rust and Python requirement tests contain no skipped cases or circular expected-output generation. No unresolved debt markers were found in phase implementation files. Cargo reported four unused-import or unused-variable warnings.

The approved UI contract specifies measurable frame content, geometry and native window transitions. Desktop captures and host instrumentation exercised each of these. No deferred human-check blocks or shell probes were declared. The phase’s Python desktop harness ran directly.

## Review Closure

| Finding | Evidence after correction |
|---|---|
| Unsupported declaration and incomplete closing tag (CR-01, WR-01) | The loader rejects non-comment declaration markup before reader dispatch. The host retained the original root after a declaration rejection. Exact-location tests distinguish EOF from a complete mismatched closing name. |
| Namespace ordering and numeric references (CR-02, WR-02) | The loader binds all declarations before expanding element and property names. Tests use both attribute orders, shadowed namespaces, two numeric spellings, decoded attribute values and invalid scalar inputs. The formerly failing sample displayed the expected word on Windows. |
| Text separated by comments (WR-03) | The retaining declarative test received one complete text run. A separate regression confirmed that an explicit space reference produces one character of content. |
| Hidden children (WR-04) | `hidden_children_receive_zero_bounds_on_every_arrange` observed each child's bounds after wide, narrow, wide and short allocations. |
| Native glyph evidence (WR-05) | The updated five-case suite examined real frame captures. Its negative controls rejected a shifted second word and wrong ink color as well as blank and reversed words. |

### Advisory

No additional unevidenced findings surfaced during re-verification.

## Outcome

The native example displays the SXML-authored tree, applies a valid replacement and keeps the previous view usable when a replacement fails. All three preliminary gaps are closed. No human checks remain for the approved Phase 2 contract.
