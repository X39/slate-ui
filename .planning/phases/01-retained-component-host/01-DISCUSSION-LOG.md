# Phase 1 discussion log

| Decision | Options | Selection |
|---|---|---|
| Who draws nested children? | Container draws children in its chosen order, or host walks the tree | User selected option 1, container-owned drawing |

## Decided autonomously
[auto] [Verification] — Q: "How do we inspect draw order?" → Selected: "Capture primitives with a recording renderer" (reversible technical — confined to tests)
[auto] [Verification] — Q: "Which resize exposes swapped axes?" → Selected: "Exercise a non-square viewport" (reversible technical — test fixture)
