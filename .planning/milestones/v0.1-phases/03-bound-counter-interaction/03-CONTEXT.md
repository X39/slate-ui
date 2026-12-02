# Phase 3 — Bound Counter Interaction
Gathered 2026-12-01

<domain>
Bind the retained counter to a Rust view model. Exercise one-way typed properties and commands in plain Rust, report binding diagnostics and measure idle and update work.
</domain>
<decisions>
### Public MVVM contract
- **D-03:** MVVM is core to Slate UI. The owner delegated the notification mechanism after asking for a comparison with WPF-style property-changed notifications. Use a typed Observable<T> for stored properties. The setter owns change detection and notification. Keep model mutation and commands independent of native or renderer handles. — **Reversibility:** costly — replacing this changes the types and setters used by application authors.
- **D-04:** Bindings resolve SXML names when the view is built and retain the resolved property or command. The mounted binding owns a subscription whose lifetime ends on detach, replacement or close. Mutating a retained model after detach must be safe.

### Decided autonomously
- Release internal borrows before invoking external callbacks. Verify safe reentrant reads and subscription teardown.
- Exercise external model writes as well as button activation, unchanged counter writes, and idle frame counts. Exercise the actual counter through the native Windows test harness.
</decisions>
<code_context>
The existing redraw scheduler presents on RedrawRequested. SXML already validates a replacement before mount. Preserve both properties when adding notification and detachment.
</code_context>
<specifics>
GTK-rs demonstrates emitting notify through a generated setter (https://gtk-rs.org/gtk4-rs/stable/latest/book/g_object_properties.html). flo_binding demonstrates typed values, set/get and scoped change observation (https://docs.rs/flo_binding/latest/flo_binding/). For Slate's handwritten model a notifying field makes the mutation and its notification one Rust operation. Start with the existing Binding and Callback vocabulary.
</specifics>
<deferred>
Two-way editing, generated property boilerplate, and cross-thread model mutation are outside this counter milestone.
</deferred>
