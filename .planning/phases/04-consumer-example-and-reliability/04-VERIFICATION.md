---
phase: 04-consumer-example-and-reliability
verified: 2026-12-02T13:54:44.009869+00:00
status: passed
score: 4/4 must-haves verified
covered_files: [".planning/phases/04-consumer-example-and-reliability/04-01-PLAN.md", ".planning/phases/04-consumer-example-and-reliability/04-01-SUMMARY.md", "ReadMe.md", "examples/counter/counter.sxml", "examples/counter/main.rs", "examples/counter/model.rs", "examples/counter/store.rs", "examples/counter/tests.rs", "examples/counter/view_model.rs", "src/application.rs", "src/components/stack_panel.rs", "src/sxml/parser.rs", "tests/e2e/retained_counter_windows.py"]
covered_digest: "v4:sha256:59f123a5bc77421e02ebec83573700370285f71ae53066de7b43e4d1634a306f"
behavior_unverified: 0
overrides_applied: 0
re_verification:
  previous_status: gaps_found
  previous_score: 2/4
  gaps_closed:
    - "Regression checks cover the visible supported example path reliably."
  gaps_remaining: []
  regressions: []
advisory:
  - finding: "The root cause of the pre-fix intermittent native bound-click failure is not conclusively known."
    category: other
    reason: "e471d96 centers the entire test window inside the primary work area and uses the actual window DPI without relaxing any glyph threshold."
    evidence_status: "25 focused passes + full 11/11 native suite + 75 further focused passes reported by executor; 5 fresh verifier focused passes"
human_verification: []
---

# Consumer example and reliability

The project owner approved the revised MVVM sample and quickstart on 2026-12-02 after reviewing the explanation of the optional service and observable update.

| Criterion | Accepted evidence |
| --- | --- |
| Run a consumer example | The documented counter example builds against public framework controls. A headless test mounts its checked-in SXML and changes the displayed value from 0 to 1 on one logical click. |
| Trace the changing value | The guide links the SXML, command, observable, plain Rust model, and injected store. An independent view-model test checks one notification and the saved value. |
| Diagnose recoverable failures | The typo test checks the location, unknown command and target. The all-target suite exercises failed replacement, surface lifecycle, and stale handles. |
| Understand panic boundaries | The reliability reference documents parser and cursor invariants, user callbacks, and native backend assumptions. |

All 67 all-target tests passed at approval. Current counter verification was headless. Historical Windows evidence applies to the retained-component fixture. Its intermittent startup screenshot failure has an unresolved cause.
