# Roadmap — Slate UI

- [v0.1 — Working SXML example](milestones/v0.1-ROADMAP.md) shipped on 2026-12-02 with all four phases complete.

## v0.2 — Headless testing, code generation, and SXML styling

Establish the headless counter as a repeatable baseline, then generate the model lookup and compile the view. Finish with a counter that exercises full control templates through both SXML loading paths.

## Phases

- [x] **Phase 5: Headless UI Test Framework** - Drive and inspect a retained view through ordinary Rust tests. (completed 2026-12-02)
- [x] **Phase 6: View-Model Derive** - Generate member lookup for the counter's observable property and command. (completed 2026-12-03)
- [x] **Phase 7: Compiled and Runtime SXML** - Compile SXML into Rust while keeping runtime loading available for the same document. (completed 2026-12-03)
- [x] **Phase 8: SXML Control Templates** - Style the counter's button in SXML and verify equivalent behavior in both paths. (completed 2026-12-03)

## Phase Details

### Phase 5: Headless UI Test Framework

**Goal** — A Rust consumer can test the actual SXML counter and its view model without opening a native window.
**Depends on**: v0.1 baseline
**Requirements**: TEST-01, TEST-02, TEST-03

**Success Criteria** (what must be TRUE):

1. An ordinary consumer Cargo test mounts the real counter's SXML and model with graphics features disabled.
2. A test drives logical pointer events through production handlers, advances pending work explicitly, and can assert rendered text, geometry, and frame counts.
3. A click increments once, a cancelled gesture leaves the count unchanged, and an external model write updates rendered text.
4. Idle checks observe zero extra frames. After a rejected replacement, the old view still renders and responds to input.

**Plans**

- [x] [05-01-PLAN.md](phases/05-headless-ui-test-framework/05-01-PLAN.md) — Shared retained view host and consumer headless counter tests.

### Phase 6: View-Model Derive

**Goal** — A Rust author can expose observable properties and commands to SXML through a derive.
**Depends on**: Phase 5 for counter interaction acceptance
**Requirements**: MVVM-05

**Success Criteria** (what must be TRUE):

1. The counter uses the derive to expose its property and command. Its headless binding and interaction checks still pass.
2. Invalid member declarations produce actionable compile errors, and a handwritten implementation still works with the same SXML binding contract.

**Plans**

- [x] [06-01-PLAN.md](phases/06-view-model-derive/06-01-PLAN.md) — Shared properties and owned commands through the handwritten model.
- [x] [06-02-PLAN.md](phases/06-view-model-derive/06-02-PLAN.md) — Public opt-in derive through the retained headless counter.
- [x] [06-03-PLAN.md](phases/06-view-model-derive/06-03-PLAN.md) — Full derive grammar, diagnostics, and renamed consumer verification.

### Phase 7: Compiled and Runtime SXML

**Goal** — A consumer can choose generated Rust or runtime loading for the counter's SXML.
**Depends on**: Phase 5 for acceptance coverage, Phase 6 for the shared counter model
**Requirements**: SXML-04, SXML-05

**Success Criteria** (what must be TRUE):

1. Cargo builds a counter application using generated Rust construction code. It mounts and binds with no runtime XML source or parse step.
2. Editing the input SXML and rebuilding changes the generated view, including on an incremental build.
3. The same source can be loaded explicitly at runtime. Invalid markup identifies the source location and preserves the previously mounted view when attempted as a replacement.

**Plans**

- [x] [07-01-PLAN.md](phases/07-compiled-and-runtime-sxml/07-01-PLAN.md) — Generate the retained counter, preserve explicit runtime loading, and verify both paths.

### Phase 8: SXML Control Templates

**Goal** — A consumer can use SXML to replace the button's full visual tree and run the styled counter in either loading mode.
**Depends on**: Phases 5 and 7
**Requirements**: STYLE-01, STYLE-02, STYLE-03, SXML-06

**Success Criteria** (what must be TRUE):

1. A custom SXML template replaces the button's full visual structure with nested elements that use Slate's standard layout and rendering.
2. Two button instances can reuse that template. Each presents its own content and responds visually to its own interaction state.
3. Clicking a templated button invokes the command once. A cancelled gesture invokes no command.
4. The same styled counter document yields equivalent rendered output, model updates, and command behavior through compiled and runtime SXML.

**Plans**

- [x] [08-01-PLAN.md](phases/08-sxml-control-templates/08-01-PLAN.md) — Assemble per-button visual trees and verify the styled counter in both SXML modes.

## Progress

| Phase | Plans Complete | Status | Completed |
|-------|----------------|--------|-----------|
| 5. Headless UI Test Framework | 1/1 | Complete    | 2026-12-02 |
| 6. View-Model Derive | 3/3 | Complete    | 2026-12-03 |
| 7. Compiled and Runtime SXML | 1/1 | Complete    | 2026-12-03 |
| 8. SXML Control Templates | 1/1 | Complete    | 2026-12-03 |
