---
phase: "05"
slug: headless-ui-test-framework
status: verified
threats_open: 0
asvs_level: 1
created: "2026-12-02"
---

# Phase 5 — Security

## Trust Boundaries

| Boundary | Data crossing |
| --- | --- |
| Caller to SXML parser and retained host | Source text and view-model members |
| Fixture to pointer routing | Named target and logical pointer coordinates |
| Model to render scheduler | Invalidation notification and mount identity |
| Cargo configuration to library | Enabled features and public test exports |

## Threat Register

| Threat ID | Severity | Disposition | Evidence | Status |
| --- | --- | --- | --- | --- |
| T-05-01 | High | Mitigate | `RecordedFrame::named_bounds` rejects absent and duplicate names. `HeadlessFixture::click` validates usable geometry before sending pointer events. Recorder and geometry unit tests exercise the failure paths. | Closed |
| T-05-02 | Medium | Mitigate | `HeadlessFixture::advance` consumes one pending notification and renders at most once. The render-time invalidation test verifies another write is handled by the next advance. | Closed |
| T-05-03 | High | Mitigate | `ViewHost::binding_wake` checks the current mount identity. Native close, failure, and suspension paths preserve observer lifecycle. Existing fake-surface binding tests verify those transitions. | Closed |
| T-05-04 | Low | Accept | The recorder captures primitives supplied by components to the caller’s renderer. The non-default feature confines that inspection API to consumers who opt in. | Closed |
| T-05-05 | Medium | Mitigate | Cargo leaves `headless-test` out of default features. `src/lib.rs` gates test exports. Both feature-off release checks passed. | Closed |
| T-05-SC | High | Mitigate | Phase 5 adds no package dependency. `Cargo.lock` has no Phase 5 changes. | Closed |

## Accepted Risks Log

| Threat | Acceptance |
| --- | --- |
| T-05-04 | Plan 05-01 accepts local inspection of rendered content through the opt-in recorder. |

## Security Audit

| Date | Threats found | Closed | Open |
| --- | --- | --- | --- |
| 2026-12-02 | 6 | 6 | 0 |
