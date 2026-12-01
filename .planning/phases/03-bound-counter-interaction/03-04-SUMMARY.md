---
phase: 03-bound-counter-interaction
plan: "04"
subsystem: retained-ui
tags: [rust, sxml, mvvm]
requires: [static-sxml-view]
provides: [Native counter input and cancellation]
affects: [counter, external-consumer]
tech-stack:
  added: []
  patterns: [retained components]
key-files:
  created:

  modified:
    - examples/retained_counter.rs
    - examples/retained_counter/view.rs
    - src/application.rs
    - src/application/binding_tests.rs
    - src/components/button.rs
    - src/window.rs
    - tests/e2e/retained_counter_windows.py
key-decisions: []
requirements-completed: [MVVM-02, MVVM-03, MVVM-04]
status: complete
duration: 6min
completed: 2026-12-01
actuals:
  tokens: 5699
  tasks: 2
  commits: 4
plan_head_before: 190f0c0f4372b0ae79e0a4c634a76bf223a51731
plan_head_after: 8c0f09f1ab34c30a171eca7535b3e34a622215e7
---

# Phase 3 Plan 04 — Native counter input and cancellation

Native movement and primary button events route to the live window in logical coordinates. Focus, resize, replacement and close cancel a pending activation. Nested component hit testing uses the arranged pixel-aligned button geometry.

## Verification

The native red run saw panel gray at the expected button corner. At 125% DPI Skia measured 120.677 logical pixels for the sample label. Real Win32 pointer input subsequently produced the pressed outline, a released “1”, and a stable resting frame. The host red run also exposed a command invoked after loss of focus. Three targeted Rust pointer tests now pass, encompassing the invalid release matrix, translated bounds, feedback and cancellation. The complete native suite passed all six cases. Default Rust passed 47 library and 13 example tests, and feature-free Rust passed 22 library and 13 example tests.

## Deviations

At full button width the native typeface needs 11.66 logical pixels of horizontal padding on each side to fit the complete label inside 144 pixels. The implementation permits at least 8 pixels at full width and retains the 16-pixel fit threshold for narrower buttons. The test drives actual system pointer movement and primary input, verifies the destination HWND, releases any held input on cleanup and restores the cursor.

## Commits

- 8c0f09f fix(03-04): cancel stale gestures and align hit bounds with rendered pixels
- 518c1cc test(03-04): reject gestures spanning focus, lifecycle and replacement boundaries
- fac2b5e feat(03-04): route native pointer input and present pressed feedback
- 3151eed test(03-04): inspect digit masks and button feedback on the native window

## Self-Check: PASSED

Verified task commits and expected files in this checkout.
