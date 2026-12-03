---
phase: 07-compiled-and-runtime-sxml
plan: "01"
status: complete
completed: 2026-12-03
requirements-completed: [SXML-04, SXML-05]
key-files:
  created: [build.rs, slate-ui-sxml/Cargo.toml, slate-ui-sxml/src/lib.rs, slate-ui-sxml/src/codegen.rs, slate-ui-sxml/src/syntax.rs, src/sxml/compiled.rs]
  modified: [Cargo.toml, Cargo.lock, ReadMe.md, examples/retained_counter.rs, examples/retained_counter/view.rs, src/application.rs, src/sxml.rs, src/sxml/parser.rs, src/sxml/parser/tests.rs, src/view_host.rs, tests/headless_counter.rs]
coverage:
  - id: D-01
    description: Shared XML syntax and factory construction preserve behavior.
    requirement: SXML-05
    verification:
      - kind: integration
        ref: compiled_and_runtime_counters_render_and_respond_identically
        status: pass
    human_judgment: false
  - id: D-02
    description: Cargo emits Rust and tracks the source file on incremental builds.
    requirement: SXML-04
    verification:
      - kind: command
        ref: Incremental edit and restore of bound_counter.sxml
        status: pass
    human_judgment: false
  - id: D-03
    description: The counter uses generated Rust by default and loads runtime files explicitly.
    requirement: SXML-04
    verification:
      - kind: integration
        ref: compiled_construction_does_not_parse_xml
        status: pass
    human_judgment: false
  - id: D-04
    description: Bad runtime replacement keeps the counter usable.
    requirement: SXML-05
    verification:
      - kind: integration
        ref: compiled_and_runtime_counters_render_and_respond_identically
        status: pass
    human_judgment: false
---

# Phase 7 Plan 1 Summary

Cargo tracks the real retained counter SXML and emits located Rust instructions into OUT_DIR. The counter mounts generated views by default and reads a runtime document when explicitly given a filename. Both paths use the same registry, factories, bindings, and retained host.

The graphics-free suite covers frame equality and replacement recovery. An incremental build changed the generated caption from `Counter` to `Counter & Count`. A malformed change failed at the original location. Restoring the original bytes restored the generated caption.

## Task Commits

- **Task 1:** `d5f0653` adds shared syntax, generation and prepared mounting.
- **Task 2:** `32f9c53` adds parity and location checks and documents both entry points.
  - `3a292f7` includes the generated expression in the example and integration targets.
