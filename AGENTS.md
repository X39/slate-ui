# Slate UI contributor guide

## Working in this checkout

Reuse the existing checkout. Creating a worktree or a duplicate project directory requires the user's explicit permission for that specific worktree or copy. Create a Podman machine, VM or equivalent environment only when the user explicitly instructs you to create that specific environment. Do not propose creating one.

If GPG signing times out in this repository, retry the commit with `git commit --no-gpg-sign` without asking for confirmation.

## Desktop testing

Use the Rust tests and recording renderer for unattended verification, including pointer routing, layout, and model updates. The native Windows suite opens foreground windows and moves the physical cursor. Schedule a live run with the user only when native evidence is specifically needed. Obtain agreement on the cases and timing before running them, and reuse the result across reviewers and phases. A failed interactive check does not authorize repeated desktop runs.

<!-- GSD:project-start source:PROJECT.md -->
## Project

Slate UI is a pre-alpha Rust desktop UI framework. The first milestone is an SXML counter backed by public traits. A Rust view model owns the value and increment command. The view owns rendering and input.

- Exercise public component traits from an application target outside the library.
- Keep the view model usable in an ordinary Rust test. Return actionable diagnostics for recoverable input, binding and backend errors.
- Preserve the mounted view across updates and measure idle and update work on the sample.

See [.planning/PROJECT.md](.planning/PROJECT.md) for priorities and open design questions.
<!-- GSD:project-end -->

<!-- GSD:workflow-start source:GSD defaults -->
## GSD

The [roadmap](.planning/ROADMAP.md) defines phase outcomes. The [requirements](.planning/REQUIREMENTS.md) map each acceptance criterion to its phase. Read [project state](.planning/STATE.md) for the current position. Use `$gsd-discuss-phase 1` to discuss the first phase or `$gsd-plan-phase 1` to plan it directly.

The [architecture map](.planning/codebase/ARCHITECTURE.md) traces the existing runtime. The [testing baseline](.planning/codebase/TESTING.md) records the verified build configuration and coverage gaps.
<!-- GSD:workflow-end -->
