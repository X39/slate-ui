---
phase: 02-static-sxml-view
plan: 01
status: complete
subsystem: sxml
commits: 3
requires: [01-retained-component-host]
provides: [public SXML registry, expanded-name dispatch, external SXML numeral]
requirements-completed: [SXML-02]
completed: 2026-12-01
---

# Phase 2 plan 1 — Registry and application component

The example registers its numeral component and mounts it from the embedded counter document. The registry resolves namespace URIs and local names within element scope. Tests exercise default and prefixed namespaces, escaped URI references and declarative hooks. An incorrect component name fails lookup.

The test-first example change is in 25c7dae. The loader, fixture and mount are in b18e388, with namespace tests and dispatch fixes in ad476e1. Five feature-free example tests and two namespace tests passed. The original Windows lifecycle E2E passed against the SXML-mounted numeral.
