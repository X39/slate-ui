# Phase 2 — Static SXML View
Gathered 2026-12-01

<domain>
Load the static counter view from a validated document, including a component defined by the application. Retain the mounted view when loading its replacement fails.
</domain>
<decisions>
### Built-in namespace
- **D-02:** The sole built-in SXML namespace is `http://slate-ui.dev/schema`. Correct the sample with the www spelling. An element in the www namespace produces an unknown-namespace diagnostic with its source location. — **Reversibility:** costly — the namespace is part of every consumer document.

### Decided autonomously
- Test default and prefixed namespace declarations, including two prefixes for the same URI.
- Build the replacement tree before changing the mounted root so a failed load preserves the current view.
</decisions>
<code_context>
The prototype registry stores namespace and local name. Phase 1 provides the retained component host and container-owned child traversal. Reuse its native sample and end-to-end harness.
</code_context>
<specifics>
The user requires proper end-to-end testing. Exercise the real supported example, including displayed static SXML content, alongside parser and host tests.
</specifics>
<deferred>
Observable properties, commands and input activation belong to Phase 3.
</deferred>
