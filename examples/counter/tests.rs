use super::{model::Counter, store::CounterStore, CounterViewModel, MemoryStore};
use slate_ui::components::TextMetrics;
use slate_ui::sxml::parser::SlateContext;
use slate_ui::{Color, Length, Member, PointerEvent, Renderer, ScaleScope, Size, ViewModel};
use std::cell::Cell;
use std::rc::Rc;

struct TestStore(Rc<Cell<Counter>>);

impl CounterStore for TestStore {
    fn load(&self) -> Counter {
        self.0.get()
    }
    fn save(&self, counter: Counter) {
        self.0.set(counter);
    }
}

#[test]
fn command_updates_the_injected_store_and_notifies_the_view() {
    let saved = Rc::new(Cell::new(Counter { value: 41 }));
    let vm = CounterViewModel::new(TestStore(saved.clone()));
    let Some(Member::Property(value)) = vm.resolve("value") else {
        panic!("missing value")
    };
    let Some(Member::Command(increment)) = vm.resolve("increment") else {
        panic!("missing command")
    };
    assert_eq!(value.text(), "41");
    let changes = Rc::new(Cell::new(0));
    let observed = changes.clone();
    let _subscription = value.observe(Rc::new(move || observed.set(observed.get() + 1)));
    increment.invoke();
    assert_eq!(saved.get().value, 42);
    assert_eq!(value.text(), "42");
    assert_eq!(changes.get(), 1);
}

struct FixedFont;
impl TextMetrics for FixedFont {
    fn advance(&self, text: &str, _: ScaleScope) -> f32 {
        8.0 * text.len() as f32
    }
    fn baseline(&self, _: ScaleScope) -> f32 {
        12.0
    }
}

#[derive(Default)]
struct TextRecorder(Vec<String>);
impl Renderer for TextRecorder {
    fn draw_text(&mut self, _: ScaleScope, text: &str, _: f32, _: f32, _: Color) {
        self.0.push(text.to_owned());
    }
    fn draw_rectangle(
        &mut self,
        _: ScaleScope,
        _: Length<f32>,
        _: Length<f32>,
        _: Length<f32>,
        _: Length<f32>,
        _: Color,
    ) {
    }
    fn translate(&mut self, _: ScaleScope, _: Length<f32>, _: Length<f32>) {}
}

#[test]
fn sxml_click_updates_the_same_view_without_a_desktop() {
    let controls = SlateContext::with_controls(Rc::new(FixedFont));
    let vm = CounterViewModel::new(MemoryStore::default());
    let mut view = controls
        .load_bound("counter.sxml", include_str!("counter.sxml"), &vm)
        .unwrap_or_else(|error| panic!("{}", error));
    let dirty = Rc::new(Cell::new(0));
    let seen = dirty.clone();
    let _observations = view.subscribe(Rc::new(move || seen.set(seen.get() + 1)));
    let scale = ScaleScope::new(320, 200, 1., 1.);
    let size = Size::new_units(320., 200.);
    view.root.measure(size, scale);
    view.root.arrange(size, scale);
    let mut display = TextRecorder::default();
    view.root.render(&mut display, scale);
    assert_eq!(display.0, ["Counter value", "0", "Increment"]);
    view.root.pointer(PointerEvent::PrimaryDown(25., 45.));
    view.root.pointer(PointerEvent::PrimaryUp(25., 45.));
    assert_eq!(dirty.get(), 1);
    view.root.arrange(size, scale);
    display.0.clear();
    view.root.render(&mut display, scale);
    assert_eq!(display.0, ["Counter value", "1", "Increment"]);
}

#[test]
fn misspelled_command_identifies_the_member_and_target() {
    let controls = SlateContext::with_controls(Rc::new(FixedFont));
    let vm = CounterViewModel::new(MemoryStore::default());
    let typo = include_str!("counter.sxml").replace("{Callback increment}", "{Callback incremnt}");
    let Err(error) = controls.load_bound("counter.sxml", &typo, &vm) else {
        panic!("unknown command was accepted");
    };
    let message = error.to_string();
    assert!(message.contains("counter.sxml:4:"), "{}", message);
    assert!(
        message.contains("unknown command 'incremnt' for Button.onClick"),
        "{}",
        message
    );
}
