# Phase 7 — Discussion Log

**Date** 2026-12-03

## Decided autonomously

- D-01. Share syntax and construction rules. The internal representation can evolve with coordinated changes to the workspace crates.
- D-02. Use an opt-in compiler module in a workspace crate with the existing XML dependency. This adds a Cargo authoring choice without changing the existing runtime call sites.
- D-03. Generate the default counter and reuse its existing runtime file flags. The example can change defaults without a data migration.
- D-04. Reuse headless parity tests and replacement checks. Test coverage can evolve with the existing fixture.
