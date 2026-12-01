# Phase 3 discussion log

The owner identified MVVM as core, accepted observables or WPF-style notifications, and delegated the selection based on Rust practice. A model-wide trait can preserve existing plain fields, but a direct write can bypass notification. A typed observable provides a single notifying write path and allows a binding to subscribe to one field. Use the typed observable for this milestone.

[auto] [Verification] — Exercise external writes, command writes and teardown from plain Rust. Cover native input and displayed values on Windows.
