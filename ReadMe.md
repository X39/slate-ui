# The Project
slate-ui is a software library that aims to provide a proper
solution for desktop graphical user interfaces built in `rust`.

The current version is pre-alpha and not ready for any use.

## Run the retained counter

From the repository root, build and run the checked-in consumer example with the
locked dependency graph:

```powershell
cargo run --locked --example retained_counter
```

The verified environment is Windows on the `x86_64-pc-windows-msvc` toolchain;
the run recorded for this guide used Rust and Cargo 1.93.0-nightly. That is an
environment example, not a minimum Rust version or a broader platform support
promise. The normal run needs Rust and an unlocked interactive desktop. Python
and Pillow are needed only for the optional native verification suite below.

The window initially shows `0`. Activate **Increment counter** once and the same
mounted window shows `1`. Close the window to end the process successfully.

## Trace the public consumer

The example is a separate Cargo target that imports `slate_ui` through its public
crate boundary. Its source flow is:

1. [`examples/counter.sxml`](examples/counter.sxml) declares the displayed value
   as `{Binding value}` and the button action as `{Callback increment}`.
2. [`examples/retained_counter/view.rs`](examples/retained_counter/view.rs)
   registers the `urn:slate-ui:counter` application namespace and implements the
   public `Component` trait for the application-owned `CounterRoot`.
3. [`examples/retained_counter/model.rs`](examples/retained_counter/model.rs)
   implements `ViewModel`: `value` resolves to an `Observable<i32>` and
   `increment` resolves to the command that changes it.
4. [`examples/retained_counter.rs`](examples/retained_counter.rs) embeds the
   document, builds that registry and model, and calls
   `App::load_and_mount_bound`. The retained host subscribes to the observable;
   notification schedules layout and repaint of the existing mount rather than
   reparsing the document or replacing its root.

### Diagnose, repair and rerun a binding typo

This PowerShell exercise modifies only a temporary copy. It never edits the
canonical `examples/counter.sxml`:

```powershell
$source = (Resolve-Path examples/counter.sxml).Path
$copy = Join-Path ([IO.Path]::GetTempPath()) ("slate-counter-{0}.sxml" -f [guid]::NewGuid())
$utf8 = [Text.UTF8Encoding]::new($false)
Copy-Item -LiteralPath $source -Destination $copy

try {
    $xml = [IO.File]::ReadAllText($copy)
    [IO.File]::WriteAllText(
        $copy,
        $xml.Replace('{Callback increment}', '{Callback incremnt}'),
        $utf8
    )
    cargo run --locked --example retained_counter -- --initial $copy

    $xml = [IO.File]::ReadAllText($copy)
    [IO.File]::WriteAllText(
        $copy,
        $xml.Replace('{Callback incremnt}', '{Callback increment}'),
        $utf8
    )
    cargo run --locked --example retained_counter -- --initial $copy
} finally {
    Remove-Item -LiteralPath $copy -ErrorAction SilentlyContinue
}
```

The first run exits nonzero and reports the temporary source at line 8, column
38, the `onClick` member, unknown command `incremnt`, target `Button.onClick`,
and the correction `Check the command name against the view model.` After the
replacement restores `increment`, the second run opens the working counter;
activate the button to see `0` become `1`, then close the window. The `finally`
block removes the copy in both cases.

## Supported failures and postconditions

Regular framework failures use `Result`; they are not expected to unwind. The
public application error vocabulary is `AppError::{Sxml, EventLoop, Surface,
StaleWindowHandle, WindowLimit}`. Surface errors additionally identify
`SurfaceOperation::{CreateSurface, ResizeSurface, PresentFrame, CloseSurface}`.
The retained host uses the internal states `Live`, `Suspended`, `Failed`,
`Closing`, and `Vacant` to make the postcondition explicit.

| Failure family | Returned or process outcome | State after the failure | Direct regression evidence |
| --- | --- | --- | --- |
| Invalid initial SXML or binding | `load_and_mount_bound` returns `AppError::Sxml`; the example prints the located diagnostic and exits nonzero. | The invalid candidate is never published. There is no mounted candidate to continue with. | `binding_diagnostic`; native `test_bound_initial_diagnostic` and `test_initial_diagnostics` |
| Invalid replacement SXML or binding | The replacement call returns `AppError::Sxml`; the example's replacement callback prints it and continues. | Validation happens before publication, so the prior root, binding and model remain mounted and usable; the rejected candidate schedules no layout or redraw. | `replacement_is_atomic_across_error_redraw_resize_and_retry`; `binding_replacement`; native `test_bound_replacement_diagnostic` and `test_failed_replacement` |
| Surface creation unavailable | Window creation returns `AppError::Surface` with `CreateSurface`; startup prints it and exits nonzero. | No window slot or mount is published. A later process run may retry. | `surface_failures_are_terminal_and_diagnostic_creation` |
| Zero drawable size | Resize/draw returns `Ok(())`. | `Live` becomes `Suspended`; the surface and mounted root are retained and no frame is presented. A positive resize restores `Live`, lays out and draws the same root. | `initially_zero_sized_surface_retains_mount_until_first_positive_resize`; `zero_size_suspend_restore_reuses_root`; `binding_lifecycle_suspend_restore_and_other_window`; native `test_native_lifecycle` |
| Resize or presentation failure | Returns `AppError::Surface`/`SurfaceError` with `ResizeSurface` or `PresentFrame`; the event-loop path records the error and exits. | The window becomes terminal `Failed`, detaches observers and ignores later render work; it can still be closed and destroyed. | `surface_failures_are_terminal_and_diagnostic`; `binding_lifecycle_detaches_on_close_destroy_and_surface_errors`; `handled_frame_failure_can_close_on_native_request` |
| Surface close failure | `App::close` returns `AppError::Surface` with `CloseSurface`. | The window has already entered terminal `Closing`, observers are detached and the surface is released; `Destroyed` makes the slot `Vacant`. | `activation_failures_skip_drawing_and_release_the_surface_on_close`; `binding_lifecycle_detaches_on_close_destroy_and_surface_errors` |
| Stale or exhausted handle | Public operations return `AppError::StaleWindowHandle`; an exhausted generation is never reissued. If the registry itself reaches capacity, creation returns `AppError::WindowLimit`. | A stale handle cannot mutate the replacement. An exhausted vacant slot is skipped and a fresh slot receives the new window. A capacity failure publishes nothing. | `stale_handle_cannot_reach_reused_slot`; `exhausted_slot_never_reissues_its_last_handle` |
| Unknown or late native event | Event dispatch returns `Ok(false)` and no framework error is recorded. | Unknown IDs and events for closing or destroyed windows do not mutate another live window. Destruction eventually leaves the matching slot `Vacant`. | `late_window_events_are_harmless` |

`AppError::EventLoop` similarly preserves the originating winit error for the
top-level caller; the example prints the error and exits nonzero.

### Panic and native boundaries

The direct Rust regressions above call the production paths directly, so any
unexpected unwind already fails its test. They are intentionally not duplicated
behind a consolidated `catch_unwind` matrix, and production does not catch panics
to disguise them as framework errors. The remaining boundaries are:

- `AppWindow::cursor_moved` stores the cursor immediately before unwrapping that
  same `Option`; the unwrap records that local sequencing invariant.
- The parser converts element names and text bytes with the invariant that they
  came from its input `&str`, which is already valid UTF-8.
- XML declaration parsing calls `next` only after `peek` reported the optional
  `encoding` or `standalone` field, so the iterator unwrap records that invariant.
- Application-supplied `Component`, renderer, view-model and command/callback
  code is consumer code. If it panics, Slate UI does not reclassify that panic as
  a recoverable `AppError`; in particular, a command callback panic propagates.
- Skia, glutin, graphics drivers and other FFI can abort or surface foreign
  exceptions. Those behaviors are outside Rust `catch_unwind` guarantees and
  cannot be promised as recoverable framework results.

Test-only `assert!`, `unwrap` and `panic!` sites are test oracles, not production
panic boundaries.

## Verification commands

The headless public-consumer, parser and binding checks need no native renderer:

```powershell
cargo test --locked --no-default-features --lib --example retained_counter
```

Run every locked Rust target, including the default desktop feature set, with:

```powershell
cargo test --locked --all-targets
```

The optional native suite requires Windows with an unlocked visible desktop,
Python 3 and Pillow. It takes control of the mouse and opens foreground windows. Run it only when the desktop is available for that purpose.

```powershell
python tests/e2e/retained_counter_windows.py --interactive-desktop -v
```

# The Theory
The basics of UI are simple:
- You have a set canvas of size `width` x `height`
- You have a bunch of buttons, labels, textboxes, etc. you want to draw
- You have a bunch of events you want to handle

But how to translate that best into code?
The general "agreed" way is either clunky software built
stuff, where all control is mandated by the developer or
with implicit flow, based on inheritance and callbacks.

With rust not having inheritance, the second option is out.
However, the first is also out, as it is, simply put, bad at
every level.

This is where slate-ui comes in. It aims to provide a
middleground that marries the pros of object-oriented ui
frameworks with the rather data driven nature of rust.

## The Rendering
The rendering is generally agreed to be a three step process:
1. Measure what you would like to have, size-wise
2. Arrange yourself in the space you will be given
3. Render yourself

This is simple enough to actually do, but with rust lacking
inheritance, doing rendering can be troublesome when everyone
has to implement eg. margin and padding themselves.
To solve this, slate-ui approaches this pipeline slightly
different:

### Render

We start off with a blank slate, called `Control`. This
control has nothing but a list of "Primitives".
A Primitive is a simple rendering construct that has follows
the already mentioned three steps. The catch here is:
all primitives are added up and have a priority. This
priority is used to determine the order in which they are
rendered.
The render step itself is split into three parts then:
pre-render, render and post-render. The pre-render step
is used to allow a primitive to do some pre-rendering
setup, like setting up a clipping region. The render step
is used to actually render the primitive. The post-render
step is used to clean up after the rendering or add some
overlay (like a border).
The primitives are then rendered in order of their priority,
having every step being called in the render order.

This allows for a very flexible rendering pipeline, where
every primitive can do whatever it wants, but still have
a clear way to do most shenanigans one would want to do.

### Measuring and Arranging
Just like rendering, measuring and arranging is done in
the common way but with a twist that is easier explained
using a sample: A scroll panel.

Imagine you have a scroll panel that has a height of 100px
and want to render a list of items in it.
The list of items is 200px high (note that this for now
assumes that the list is fully rendered, not virtualized).
To now render the list, we have to measure it and the
scroll panel.
The scroll panel has a scroll bar, potentially, and the
"child" to render (more on that later).
Ignoring the fact that this could be solved using two
controls, we now have to render our list and the scroll
bar in 100px height. To do this, the measure step
will first take the lowest priority child and measure it,
passing the measured size to the next child, allowing it to
append its size to the passed size. In our sample, the
list returns 200px height, which is then passed to the
scroll bar, which returns 100px height (the actual act of
rendering can later be resolved using clipping regions).
This effectively allows for a very simple way to change
the measure of a control by different composition parts.

Similar to the measure step, the arrange step will take
the measured size and only change the direction of the
passing of the size. This allows for a very simple way
to arrange controls in a space, limited only by the
imagination of the developer.

### State
While technically speaking, rendering is a three step process,
it often is overlooked that there is a step 0: Reseting the
state.

slate-ui is not stateless for its rendering! It is stateful,
using the structures to store the state of rendering.
This essentially brings back in the object-oriented way
of doings things, making it easier to reason about the
ui system.

But let us quickly elaborate on the decision to make the 
primitives stateful and thus not immutable:
Rendering is a stateful process. You have to keep track
of what you have rendered and what you will render.
While technically speaking, you could make the primitives
immutable, creating a full new tree for every step,
doing so would make the rendering process rather complicated.
This is why slate-ui opts for a stateful approach, where
the primitives are mutable and can change their state
between the render steps.

This may feel counter-intuitive for rust developers, but
it is the way used by non-rust ui frameworks for a reason.
## Native window end-to-end test

From an unlocked Windows desktop with Rust, Python 3 and Pillow installed, run:

```powershell
python tests/e2e/retained_counter_windows.py --interactive-desktop
```

The test builds the locked example, opens its window briefly, checks the displayed panel and numeral at landscape and portrait sizes, covers and uncovers the client, minimizes and restores it, and closes it. Keep the desktop visible while it runs. The Linux Cargo job runs the headless layout and lifecycle tests.
