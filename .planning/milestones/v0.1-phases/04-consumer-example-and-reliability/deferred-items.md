# Deferred Items

| Category | Item | Status | Found During |
| --- | --- | --- | --- |
| Existing lint warning | `src/abstraction.rs` imports `Scalable` but does not use it. | Resolved | Locked build and test gates |
| Existing lint warning | `src/data/length.rs` imports `std::ops::Add` but does not use it. | Resolved | Locked build and test gates |
| Existing lint warning | `src/data/scale_scope.rs` imports `Size` but does not use it. | Resolved | Locked build and test gates |
| Existing lint warning | `src/components/scrollbar.rs::measure` does not use its `scale` argument. | Resolved | Locked build and test gates |

The v0.2 closeout removed the three unused imports and marked the unused measurement parameter explicitly.
