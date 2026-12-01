---
schema_version: 1
open_count: 2
waived_count: 0
fixed_count: 0
total_count: 2
last_updated: 2026-12-01T13:47:26.176Z
---

# Broken Windows Ledger

> Cross-phase defect register. With `workflow.windows_enforce` enabled, `/gsd-ship` blocks while `open_count > 0`.
> Waive with `gsd-tools windows waive <id> "<reason>"` (reason required).
> Mark fixed with `gsd-tools windows fixed <id>`.

| id | phase | kind | file | line | description | status | reason | recorded_at | resolved_at |
|----|-------|------|------|------|-------------|--------|--------|-------------|-------------|
| 1 | 01 | stub | src/components/scrollbar.rs | 98 | Pre-existing declarative construction/text/child hooks remain intentionally deferred to Phase 2. | open |  | 2026-12-01T13:47:24.878Z |  |
| 2 | 01 | stub | src/sxml/parser.rs | 40 | Pre-existing component lookup remains intentionally deferred to Phase 2. | open |  | 2026-12-01T13:47:26.176Z |  |

````json
[
  {
    "id": 1,
    "kind": "stub",
    "phase": "01",
    "file": "src/components/scrollbar.rs",
    "line": 98,
    "description": "Pre-existing declarative construction/text/child hooks remain intentionally deferred to Phase 2.",
    "status": "open",
    "reason": "",
    "recorded_at": "2026-12-01T13:47:24.878Z",
    "resolved_at": null,
    "milestone": "v0.1"
  },
  {
    "id": 2,
    "kind": "stub",
    "phase": "01",
    "file": "src/sxml/parser.rs",
    "line": 40,
    "description": "Pre-existing component lookup remains intentionally deferred to Phase 2.",
    "status": "open",
    "reason": "",
    "recorded_at": "2026-12-01T13:47:26.176Z",
    "resolved_at": null,
    "milestone": "v0.1"
  }
]
````
