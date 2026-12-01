---
schema_version: 1
open_count: 0
waived_count: 0
fixed_count: 3
total_count: 3
last_updated: 2026-12-01T15:51:54.823Z
---

# Broken Windows Ledger

> Cross-phase defect register. With `workflow.windows_enforce` enabled, `/gsd-ship` blocks while `open_count > 0`.
> Waive with `gsd-tools windows waive <id> "<reason>"` (reason required).
> Mark fixed with `gsd-tools windows fixed <id>`.

| id | phase | kind | file | line | description | status | reason | recorded_at | resolved_at |
|----|-------|------|------|------|-------------|--------|--------|-------------|-------------|
| 1 | 01 | stub | src/components/scrollbar.rs | 98 | Pre-existing declarative construction/text/child hooks remain intentionally deferred to Phase 2. | fixed |  | 2026-12-01T13:47:24.878Z | 2026-12-01T14:22:57.293Z |
| 2 | 01 | stub | src/sxml/parser.rs | 40 | Pre-existing component lookup remains intentionally deferred to Phase 2. | fixed |  | 2026-12-01T13:47:26.176Z | 2026-12-01T15:51:54.823Z |
| 3 | 01 | unrun-verify | examples/retained_counter.rs |  | Portrait and post-restore client pixels were not visually recaptured after Computer Use was stopped with Escape; verify steps 2-4 from 01-04-PLAN.md | fixed |  | 2026-12-01T14:11:17.192Z | 2026-12-01T14:39:30.462Z |

````json
[
  {
    "id": 1,
    "kind": "stub",
    "phase": "01",
    "file": "src/components/scrollbar.rs",
    "line": 98,
    "description": "Pre-existing declarative construction/text/child hooks remain intentionally deferred to Phase 2.",
    "status": "fixed",
    "reason": "",
    "recorded_at": "2026-12-01T13:47:24.878Z",
    "resolved_at": "2026-12-01T14:22:57.293Z",
    "milestone": "v0.1"
  },
  {
    "id": 2,
    "kind": "stub",
    "phase": "01",
    "file": "src/sxml/parser.rs",
    "line": 40,
    "description": "Pre-existing component lookup remains intentionally deferred to Phase 2.",
    "status": "fixed",
    "reason": "",
    "recorded_at": "2026-12-01T13:47:26.176Z",
    "resolved_at": "2026-12-01T15:51:54.823Z",
    "milestone": "v0.1"
  },
  {
    "id": 3,
    "kind": "unrun-verify",
    "phase": "01",
    "file": "examples/retained_counter.rs",
    "line": null,
    "description": "Portrait and post-restore client pixels were not visually recaptured after Computer Use was stopped with Escape; verify steps 2-4 from 01-04-PLAN.md",
    "status": "fixed",
    "reason": "",
    "recorded_at": "2026-12-01T14:11:17.192Z",
    "resolved_at": "2026-12-01T14:39:30.462Z",
    "milestone": "v0.1"
  }
]
````
