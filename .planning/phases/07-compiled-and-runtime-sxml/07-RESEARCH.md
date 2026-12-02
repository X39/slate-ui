# Phase 7 — Research

The current runtime uses fast-xml plus local validation for namespaces, declarations, attributes, and text. Isolate that behavior from factory calls while preserving streamed validation order. Compile XML into static Rust constructor data. Resolve application factories and binding handles when assembling the tree so consumer extensions and diagnostics continue to use existing contracts.

A Cargo build script writes generated Rust into OUT_DIR and emits a rerun-if-changed directive for the SXML input. Cargo monitors the path on incremental builds. [Cargo Build Scripts](https://doc.rust-lang.org/cargo/reference/build-scripts.html#rerun-if-changed)

Start with compilation of the real counter as the vertical slice. Follow with runtime and generated parity, explicit replacement failure, and an incremental rebuild with a temporarily edited SXML input and no clean.
