# Phase 2 — Static SXML View

<user_constraints>

## User Constraints (from CONTEXT.md)

### Built-in namespace
- D-02: The sole built-in SXML namespace is `http://slate-ui.dev/schema`. Correct the sample with the www spelling. An element in the www namespace produces an unknown-namespace diagnostic with its source location. — **Reversibility:** costly — the namespace is part of every consumer document.

### Decided autonomously
- Test default and prefixed namespace declarations, including two prefixes for the same URI.
- Build the replacement tree before changing the mounted root so a failed load preserves the current view.

### End-to-end verification

The user requires proper end-to-end testing. Exercise the real supported example, including displayed static SXML content, alongside parser and host tests.

### Deferred Ideas (OUT OF SCOPE)

Observable properties, commands and input activation belong to Phase 3.

</user_constraints>

## Summary

Use the locked XML reader to build a detached tree through a public registry keyed by expanded name. Consume the entire document before passing the root to the existing mount operation. Make the real counter example load its caption and numeral from the same SXML used in its recorder tests. The host already has the required commit point, `self.root = Some(root);`, followed by layout and a redraw request. [VERIFIED: src/window.rs:61-65]

Implement a thin vertical slice first. Parse one actual caption literal, construct its registered parent and leaf, draw it through the recording and native renderers, then extend that path to the second word, the application numeral and diagnostic cases. Preserve the existing sample namespace correction, `<Window xmlns="http://slate-ui.dev/schema"`, already landed in `e134a20`. [VERIFIED: src/samples/MyWindow.sxml:1-4]

## Architectural Responsibility Map

| Capability | Primary owner | Collaborator | Implementation direction |
|---|---|---|---|
| Validate XML and resolve names | SXML reader | Registry | Own the source location, document state, expanded names and error context in the loader. |
| Construct registered components | Public factory registry | Application and built-ins | Dispatch with URI and local name, pass validated literal attributes and ordered children, return an owned component or a construction diagnostic. |
| Commit replacement | Application/window | SXML loader | Pass the detached candidate to the normal public mount operation only after EOF. |
| Measure and arrange caption | Retained layout | Text metrics provider | Measure using the selected native font and cache visible prefixes, baseline and word origins at layout time. |
| Paint glyphs | Native renderer | Recording renderer | Paint the cached strings at their arranged positions. Record the same arguments in headless tests. |
| Prove the result | External sample and desktop harness | Library tests | Check document text/order independently from client pixels, and exercise retained rollback through a host. |

These are recommended task boundaries based on the implemented `pub trait DeclarativeComponent: Component`, `pub fn mount(&mut self, root: Box<dyn Component>)`, and the approved section “Verification”. [VERIFIED: src/abstraction.rs:203-212] [VERIFIED: src/window.rs:61-65] [VERIFIED: .planning/phases/02-static-sxml-view/02-UI-SPEC.md:92-96]

## Project Constraints (from AGENTS.md)

- Use the existing checkout. A new worktree or copy requires specific permission. Create a machine only on specific user instruction. Do not propose one. [VERIFIED: AGENTS.md:3-5]
- Exercise the public traits from an external application target. Keep the view model usable in an ordinary Rust test. Return actionable diagnostics. Preserve the mounted view across updates and measure sample idle/update work in its assigned phase. [VERIFIED: AGENTS.md:10-16]
- Use the roadmap for outcomes, requirements for acceptance and state for current position. Consult the architecture and test maps alongside the current runtime and Phase 1 verification. [VERIFIED: AGENTS.md:19-24]

<phase_requirements>

## Phase Requirements

| ID | Description | Research support |
|---|---|---|
| SXML-01 | A developer can load a document with an XML declaration, a declared namespace, a container, and nested or self-closing elements with literal attributes. The mounted text appears in document order. | Event processing through EOF, ordered factory children, real text run recording and desktop glyph checks. |
| SXML-02 | A developer can reference a registered, application-defined Rust component by its namespace and local name from SXML. | Call an application-owned numeral factory through its expanded name. Exercise the same factory under two prefixes. |
| SXML-03 | Malformed XML, unknown elements or attributes, and invalid property values return errors identifying the source location and offending construct. Loading a broken replacement leaves the previously mounted view usable. | Owned error, precise construct span, detached construction and a post-failure render/resize assertion. |

Requirement text copied from the declarative views section. [VERIFIED: .planning/REQUIREMENTS.md:18-22]

</phase_requirements>

## Standard Stack

| Use | Locked release | Evidence |
|---|---|---|
| Event-based XML | `name = "fast-xml"`, `version = "0.23.1"` | [VERIFIED: Cargo.lock:540-543] Published 2022-05-30. [CITED: https://crates.io/api/v1/crates/fast-xml/0.23.1] |
| Native rendering | `name = "skia-safe"`, `version = "0.80.1"` | [VERIFIED: Cargo.lock:1599-1602] Published 2024-11-18. [CITED: https://crates.io/api/v1/crates/skia-safe/0.80.1] |
| Window and events | `name = "winit"`, `version = "0.30.5"` | [VERIFIED: Cargo.lock:2310-2313] Published 2024-08-08. [CITED: https://crates.io/api/v1/crates/winit/0.30.5] |
| Regression oracle | Cargo tests, Windows Python harness and Pillow | The harness already calls `ImageGrab.grab` and finds the Cargo-reported executable. [VERIFIED: tests/e2e/retained_counter_windows.py:46-55] [VERIFIED: tests/e2e/retained_counter_windows.py:85-103] |

Plan zero package installations. Preserve the feature boundary `#[cfg(feature = "skia-gl")]` around native modules. [VERIFIED: src/lib.rs:8-13]

## Architecture Patterns

```mermaid
flowchart LR
    S[Source name and UTF-8 document] --> X[Read events and retain source offsets]
    X --> N[Resolve element and attributes]
    R[Built-in and application factories] --> B[Build detached nodes in document order]
    N --> B
    B --> V{Single complete valid root at EOF?}
    X -->|XML error| E[Return located diagnostic]
    N -->|Name or literal error| E
    B -->|Construction error| E
    V -->|No| E
    V -->|Yes| M[Mount once in live window]
    M --> L[Measure and arrange retained tree]
    L --> D[Render caption words and application numeral]
    D --> G[Skia drawable]
    D --> T[Recording renderer]
```

### Reader and diagnostic boundary

1. Keep input as a borrowed UTF-8 string and carry its caller-supplied source name into an owned error implementing Rust Error and Display. Capture event start before each read, keep trimming disabled and translate offsets to **1-based line and Unicode-scalar column** only on failure. Treat CRLF as one line break. Preserve the start of the actual offending name or attribute on multiline tags. For checked attribute iteration, its key borrows the start-tag bytes. Calculate its offset relative to the tag's byte slice and add the source offset of the tag content. Use checked offsets with a fallback to the tag location for reader-level syntax errors. Test a multibyte preceding character, multiline attribute, CRLF and repeated words so a global substring search cannot pass. The reader exposes `buffer_position` and checked attribute errors carry relative positions. [CITED: https://docs.rs/fast-xml/0.23.1/fast_xml/struct.Reader.html] [CITED: https://docs.rs/fast-xml/0.23.1/fast_xml/events/attributes/enum.AttrError.html]
2. Read the prolog, root and trailing content as one document. Accept an optional UTF-8 XML 1.0 declaration at the beginning, comments and XML whitespace, one paired or empty root, and literal attributes. Check declaration fields/order, end-name matching, dangling/truncated markup, unexpected EOF/open stack, duplicate roots and trailing non-whitespace. For unsupported node kinds return a located error. Use one construction path for empty and paired elements. Ignore formatting whitespace between children. Do not trim literal attribute strings. The old parser currently has `return Ok(old_top);` during a close and `Ok(Event::Empty(ref e)) => {}`. [VERIFIED: src/sxml/parser.rs:82-101]
3. Use the pinned reader's scoped event lookup (`read_namespaced_event`) and a reusable namespace buffer held across events. The crate implements a pending-pop for end/empty events, installs declarations for the declaring element, scans declaration attributes without duplicate checks, and retains their raw byte values. Validate every original attribute independently, including namespace declarations, decode namespace values for URI comparison, validate qualified-name shape and reject an undeclared prefix. Consume declarations before component properties, apply the default namespace only to element names, and reject duplicate properties by expanded name. Keep the original token spelling for the diagnostic. W3C defines scope, attribute uniqueness and the default namespace rules. [CITED: https://docs.rs/fast-xml/0.23.1/fast_xml/struct.Reader.html] [CITED: https://docs.rs/crate/fast-xml/0.23.1/source/src/reader.rs] [CITED: https://www.w3.org/TR/REC-xml-names/]
4. Distinguish an unbound prefix, an unregistered namespace and a missing local name in a known namespace. For the rejected www spelling, include the canonical URI and the element using it. Decode XML escapes once, reject raw markup in a literal, unknown entities, invalid XML characters, disallowed attributes and invalid typed values. Ensure reported values are the ones the factory actually received. Use an actual typed property with defined constraints in the sample or a registered test fixture and verify a valid value, a bad token and a range violation. [VERIFIED: .planning/phases/02-static-sxml-view/02-UI-SPEC.md:64-75] [CITED: https://www.w3.org/TR/xml/#AVNormalize]

### Registry and atomic replacement

Keep the existing `namespace: String` and `name: String` key and the generic registration path for existing declarative components. Add a fallible factory taking attributes with locations and ordered owned children, returning a boxed renderable component. A registered leaf may use just the Component trait through a closure. Supply an adapter for current declarative constructors so existing ScrollBar registration still builds. Make built-in registration consistent through public constructors/defaults. Have each factory consume only its own known properties, rejecting leftovers with their spans, and reject children at a leaf with the offending child's location. Building the tree must have no access to the live host. [VERIFIED: src/sxml/parser.rs:7-40] [VERIFIED: src/abstraction.rs:203-212] [VERIFIED: src/components/scrollbar.rs:31-35]

Return the candidate from the public loader. The application or a thin convenience method calls its existing validated mount once on success. A stale handle still fails through `self.resolve_mut(handle, AppWindow::is_operable)?`. A failed parse must make zero mount/layout/redraw calls and must leave the same root available for a later redraw/resize. Test successful replacement as well, including that the old root is released exactly once after success. [VERIFIED: src/application.rs:208-216] [VERIFIED: src/window.rs:61-69] [VERIFIED: .planning/phases/02-static-sxml-view/02-CONTEXT.md:11-19]

### Native text and layout

Keep a backend-neutral text-measurement interface that layout can use without a mutable draw surface. Inject the native font metrics into the sample's caption component factory and a deterministic provider into headless tests. Cache the selected typeface once. Measure advance, ascent and descent at the size used for drawing. If measuring at physical DPI, divide metrics back into logical units before arranging. A paint call should consume the arranged string, baseline, label style and color. The component trait's `measure` and `arrange` take a size and scale, and `render` alone takes a renderer. The native backend already converts drawable coordinates in `scale.to_pixels`. [VERIFIED: src/abstraction.rs:162-200] [VERIFIED: src/renderers/skia/renderer.rs:182-215]

Select Segoe UI Semibold via the system font manager, falling back to an available system sans-serif; use the same selected face for width and paint. Use `Font::measure_str` advance, `Font::metrics` and `Canvas::draw_str` at a baseline. No paragraph framework is needed for the two static words. For the simple-text path, keep measurement and painting consistent for the same UTF-8 run. Retain the feature-free recorder. [CITED: https://github.com/rust-skia/rust-skia/blob/0.80.1/skia-safe/src/core/font.rs] [CITED: https://github.com/rust-skia/rust-skia/blob/0.80.1/skia-safe/src/core/font_mgr.rs] [CITED: https://github.com/rust-skia/rust-skia/blob/0.80.1/skia-safe/src/core/canvas.rs]

Keep the sample root/panel geometry and application-owned outlined zero. Replace the hardwired `zero: Zero` and programmatic `Box::new(CounterRoot::default())` construction on the sample path with children supplied by the actual checked-in document. Give its two literal sibling labels an ordered caption container. Arrange the line using the sum of advances and one logical gap between visible words. Fit leading text at valid UTF-8 boundaries, stop at the first truncation, center the resulting line, and suppress the whole line when it would breach the numeral clearance. Cache the arranged positions and prefixes. Draw panel fill, caption, numeral and outline in that order. Preserve existing reference pixels at both viewport sizes and test fractional DPI. [VERIFIED: examples/retained_counter.rs:136-148] [VERIFIED: examples/retained_counter.rs:284-296] [VERIFIED: .planning/phases/02-static-sxml-view/02-UI-SPEC.md:28-46] [VERIFIED: .planning/phases/02-static-sxml-view/02-UI-SPEC.md:83-96]

## Don't Hand-Roll

| Problem | Use | Test |
|---|---|---|
| Tokenization and entity decoding | Pinned event reader and checked attribute decoder | Both empty/paired forms, escaped literal and malformed syntax |
| Font measurement and rasterization | The selected Skia typeface, Font and Canvas | Recorded logical geometry and independently recognized native words |
| Root replacement | Detached local candidate and the existing mount | Original content on redraw/resize after a late candidate failure |
| Native test launch | Existing Cargo/Win32/Pillow harness | Validate real client pixels, process identity and exit |

The approved specification explicitly calls for “distinguishable glyph evidence” and a “recording renderer”. [VERIFIED: .planning/phases/02-static-sxml-view/02-UI-SPEC.md:92-96]

## Common Pitfalls

- **Returning at the first completed root.** Keep consuming to EOF. Include a completed candidate followed by another root, trailing invalid text or truncated trailing markup. Use an unchanged mounted tree as the failure oracle. [VERIFIED: src/sxml/parser.rs:82-101]
- **Dropping source positions when collecting literals.** Capture spans while the opening event and bytes are available. For a registered factory's value error, attach the precise property token and preserve its supplied reason. [CITED: https://docs.rs/fast-xml/0.23.1/fast_xml/events/attributes/struct.Attribute.html]
- **Namespace leakage.** Exercise nested rebinding on an empty leaf and a paired container, then resolve a sibling with the original prefix. Check two aliases, declarations on the element itself, unqualified properties in a default namespace, and same local name in two URIs. [CITED: https://www.w3.org/TR/REC-xml-names/#scoping]
- **Headless-only success.** Add a word-specific mask assertion to the existing uncovered-frame branch, where `image.getpixel` currently checks colors. Keep the covered-window assertions independent. Verify that swapping two expected masks or blanking the caption makes the oracle fail. [VERIFIED: tests/e2e/retained_counter_windows.py:85-103] [VERIFIED: .planning/phases/02-static-sxml-view/02-UI-SPEC.md:92-96]

## Code Examples

Illustrative sequencing for the proposed loader API. Parameter names here represent caller-owned values.

```rust
let candidate = registry.load(source_name, source_text)?;
app.mount(handle, candidate)?;
```

The proposed first call owns validation through EOF. The second call already accepts `root: Box<dyn Component>`. [VERIFIED: src/application.rs:208-216]

```rust
let (advance, _) = font.measure_str(word, None);
let (_, metrics) = font.metrics();
// In layout, use the advance and metrics to compute the shared baseline.
// In the native renderer, paint at the converted, arranged origin.
canvas.draw_str(word, baseline_origin, &font, &paint);
```

These operations are present in the pinned font and canvas implementations. [CITED: https://github.com/rust-skia/rust-skia/blob/0.80.1/skia-safe/src/core/font.rs] [CITED: https://github.com/rust-skia/rust-skia/blob/0.80.1/skia-safe/src/core/canvas.rs]

## Environment Availability

| Dependency | Direct check on this checkout | Planning impact |
|---|---|---|
| Windows Rust/Cargo | Both report 1.93.0-nightly. Locked offline library tests passed with 7 feature-free and 26 default-feature tests. [VERIFIED: local tool output, 2026-12-01] | Use the checked-in lockfile and ordinary Cargo commands. |
| External recorder example | All 4 feature-free example tests passed. [VERIFIED: local cargo test output, 2026-12-01] | Keep the current measurement, geometry and scaling tests. |
| Python/Pillow/Segoe UI | Python 3.11.9, Pillow 12.1.1. Pillow loaded the Windows file seguisb.ttf and identified its family/style as Segoe UI/Semibold. [VERIFIED: local Python font probe, 2026-12-01] | Generate independent expected masks for each word at the window's DPI. |
| Desktop E2E | Existing Phase 1 verification records “Three consecutive runs” of the native harness. [VERIFIED: .planning/phases/01-retained-component-host/01-VERIFICATION.md:104-106] | Execute the upgraded harness on the existing unlocked desktop after implementation. |

## Validation Architecture

Use Cargo's built-in test harness and the existing Python unittest. The research run establishes a Phase 1 baseline. All Phase 2 tests below are **planned**. No separate framework or installation is required. [VERIFIED: local baseline commands, 2026-12-01]

| Req | Level and fixture | Automated command | Existing coverage / Wave 0 gap |
|---|---|---|---|
| SXML-01 | Parser with declaration, default/prefixed forms, ordered siblings, empty and paired tags, escaped attributes and indentation | `cargo test --locked --no-default-features --lib sxml` | Add table-driven cases to the parser module. |
| SXML-01 | External recording sample with the exact two strings and a swapped/changed source fixture; verify order, baseline, gap, centering, truncation, short/narrow suppression and fractional DPI | `cargo test --locked --no-default-features --example retained_counter` | Extend existing recorder to capture ordered typed rectangle/text operations. Keep its original rectangle oracles. |
| SXML-02 | Same local name in two URI registrations, aliases for one URI and nested prefix shadowing/unwind. Confirm the application factory constructs the visible numeral. | `cargo test --locked --no-default-features --example retained_counter` | Supply document and registry via the public API from the external example. Check wrong/missing registration fails by name and location. |
| SXML-03 | Negative fixtures for declaration, malformed/nested/truncated/extra-root XML, unknown namespace/element/property, duplicate property, invalid typed value and disallowed children. Assert owned errors, source name, exact line/column, construct and useful reason. | `cargo test --locked --no-default-features --lib sxml` | Add checked fixtures. A panic or process exit fails the ordinary Rust test. |
| SXML-03 | Successful mount, failed replacement with a valid first child and invalid later child, then redraw and resize. Compare the **old text and numeral operations** and root drop/counts. Perform a successful retry and verify the replacement paints. | `cargo test --locked --lib replacement` | Extend the existing fake surface/window host. Exercise the same public load-and-mount sequence used by the example. |
| SXML-01/02 | Real example displays both words and outlined zero on initial landscape, portrait, uncover and restore; clean close | `python tests/e2e/retained_counter_windows.py` | Extend the existing client-capture oracle. Check the two correctly located word masks separately. |

**Desktop oracle.** Render each expected word with Pillow from the OS semibold face at the measured window scale, independently of the parser and renderer. Crop the caption band using the specified logical top inset and panel extent. Derive a luminance/contrast mask relative to panel fill, allow small rasterization and origin variation and compare expected word-specific patterns in left-to-right order within that band. Check relative fit to the *other* word mask as a negative control. Verify both expected word crops survive capture at both real sizes. Exercise the oracle itself with known blank and swapped masks before relying on its positive result. An unlocked desktop is required during capture. [VERIFIED: tests/e2e/retained_counter_windows.py:1-10] [VERIFIED: .planning/phases/02-static-sxml-view/02-UI-SPEC.md:83-96]

**Sampling.** Run each row's targeted command on the relevant task. Require a positive executed-test count when using a filter. At wave boundaries run `cargo test --locked --all-targets` and the feature-free example command. At the phase gate require the upgraded native harness and full Rust suite to pass. Keep the native run distinct in verification because a Cargo pass alone does not capture displayed pixels. [VERIFIED: tests/e2e/retained_counter_windows.py:46-55] [VERIFIED: .planning/phases/02-static-sxml-view/02-CONTEXT.md:18-20]

## Security Domain

Use the ASVS 5.0.0 V1.5 safe-deserialization and V2 input-validation principles for local document loading. Reject DTDs and custom/external entities with located diagnostics. Resolve component types solely from registered factories. Treat namespace URIs as identifiers, with no network or file lookup. Return errors for unsupported constructs before a detached candidate can replace the active view. Authentication, session, network authorization and key management have no role in this phase's local data flow. [CITED: https://github.com/OWASP/ASVS/blob/master/5.0/en/0x10-V1-Encoding-and-Sanitization.md] [CITED: https://github.com/OWASP/ASVS/blob/master/5.0/en/0x11-V2-Validation-and-Business-Logic.md] [CITED: https://www.w3.org/TR/REC-xml-names/]

## State of the Art

For this checkout, plan against the locked API and the Phase 1 retained host. The old parser's `Box<&dyn Error>`, missing factory lookup and unreachable placeholder branches need replacement. Keep the checked-in example as the external consumer and extend its existing desktop test with text evidence. [VERIFIED: src/sxml/parser.rs:35-57] [VERIFIED: src/sxml/parser.rs:100-133] [VERIFIED: tests/e2e/retained_counter_windows.py:104-145]

## Assumptions Log

No user decisions are pending. The proposed public factory shape, internal metrics provider and mask algorithm are implementation recommendations.

## Open Questions

RESOLVED — Calibrate the mask tolerance against actual native output and verify blank and swapped-word negative controls in plan 02-04. This empirical calibration is part of the E2E implementation task. [VERIFIED: .planning/phases/02-static-sxml-view/02-UI-SPEC.md:92-96]

## Sources

Direct repository evidence is cited at each implementation seam. Cross-checked external documentation uses the research provider's **MEDIUM** confidence classification. Main sources are the pinned fast-xml Reader and source, W3C namespace recommendation, pinned rust-skia font/canvas source and OWASP ASVS 5.0.0. [VERIFIED: local research confidence classifier, 2026-12-01]

## Metadata

Research date 2026-12-01. Overall confidence **MEDIUM**. The baseline tests and pinned APIs have direct evidence. Native word-mask tolerance requires the implemented caption on the target display. Revisit after a change to the locked dependencies, approved visual contract or supported desktop.
