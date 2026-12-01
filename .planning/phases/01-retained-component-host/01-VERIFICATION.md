---
phase: 01-retained-component-host
verified: 2026-12-01T14:32:24Z
status: human_needed
score: 12/14 must-haves verified
covered_files: [".github/workflows/rust.yml",".gitignore",".planning/phases/01-retained-component-host/01-01-PLAN.md",".planning/phases/01-retained-component-host/01-01-SUMMARY.md",".planning/phases/01-retained-component-host/01-02-PLAN.md",".planning/phases/01-retained-component-host/01-02-SUMMARY.md",".planning/phases/01-retained-component-host/01-03-PLAN.md",".planning/phases/01-retained-component-host/01-03-SUMMARY.md",".planning/phases/01-retained-component-host/01-04-PLAN.md",".planning/phases/01-retained-component-host/01-04-SUMMARY.md",".planning/phases/01-retained-component-host/01-UI-SPEC.md","Cargo.lock","Cargo.toml","examples/retained_counter.rs","src/abstraction.rs","src/application.rs","src/color.rs","src/components/scrollbar.rs","src/data/length.rs","src/data/rectangle.rs","src/data/scale_scope.rs","src/data/size.rs","src/lib.rs","src/main.rs","src/renderers.rs","src/renderers/skia/renderer.rs","src/sxml.rs","src/sxml/parser.rs","src/window.rs"]
covered_digest: "v4:sha256:069afdd3d049562da528ddcdefdbdadfe9c7a2e9b5f26ca82f2e927c9b043f65"
behavior_unverified: 2
overrides_applied: 0
decision_coverage: {honored: 1, total: 1, not_honored: []}
re_verification:
  previous_status: gaps_found
  previous_score: 7/14
  gaps_closed:
    - "The headless test observes nested measurement before arrange."
    - "Missing GL configurations and backend errors return typed operation and cause."
    - "Exhausted slots retire and every public mutation validates the handle through the same resolver."
    - "A public redraw schedules a frame. Only RedrawRequested presents it."
    - "Scale changes update the retained root's layout and its logical-to-drawable conversion."
  gaps_remaining: []
  regressions: []
behavior_unverified_items:
  - truth: "The desktop sample displays the retained root correctly across redraw and non-square resize."
    test: "Run cargo run --locked --example retained_counter from the checkout at its initial 480×320 logical client size, resize to 320×480, then cover and uncover it."
    expected: "The white client contains the light-gray outlined panel and dark zero. The panel moves from (80,80) at 320×160 to (24,160) at 272×160 and returns intact after exposure."
    why_human: "Recording and host tests exercise geometry and retention independently. Real portrait and exposed client pixels are outstanding."
  - truth: "Minimizing and restoring the native sample returns it to a usable rendered state."
    test: "Minimize the example, restore it, then close it."
    expected: "One usable window displays the same counter after restoration. Closing it exits cleanly."
    why_human: "A fake surface proves the zero-size transition. It cannot verify compositor output or the restored native window."
human_verification:
  - test: "Run cargo run --locked --example retained_counter from the checkout at its initial 480×320 logical client size, resize to 320×480, then cover and uncover it."
    expected: "The white client contains the light-gray outlined panel and dark zero. The panel moves from (80,80) at 320×160 to (24,160) at 272×160 and returns intact after exposure."
    why_human: "Recording and host tests exercise geometry and retention independently. Real portrait and exposed client pixels are outstanding."
  - test: "Minimize the example, restore it, then close it."
    expected: "One usable window displays the same counter after restoration. Closing it exits cleanly."
    why_human: "A fake surface proves the zero-size transition. It cannot verify compositor output or the restored native window."
---

# Phase 1 Retained Component Host verification

## User Flow Coverage

**User story**  
As a Rust application author, I want to mount and retain a component I own through Slate UI's public traits, so that I can test it headlessly and render it safely in a real desktop window.

| Step | Expected | Evidence | Result |
|---|---|---|---|
| Write and test a component | Use measure, arrange and render without opening a native window. Observe nested measurement and the resulting primitives. | The feature-free example's four exact tests check the leaf constraints before arrangement and the rectangle stream at both reference sizes. | Verified |
| Launch the native example | A white client shows the centered gray panel and outlined zero. | The default-feature example compiled. Plan 04 records a pre-fix startup observation. The checkout has no Phase 1 capture to re-inspect. | Earlier observation only |
| Resize, uncover, minimize and restore | The retained tree stays centered, repaints when exposed and returns usable after restore. | The host and recording tests establish retention, dimensions, scaling, frame scheduling and zero-size restoration. Portrait, exposure and restored client pixels remain to be checked on the current native build. | Human verification required |
| Close or handle a surface error | Closing releases the window. A recoverable failure identifies the operation and cause. | Error injection, configuration selection, source-chain and two-window lifecycle tests passed. | Verified at the host and backend boundaries |

**Verdict** — `human_needed` at commit `989f66b`. All five prior implementation or test gaps are closed. Two of the 14 phase criteria require native visual confirmation. The verifier ran no native UI automation.

## Observable truths

Rows 1–5 follow the roadmap. Rows 6–14 preserve the remaining plan detail and the scoring basis of the initial verification.

| # | Truth | Status | Evidence |
|---|---|---|---|
| 1 | An external component needs only its public traits. A headless test verifies measure, arrange, nested paint order and rendered primitives. | VERIFIED | `examples/retained_counter.rs:330` checks the leaf received a 264×152 logical constraint before arrange, then checks the 48×64 arranged zero and 2× drawable rectangles. The two recording tests check the ordered landscape and portrait streams. |
| 2 | A desktop application can see its programmatic root on Skia and retain it across redraw and non-square resize. | PRESENT_BEHAVIOR_UNVERIFIED | The native factory and mount compile. Host tests prove the same root survives; native portrait and exposure pixels await observation. |
| 3 | Closing and late events spare live content, and stale handles cannot address replacements that reuse a slot. | VERIFIED | `src/application.rs:143` skips exhausted slots using checked addition. The ordinary and exhausted reuse tests reject stale mutations. The two-window tests check the unaffected window still presents. |
| 4 | Recoverable create, resize/re-wrap and present failures identify the operation, preserve the cause and leave the caller in a defined state. | VERIFIED | The native selector returns an error on no configurations. Wrapped causes and dimension conversion errors implement `source`. Injected creation allocates no slot. Resize, frame and activation failures suppress later frames and permit teardown. |
| 5 | Zero-size minimize and restore returns the actual sample to a usable rendered state. | PRESENT_BEHAVIOR_UNVERIFIED | Initial zero-size and positive→zero→positive lifecycle tests pass. The restored native image remains unobserved on this build. |
| 6 | The host invokes one owned root. Each application container owns child traversal. | VERIFIED | `AppWindow::layout_root/draw_frame` call the root. CounterRoot and Panel dispatch measure, arrange and render to their children. |
| 7 | The external example compiles against the public API without SXML methods. | VERIFIED | The feature-free recording target compiled and passed. The native example compiled with its default features. Its components implement the three-method Component trait. |
| 8 | The recording renderer observes exact nested non-square geometry headlessly. | VERIFIED | `recording_renderer_landscape_path` and `recording_renderer_contract_matrix` match the ten rectangles and colors at their reference dimensions. |
| 9 | Redraw and resize retain one tree and frames are produced only on RedrawRequested. | VERIFIED | Public redraw schedules through `src/window.rs:199`. The scheduler test checks zero draw/present calls before delivery and one afterward. The resize and retained-root tests also pass. |
| 10 | Both renderers use the same arranged geometry with one drawable conversion using the current scale. | VERIFIED | The event router sends ScaleFactorChanged to `src/window.rs:133`. The host test checks 800×600 physical becomes 400×300 logical after a change to 2×, with subsequent resize using that scale. The example checks physical rectangles at 2× and preserves the full 601×479 viewport at 1.75×. |
| 11 | Public handle mutations check bounds, accepted lifecycle state and exact generation before use. | VERIFIED | Mount, close, resize and redraw call `resolve_mut` at `src/application.rs:189`. Closing also accepts failed surfaces. The ordinary stale-handle test exercises all four APIs. |
| 12 | Close/destroy and unknown events leave unrelated roots usable. | VERIFIED | Tests deliver late events, alternate two window IDs, check the selected surface at frame boundaries and close one while the other continues presenting. |
| 13 | Creation and presentation diagnostics reach the caller even when no drawable surface is available. | VERIFIED | `SurfaceError::fmt` produces the tested messages. The callback/event error leaves `AppBuilder::run`. The example prints it to stderr and returns a failing exit code at `examples/retained_counter.rs:299`. |
| 14 | Zero size suspends the host's frame work, retains the root and resumes on a positive size. | VERIFIED | `zero_size_suspend_restore_reuses_root` checks zero backend/layout/frame work while suspended, a successful restore and no root drops. Initially zero dimensions also defer native drawable creation. |

## Gap closure and behavioral checks

Each named test ran separately with `--exact` against the freshly checked library test target or the feature-free example test target. **24 passed**, each with one executed test and zero ignored. `cargo check --locked --example retained_counter` also passed on this Windows checkout. The tracked lockfile is present. No phase shell probe is declared.

| Prior gap | Verified implementation | Named regression evidence |
|---|---|---|
| Measurement oracle | Root → panel → leaf measurement is observable before arrange can supply the same state. | `measurement_reaches_the_leaf_before_arrange_at_double_density` |
| Native creation and source chain | `select_config` returns NoMatchingConfig. Errors retain wrapped causes. Both axis sizes are validated before drawable mutation. | `empty_config_selection_returns_creation_diagnostic`, `native_errors_expose_the_wrapped_backend_cause`, `oversized_drawable_preserves_the_conversion_cause`, `handled_resize_failure_retains_source_and_allows_public_close` |
| Handle exhaustion and duplicated validation | Checked generation advance skips an exhausted index. All mutations call one resolver. | `exhausted_slot_never_reissues_its_last_handle`, `stale_handle_cannot_reach_reused_slot` |
| Synchronous public presentation | The request path schedules and the event path presents. The idle hook is empty. | `public_redraw_schedules_without_producing_a_frame` |
| Stale DPI | The host updates the scale, reads the current drawable extent, relayouts and requests a frame. Both renderers convert logical primitives at their boundary. | `scale_change_relayouts_and_invalidates_at_the_new_drawable_size`, `measurement_reaches_the_leaf_before_arrange_at_double_density` |

The final fix keeps fractional logical extents until physical conversion. `fractional_scale_preserves_the_full_drawable_extent` verifies the recorded background at 1.75×. In `src/renderers/skia/renderer.rs:399`, cleanup logs a secondary context-release error and the branch returns the original Skia creation error. That dual-failure branch was inspected in source; the source-chain test exercises wrapped errors independently.

Other passing checks covered retained redraw, non-square resize, zero-size startup and restore, native extent deferral, late event isolation, alternating frame ownership, activation/close errors, terminal presentation, failed creation and scrollbar geometry.

## Artifacts, wiring and data flow

| Artifacts | Active connection | Result |
|---|---|---|
| `src/lib.rs`, `src/abstraction.rs`, `examples/retained_counter.rs`, `src/sxml/parser.rs` | Public Component and Renderer drive the external example. The parser uses its separate declarative trait. | Wired |
| `examples/retained_counter.rs`, `src/application.rs`, `src/window.rs` | The resumed callback creates a native surface and mounts the boxed root. The event handler owns draw dispatch; the validated slot owns the root. | Wired |
| `src/window.rs`, `src/renderers/skia/renderer.rs` | Real client extent and current scale feed measure/arrange. Nested logical rectangles feed Skia translations and paint, then flush and swap. Positive resize rewraps the target before layout. | Flowing |
| Backend to caller | Surface creation, resize, start/present and close return errors. Window/application code adds the operation, retains the error source and returns diagnostics to the example. | Wired |

The native title belongs to the backend window attributes. The diagnostic text belongs to the public error formatter and reaches the example through stderr. The initial checker looked for both literals inside the example file.

## Requirements coverage

| Requirement | Plans | Result |
|---|---|---|
| API-01 | 01 | Satisfied. The application-owned native root uses the public component API. |
| API-02 | 01 | Satisfied. Nested measurement, arrangement and exact paint output pass headlessly. |
| WIN-01 | 02, 04 | Human confirmation pending for visible native portrait and redraw. Host retention, scheduling, scaling and non-square backend/layout wiring are verified. |
| WIN-02 | 03 | Satisfied. Isolation and ordinary/exhausted stale-handle handling passed. |
| WIN-03 | 04 | Human confirmation pending for the restored native frame. Error and suspension semantics passed at the host/backend boundaries. |

### Decision coverage and advisory findings

The decision-coverage query reports the one trackable CONTEXT.md decision honored. No new advisory findings or observed regressions. The experimental parser's pending component lookup is outside the Phase 1 mount path and belongs to Phase 2. The changed implementation has no unreferenced TBD/FIXME/XXX markers or ignored requirement tests.

## Human verification required

The original five-step check is retained below. Startup appearance and clean exit were observed on the earlier build. The remaining evidence concerns the portrait, exposed and restored frames. Native surface setup and teardown changed after that observation.

From the existing checkout in PowerShell, run

```powershell
cargo run --locked --example retained_counter
```

1. At 480×320 logical client size, confirm the white background, centered 320×160 light-gray panel, dark rectangular zero and inset outline.
2. Resize to approximately 320×480. Confirm the panel moves to (24,160) and becomes 272×160 without clipping or swapped axes.
3. Cover and uncover the window. Confirm that the panel and numeral return unchanged.
4. Minimize to zero drawable size and restore. Confirm one usable window displays the same content.
5. Close the window. In the same PowerShell session, enter `$LASTEXITCODE` and confirm it returns `0`.

_Verifier: gsd-verifier_
