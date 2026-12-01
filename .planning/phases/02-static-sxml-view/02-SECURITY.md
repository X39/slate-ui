---
phase: 02-static-sxml-view
status: secured
asvs_level: 1
threats_total: 11
threats_open: 0
---

# Phase 2 security audit

The independent audit verified all 11 unique threats from the four plans on the final working tree. The blocking threshold is high.

| Threat | Verified mitigation |
|---|---|
| T-02-01 | Resolve each URI/local-name pair after collecting all declarations on that tag. Restore scope after leaving the element. |
| T-02-02 | Dispatch to a local registered factory and treat namespace URIs as identifiers. |
| T-02-03 | Validate declarations, attributes, document boundaries and trailing content through EOF. |
| T-02-04 | Reject unsupported markup declarations before reader dispatch and restrict entity decoding to supported XML references. |
| T-02-05 | Reject duplicate expanded properties and invalid reserved bindings. Exercise the exact built-in URI. |
| T-02-06 | Bound prefix fitting at scalar boundaries and constrain text to available space. |
| T-02-07 | Draw arranged children in document order. Verify swapped siblings with the recorder. |
| T-02-08 | Resolve the live handle and fully construct the candidate before replacing the current root. |
| T-02-09 | Match the real window to its child PID and compare its words to independent mask, baseline and color controls. |
| T-02-10 | Consume each replacement once, bound native waits and clean up test-owned windows and processes. |
| T-02-SC | Use the tracked Cargo lockfile and existing Pillow test harness. The phase adds no package dependency. |

Evidence is in the scoped parser tests, public replacement host test, external example recorder and five Windows desktop tests. All seven code review findings are resolved in 02-REVIEW.md.
