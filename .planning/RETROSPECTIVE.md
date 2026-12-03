# Milestone retrospective

## v0.1 — Working SXML example

The first consumer guide exposed custom layout and rendering before the binding model. Reader feedback led to a smaller SXML-only counter and a separate advanced host fixture. The approved guide explains the observable update separately from its optional simulated service.

Headless tests cover the counter from SXML click to updated text. Repeated native tests occupied the developer desktop, so interactive runs require explicit scheduling. A reusable headless UI test host remains the proposed follow-on phase.

## v0.2 — Headless testing, code generation, and SXML styling

The retained counter now passes through the same component and binding factories in compiled and runtime SXML. The headless recorder compares complete frames across mount, press, cancellation, command invocation, and external model writes. It also checks that invalid replacements preserve the mounted view.

The scheduled Windows run passed eight cases. Three replacement cases failed at their initial screenshot checks and passed on a targeted rerun. Automated phase acceptance used the recorder and ordinary Rust tests. Four compiler warnings carried forward from v0.1 were resolved during closeout.
