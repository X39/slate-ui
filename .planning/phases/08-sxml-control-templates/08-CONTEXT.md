# Phase 08 — SXML Control Templates

<domain>
Replace the complete Button visual tree in the retained counter, preserve control behavior, and use the same template assembly for generated and runtime SXML.
</domain>

<decisions>
### Decided autonomously

- [Template declarations] Q: "Where do templates live?" → Selected: "Keyed ControlTemplate declarations under the document element, referenced by Button.Template." — The pre-alpha counter is the initial consumer and the markup is versioned with the source.
- [Ownership] Q: "How do template parts read their owner?" → Selected: "Instantiate a fresh tree with the owning button's literal text and private pressed state." — The scope is contained in the shared assembler and the initial visual factories.
- [Appearance] Q: "What should the sample show?" → Selected: "Reproduce the existing counter button using nested standard visual components." — Existing appearance and input tests already specify it.
- [Verification] Q: "How should template reuse be demonstrated?" → Selected: "Load the counter in both modes and mount a second instance of its template in a headless document." — This extends the existing consumer fixture without adding a desktop run.
</decisions>

<code_context>
The syntax crate emits namespace-resolved, located events. Both loading modes feed those events to `SlateContext` and its factory registry. The retained Button already owns gesture tracking, command invocation and named bounds. StackPanel and TextBlock already support component layout and rendering.
</code_context>

<deferred>
Template inheritance, cross-document resources and a general trigger language.
</deferred>
