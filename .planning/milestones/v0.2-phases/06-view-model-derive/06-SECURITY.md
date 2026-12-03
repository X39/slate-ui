---
phase: "06"
slug: view-model-derive
status: verified
threats_open: 0
asvs_level: 1
created: "2026-12-03"
---

# Phase 6 — Security

## Trust Boundaries

| Boundary | Data crossing |
| --- | --- |
| SXML to runtime bindings | Property and callback names, followed by owned members |
| Model to bound observers | Shared display state and subscription notifications |
| Derive declaration to generated lookup | Field role, exact string key, and type |
| Cargo manifest to macro host | Runtime crate identity, name, and locked host packages |

## Threat Register

| Threat ID | Severity | Disposition | Evidence | Status |
| --- | --- | --- | --- | --- |
| T-06-01 | Medium | Mitigate | `Bindings::command` checks the resolved member kind before retaining it. Button activation still requires an armed release inside the button. Diagnostic, headless cancellation and fake-surface stale-activation tests passed. | Closed |
| T-06-02 | Medium | Mitigate | The derive emits only explicitly marked fields and quotes keys as string literals. Derived retained SXML binding and unmarked-field tests passed. | Closed |
| T-06-03 | Medium | Mitigate | The macro checks name reachability and collisions across roles before emitting Rust. Expansion tests and public SXML entity and exact-case tests passed. | Closed |
| T-06-04 | Medium | Mitigate | The macro resolves the runtime's package identity, parses the resulting Cargo name as an identifier, and emits a qualified path. The aliased consumer and same-package retained counter passed their independent targets. | Closed |
| T-06-05 | Low | Mitigate | An observable clone shares both storage and listeners. The non-Clone value test records one notification for one change. | Closed |
| T-06-SC | High | Mitigate | The lockfile diff adds two local package entries and one optional root edge. The audited registry versions, sources and checksums are unchanged. Locked tests and separate dependency graphs confirm derive isolation. | Closed |

## Accepted Risks Log

No accepted risks.

## Security Audit

| Date | Threats found | Closed | Open |
| --- | --- | --- | --- |
| 2026-12-03 | 6 | 6 | 0 |
