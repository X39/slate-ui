---
phase: "02"
slug: static-sxml-view
created: "2026-12-01"
---

# Phase 2 implementation patterns

| Change | Closest existing implementation | Contract to preserve |
|---|---|---|
| Public registry and loader | `src/sxml/parser.rs` holds the ordered namespace/local-name key, `src/components/scrollbar.rs` uses generic registration | Existing Rust callers can keep `register_component::<T>`. Fallible factories can return application components that implement only the retained trait. |
| External example document | `examples/retained_counter.rs` builds an application-owned root, panel and zero and mounts them in `on_resumed` | Native startup and headless tests load the same `examples/counter.sxml` through the public crate. Rust code supplies component behavior, the document supplies instance order and literals. |
| Text metrics and painting | `src/abstraction.rs` separates measure, arrange and render. `src/renderers/skia/renderer.rs` converts logical lengths into pixels. | Measure during layout, arrange visible prefixes and baselines, render cached runs at the corresponding DPI. The font-free test provider supplies deterministic metrics. |
| Renderer evidence | `examples/retained_counter.rs` records rectangles and translations in its external renderer | Keep the exact existing rectangle checks. Add text to the ordered stream so tests can compare a changed fixture, positions and interleaving. |
| Atomic replacement | `src/application.rs` resolves generational handles. `src/window.rs` installs one root and requests layout/redraw. | Validate the entire candidate before the existing mount. Root identity, draw counts, prior pixels and a subsequent successful retry distinguish rollback from a fresh or frozen view. |
| Native evidence | `tests/e2e/retained_counter_windows.py` discovers Cargo's executable and matches its Win32 PID and HWND | Extend the existing landscape, portrait, occlusion, restore and clean-close sequence. Match each caption word against independent expected masks at the captured DPI. |

The supported counter document belongs beside the external example. The older design sketches under `src/samples/` are separate inputs. Keep the existing corrected built-in namespace in `MyWindow.sxml` and explicitly reject its obsolete spelling in a parser fixture.
