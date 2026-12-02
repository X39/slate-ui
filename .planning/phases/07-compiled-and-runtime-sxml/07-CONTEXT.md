# Phase 7 — Compiled and Runtime SXML

Gathered 2026-12-03.

<domain>

Deliver SXML-04 and SXML-05. Generate Rust for the real retained counter at Cargo build time and preserve explicit runtime loading of the same source. Prove incremental rebuilds, source diagnostics, and retained replacement behavior.

</domain>

<decisions>

### Decided autonomously

- **D-01:** Share XML syntax and source tracking between build time and runtime. Generated Rust carries resolved names, decoded values, and source positions. Both paths use the existing registry, factories, bindings, and retained view.
- **D-02:** Use a Cargo build dependency that emits an includable Rust expression into OUT_DIR and tracks the input file. Keep model-dependent and registry-dependent validation at construction, where both are available.
- **D-03:** Use generated Rust for the retained counter's default startup. Keep its explicit file-based initial and replacement arguments on the runtime path.
- **D-04:** Use the headless counter and recording renderer to compare both paths. Keep the existing rejected-replacement pointer cancellation and subscription behavior.

</decisions>

<canonical_refs>

- AGENTS.md
- .planning/ROADMAP.md and .planning/REQUIREMENTS.md
- Phase 05 and 06 context and verification
- src/sxml/parser.rs, src/view_host.rs, and src/application.rs
- examples/retained_counter/bound_counter.sxml and tests/headless_counter.rs

</canonical_refs>

<code_context>

The existing parser couples strict XML namespace processing to registered factories. Factories run in source traversal order and validate control structure and binding kinds. Application and headless replacement load a candidate before exchanging the retained root.

</code_context>

<specifics>

Compile the same bound_counter.sxml consumed through the explicit runtime path. Preserve the existing visual tree, pointer states, and view-model contract.

</specifics>

<deferred>

Control templates are Phase 08.

</deferred>
