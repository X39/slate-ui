# Phase 08 UI Design Contract

## Counter

Use the current counter caption, value, and “Increment counter” label. The button occupies its existing centered region up to 144 × 44 logical units. Use the existing renderer's semibold label face and center the white label on a `#263B50` background. Preserve the counter's existing narrow-window layout.

## Interaction

An armed press inside the button draws a white one-unit outline inset by four units. Leaving the button hides the outline. Returning while armed restores it. Cancellation or release clears it. An in-bounds release after an armed press increments the value once.

Each instance has its own text, arranged bounds and interaction state. The same template has the same output through both loading paths. Verify text placement, fill and pressed outline, state independence, and model updates through recording-renderer tests.
