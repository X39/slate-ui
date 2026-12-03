---
phase: "07"
slug: compiled-and-runtime-sxml
status: verified
threats_open: 0
asvs_level: 1
created: "2026-12-03"
---

# Phase 7 — Security

| Boundary | Evidence | Disposition |
|---|---|---|
| Input markup to generated Rust | Source names, names, locations, and values are emitted as quoted Rust data. The shared parser rejects unsupported declarations. The build emits a decoded entity as a literal in the incremental check. | Controlled |
| Filesystem to build script | The example reads its declared SXML path and writes its generated file under OUT_DIR. Invalid syntax returns before writing output and fails Cargo. | Controlled |
| Runtime candidate to retained view | Registry and binding construction complete before mount. Invalid replacement preserves the previous root and subscriptions. | Verified by counter and fake-surface tests |
| Cargo dependency graph | The lockfile moves the existing fast-xml dependency to the workspace syntax crate. Third-party lockfile entries are unchanged. | Controlled |
