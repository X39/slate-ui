# Slate UI

Slate UI is a pre-alpha Rust desktop UI framework. The counter example pairs a declarative SXML view with an observable Rust view model.

## Run the derived SXML counter

From the checkout root on a desktop with the default Skia/OpenGL backend, run

```powershell
cargo run --locked --features derive --example retained_counter
```

The default startup uses Rust generated from the counter's SXML during the Cargo build. Edit the SXML and rebuild to change the compiled view. To read and parse the same document when the app starts, supply it explicitly.

```powershell
cargo run --locked --features derive --example retained_counter -- --initial examples/retained_counter/bound_counter.sxml
```

The counter starts at **0**. Clicking **Increment counter** changes it to **1**. These are the binding and callback lines in the complete view. [bound_counter.sxml](examples/retained_counter/bound_counter.sxml)

```xml
<TextBlock Text="{Binding value}"/>
<Button Name="increment" Text="Increment counter" onClick="{Callback increment}"/>
```

`TextBlock.Text` reads an observable property. `Button.onClick` invokes a command. The derived lookup exposes the model fields marked with `#[view_model(...)]`. [CounterModel](examples/retained_counter/model.rs)

```rust
use slate_ui::{Command, Observable, ViewModel};
use std::rc::Rc;

#[derive(ViewModel)]
struct CounterModel {
    #[view_model(property)]
    value: Observable<i32>,
    #[view_model(command)]
    increment: Rc<dyn Command>,
}
```

In your app, enable `derive` wherever the annotated model compiles.

```toml
[dependencies]
slate-ui = { path = "../slate-ui", features = ["derive"] }
```

An exposed name defaults to the exact Rust field name. Use `name = "other-name"` inside either field annotation to override it. The name must fit in one SXML member token and be unique across both roles.

An `Observable<T>` clone shares its value and subscriptions. A directly stored custom display property or command must be cloneable, and its clone should share the state used by the view. A typed or erased `Rc` field shares the original property or command instance.

If you rename the Cargo dependency, import the trait and derive from the alias. This example keeps graphics disabled.

```toml
[dependencies]
slate-widgets = { package = "slate-ui", path = "../slate-ui", default-features = false, features = ["derive"] }
```

```rust
use slate_widgets::ViewModel;
```

### Test the derive without graphics

```powershell
cargo test --locked -p slate-ui-derive
cargo test --locked --no-default-features --features derive --test view_model_derive
cargo test --locked --no-default-features --features derive --doc
cargo test --locked -p slate-ui-renamed-consumer
```

## Run the handwritten counter

The service-backed counter implements `ViewModel::resolve` directly and runs with the default graphics backend. [counter.sxml](examples/counter/counter.sxml)

```powershell
cargo run --locked --example counter
```

### Where each piece lives

| File | What an application author writes |
| --- | --- |
| [counter.sxml](examples/counter/counter.sxml) | The view. XML elements describe controls, and attributes supply text and bindings. |
| [model.rs](examples/counter/model.rs) | The domain model. `Counter` holds an integer and owns the rule for incrementing it. It is ordinary Rust. |
| [view_model.rs](examples/counter/view_model.rs) | The binding surface. `CounterViewModel` exposes the observable `value` and the `increment` command under the names used in SXML. |
| [store.rs](examples/counter/store.rs) | An optional application dependency. `CounterStore` stands in for an external API that supplies and accepts changes to a `Counter`. `MemoryStore` simulates that API locally. |
| [main.rs](examples/counter/main.rs) | Startup. Rust passes the store to the view-model constructor, embeds the SXML with `include_str!`, and opens it with `run_view`. |

These Rust filenames organize the example. Cargo uses `main.rs` as its entry point, Rust module declarations locate the other files, and `include_str!` names the view explicitly. Slate has no filename-pairing convention or required Rust code-behind.

### How does SXML find the Rust code?

When Slate loads the view, it asks `CounterViewModel::resolve` for each name used in braces.

| In the view | What Slate gets from the view model |
| --- | --- |
| `{Binding value}` | An observable integer. The text block reads it on first display and again when it changes. |
| `{Callback increment}` | A command. The button invokes it when clicked. |

The two match arms expose the names from the view. [view_model.rs](examples/counter/view_model.rs)

### What happens when I click Increment?

1. **Load the model.** The command calls `store.load()` to get the current `Counter`.
2. **Change the model.** `counter.increment()` applies the Rust rule. `store.save(counter)` sends the new value back to the service.
3. **Update the screen.** `displayed.set(counter.value)` changes the observable. The bound text block now displays the new number.

### Do I need a store?

Only this example's service integration needs one. Imagine an API that already owns the counter. `CounterStore` describes the two operations the app uses, and `MemoryStore` lets you run it locally.

If the view model owns the count, it can start at zero and define the command in three steps.

```rust
let value = Observable::new(0_i32);
let displayed = value.clone();
let increment: Rc<dyn Command> = Rc::new(move || {
    displayed.set(displayed.get().saturating_add(1));
});
```

Cloning an `Observable` gives the command a handle to the same value the text block observes.

### Try it in a Rust test

The [view-model test](examples/counter/tests.rs) supplies a store starting at 41 and invokes the command directly. It checks that the service holds 42 and the observable sent one notification. The SXML test also checks the text before and after a logical click. Run both headlessly with

```powershell
cargo test --locked --no-default-features --example counter
```

To explore a binding error without opening a window, change `{Callback increment}` in the view to `{Callback incremnt}` and rerun the same tests. The SXML test reports the unknown command and its target, `Button.onClick`. Restore `increment` and the test passes again.

### Advanced component and lifecycle example

The separate [retained_counter](examples/retained_counter.rs) target exercises the public custom-component API, native lifecycle, and SXML replacement. Its [handwritten components](examples/retained_counter/view.rs) implement layout and rendering for those framework regressions. The following reliability reference describes that target’s lifecycle and error handling.

## Compile a view in your own Cargo package

Add `slate-ui-sxml` with its `build` feature to your build dependencies. For a local checkout beside your package, use

```toml
[build-dependencies]
slate-ui-sxml = { path = "../slate-ui/slate-ui-sxml", features = ["build"] }
```

In `build.rs`, compile your SXML into Cargo's output directory.

```rust
fn main() {
    let out_dir = std::path::PathBuf::from(std::env::var_os("OUT_DIR").unwrap());
    if let Err(error) = slate_ui_sxml::compile("ui/main.sxml", out_dir.join("main_view.rs")) {
        eprintln!("{error}");
        std::process::exit(1);
    }
}
```

Include the generated expression in your application.

```rust
const MAIN_VIEW: slate_ui::sxml::CompiledDocument =
    include!(concat!(env!("OUT_DIR"), "/main_view.rs"));
```

With your usual component registry and view model, call `registry.load_compiled_bound(MAIN_VIEW, &model)?` and pass the result to `app.mount_bound(handle, view)?`. For an unbound view, use `registry.load_compiled(MAIN_VIEW)?`. If you renamed the runtime dependency, bring it into scope as `slate_ui` in the module that includes the generated expression.

The compiler checks XML syntax and namespaces at build time. Component factories and model bindings are checked when the view is constructed, using locations from the source SXML. Runtime loading uses the same factories through `SlateContext::load` and `SlateContext::load_bound`.

## Template a button in SXML

Declare a keyed `ControlTemplate` as a direct child of the document element, before the buttons that use it. Give the template one visual root. Each button builds a separate instance of that tree.

```xml
<StackPanel xmlns="http://slate-ui.dev/schema">
    <ControlTemplate Key="CounterButton">
        <Border Background="#263B50" PressedBorderBrush="#FFFFFF" BorderInset="4" HorizontalPadding="16" MinHeight="44">
            <StackPanel>
                <TextBlock Text="{TemplateBinding Text}" Foreground="#FFFFFF"/>
            </StackPanel>
        </Border>
    </ControlTemplate>
    <Button Name="increment" Text="Increment counter" onClick="{Callback increment}" Template="CounterButton"/>
    <Button Name="add" Text="Add one" onClick="{Callback increment}" Template="CounterButton"/>
</StackPanel>
```

`{TemplateBinding Text}` reads the owning button's label. `Border` centers one child and can draw a one-unit outline while its owning button is pressed. Colors use `#RRGGBB`. `BorderInset`, `HorizontalPadding`, and `MinHeight` use logical units. The border can shrink its horizontal padding to fit the child in a narrower allocation.

The button handles pointer input and invokes its command. Its template supplies layout and drawing, with ordinary model bindings available in the visual tree. Buttons without a `Template` attribute use the built-in appearance. Definitions are local to the document, and visual factories check their contents when a button instantiates them. A template may contain nested visuals. Template references inside templates are rejected.

## Test a retained SXML view without graphics

The headless counter test mounts the real retained counter registry, SXML document, and `CounterModel` without creating a window or graphics surface. See the [integration test](tests/headless_counter.rs) and [SXML document](examples/retained_counter/bound_counter.sxml).

Use `headless-test` on the consumer’s dev-dependency for the fixture. The example also enables `derive` to compile the annotated model with graphics defaults disabled.

```toml
[dev-dependencies]
slate-ui = { path = "../slate-ui", default-features = false, features = ["derive", "headless-test"] }
```

Build the same `SlateContext` and model as the application, set a logical viewport, and advance pending work explicitly.

```rust
let model = CounterModel::new();
let registry = counter_context(Rc::new(FixedMetrics));
let mut fixture = HeadlessFixture::mount(
    &registry,
    "bound_counter.sxml",
    COUNTER_DOCUMENT,
    &model,
    Size::new_units(480.0, 320.0),
    1.0,
)?;

assert_eq!(fixture.advance()?, 1);
fixture.click("increment")?;
assert_eq!(fixture.advance()?, 1);
let frame = fixture.latest_frame().expect("recorded frame");
frame.assert_text("1")?;
let increment = frame.named_bounds("increment")?;
assert!(increment.width > 0.0 && increment.height > 0.0);
assert_eq!(fixture.advance()?, 0);
```

`advance` consumes at most one coalesced frame. `pointer` accepts individual logical `PointerEvent` values for cancellation and routing cases. The latest `RecordedFrame` exposes ordered raw draw records, text and rectangles, plus named logical bounds. `RecordingRenderer` is also public under `headless-test` for independently constructed components.

For command-and-state logic that does not need SXML or layout, keep using ordinary Rust tests such as the ones beside [the retained counter model](examples/retained_counter/model.rs). The normal production dependency should not enable `headless-test`; ordinary release builds therefore omit the fixture and recorder.

Run the consumer acceptance test with graphics disabled.

```powershell
cargo test --locked --no-default-features --features derive,headless-test --example retained_counter --test headless_counter
```

Check release builds with test support disabled.

```powershell
cargo check --locked --release --no-default-features --lib --example counter
cargo check --locked --release --lib
```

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
cargo test --locked --no-default-features --features derive --lib --example retained_counter
```

Run every locked Rust target, including the default desktop feature set, with:

```powershell
cargo test --locked --all-targets --features derive,headless-test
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
