---
phase: 01-retained-component-host
reviewed: 2026-12-01T14:16:07Z
depth: standard
files_reviewed: 17
files_reviewed_list:
  - .github/workflows/rust.yml
  - Cargo.toml
  - examples/retained_counter.rs
  - src/abstraction.rs
  - src/application.rs
  - src/color.rs
  - src/components/scrollbar.rs
  - src/data/length.rs
  - src/data/rectangle.rs
  - src/data/size.rs
  - src/lib.rs
  - src/main.rs
  - src/renderers.rs
  - src/renderers/skia/renderer.rs
  - src/sxml.rs
  - src/sxml/parser.rs
  - src/window.rs
findings:
  critical: 10
  warning: 4
  info: 0
  total: 14
  necessity: 0
status: issues_found
---

# Phase 1 code review

## Summary

Reviewed committed changes from `25679a8` through `3dae604` by source inspection. The clean-checkout CI command cannot start. Native surface creation, context switching, display scaling and terminal error handling have failure paths outside the recording tests. No native window was launched for this review.

## Narrative Findings (AI reviewer)

### Critical issues

#### CR-01 · Clean checkouts fail the locked CI build

**BLOCKER** · `.github/workflows/rust.yml:15–17`

Both Cargo invocations require a lockfile. The reviewed Git tree has no `Cargo.lock`, and `.gitignore:8` excludes the locally generated file. Cargo refuses to create it with `--locked`, so CI stops before compiling. Track the validated lockfile and remove its ignore entry.

#### CR-02 · Missing GL configurations panic during startup

**BLOCKER** · `src/renderers/skia/renderer.rs:117–136`

The GL configuration picker unwraps the result of reducing an iterator. The EGL backend filters candidate configurations and can return an empty iterator. The callback then panics before the surrounding error handling can produce a creation diagnostic. Use a fallible selection path with glutin's display/configuration APIs and return a descriptive error when no candidate matches. Cover empty selection without a GPU.

#### CR-03 · An initially zero-sized drawable takes the terminal failure path

**BLOCKER** · `src/renderers/skia/renderer.rs:172–181`

A zero width or height during native startup returns `InvalidDrawableSize` before the host can register the window as suspended. The example then exits instead of retaining the root until a positive resize. Keep the native window and defer GL drawable and Skia target creation until both dimensions are positive. Test startup at zero as well as a transition to zero after mounting.

#### CR-04 · Moving a window between displays leaves the original DPI in effect

**BLOCKER** · `src/application.rs:252–264`, `src/window.rs:33–38`

The host samples the scale factor once and ignores `ScaleFactorChanged`. Moving the counter from a 100% display to a 200% display leaves a 320-unit panel 320 physical pixels wide. Subsequent resize events still use the cached factor. Apply the new scale on that event and arrange and invalidate the retained root using the updated drawable dimensions.

#### CR-05 · A second window leaves the wrong GL context current for the first

**BLOCKER** · `src/renderers/skia/renderer.rs:191–198,282–306`

Each creation makes its context current on the event-loop thread. Redraw and resize later use whichever context is current, even if the native event targets another window. After opening two windows, flushing the first window's Skia context can issue commands against the second window's framebuffer. Make the target window's context current before GPU operations, including resource teardown, and propagate activation failures. Exercise alternating redraw and close across two surfaces.

#### CR-06 · Handling a public presentation error can leave an unclosable window

**BLOCKER** · `src/application.rs:160–181,246–251`, `src/window.rs:192–195`

When a caller handles an error returned by public `App::redraw` or `App::resize` and continues, the slot becomes failed while retaining its native window. Both public close and native CloseRequested reject the failed slot. Its window stays open and can keep the event loop running indefinitely. Allow close and teardown for failed slots while continuing to suppress rendering. Test a handled presentation failure followed by CloseRequested.

#### CR-07 · Executables report success after a terminal application failure

**BLOCKER** · `examples/retained_counter.rs:294–296`, `src/main.rs:43–45`

Both entry points print an error from `run` and then return normally. A launcher or smoke test sees exit code zero even when window creation or presentation failed. Return a failing `ExitCode` after printing the diagnostic, or propagate the error from `main`.

#### CR-08 · The new public parser panics on valid XML

**BLOCKER** · `src/lib.rs:5`, `src/sxml/parser.rs:36–42,99–100`

The library exports `SlateXmlParser::parse`. A valid start tag reaches the unimplemented factory. A valid self-closing root is discarded and the parser panics at EOF. The advertised Result cannot represent either outcome in practice. Keep the unfinished parse entry point crate-private until the SXML phase, retaining the registration types needed by public interfaces.

#### CR-09 · The public scrollbar produces invalid thumb geometry

**BLOCKER** · `src/components/scrollbar.rs:53–64,75–79,230–232`

The default minimum and maximum are equal, so arranging a newly mounted scrollbar produces a NaN thumb offset. A track shorter than twice its thickness also produces negative lengths. In vertical mode the thumb lacks the leading button offset, so a valid minimum value draws it over that button. Define the empty-range behavior, clamp track and thumb dimensions and values, and add the leading thickness on both axes. Exercise defaults, a short track and a vertical minimum in a recording renderer.

#### CR-10 · The scrollbar uses the wrong reference axis for percentage thickness

**BLOCKER** · `src/components/scrollbar.rs:57–60,71–74`

A horizontal scrollbar converts its height against the viewport width, and a vertical scrollbar converts its width against the height. On a 400×100 viewport a horizontal 10% thickness can become 40 pixels instead of 10. Convert horizontal-bar thickness and its height constraint on the vertical axis, and vertical-bar thickness and its width constraint on the horizontal axis.

### Warnings

#### WR-01 · Synthetic window IDs assume a private 64-bit representation

**WARNING** · `src/application.rs:361–364`

The test transmutes a u64 into a platform-dependent type. On 32-bit Windows the HWND-based ID is narrower, so the transmute prevents the test binary from compiling before its size assertion can run. Use winit's public `WindowId::from(value)` conversion.

#### WR-02 · Generation exhaustion permits reuse of a stale handle

**WARNING** · `src/application.rs:137–145`

Saturating addition returns the same generation for every reuse after the counter reaches its maximum. The previous handle can then mutate the replacement window. Retire exhausted slots, using checked addition and selecting another slot. A unit test can seed the counter at its maximum.

#### WR-03 · The CI job has no job-level timeout

**WARNING** · `.github/workflows/rust.yml:10–15`

A stalled native dependency build or test holds the runner until the platform timeout. Set a job-level `timeout-minutes` based on a cold Skia build.

#### WR-04 · DPI recording coverage always runs at scale one

**WARNING** · `examples/retained_counter.rs:313–319,345–379`

The helper fixes both scale factors at one and records logical units. It cannot catch a pixel/unit mix-up or quantify edge rounding at fractional scale. Parameterize scale and physical extent and include a non-unit, odd-sized drawable with expected physical bounds.
