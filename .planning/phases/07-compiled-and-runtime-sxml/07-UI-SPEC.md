# Phase 7 — Counter Visual Parity

The generated and runtime versions use the existing counter document, control factories, layout, and rendering. At the same viewport and scale, the recording renderer must observe equal draw records and named increment bounds.

## UI Considerations

- Initial mount renders the same caption, zero value, and Increment counter button in both modes.
- Pointer press, release, and cancellation produce identical frames. Release over the button increments once. Cancellation leaves the value intact.
- An external model write updates the visible value in both modes. An idle advance produces zero frames.
- A rejected runtime replacement leaves the current counter mounted and usable. A source-located error is returned through the loading API.
