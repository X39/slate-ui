#[path = "../examples/retained_counter/caption.rs"]
mod caption;
#[path = "../examples/retained_counter/model.rs"]
mod model;
#[path = "../examples/retained_counter/view.rs"]
mod view;

use model::CounterModel;
use slate_ui::components::TextMetrics;
use slate_ui::{
    Component, DrawRecord, HeadlessFixture, Length, PointerEvent, Renderer, ScaleScope, Size,
};
use std::rc::Rc;
use view::{counter_context, logical_size, COUNTER_DOCUMENT};

struct FixedMetrics;

impl TextMetrics for FixedMetrics {
    fn advance(&self, text: &str, _: ScaleScope) -> f32 {
        text.chars().count() as f32 * 6.0
    }

    fn baseline(&self, _: ScaleScope) -> f32 {
        12.0
    }
}

#[test]
fn headless_counter_mounts_advances_and_routes_logical_pointer_input() {
    let model = CounterModel::new();
    let registry = counter_context(Rc::new(FixedMetrics));
    let mut fixture = HeadlessFixture::mount(
        &registry,
        "bound_counter.sxml",
        COUNTER_DOCUMENT,
        &model,
        Size::new_units(480.0, 320.0),
        1.0,
    )
    .unwrap();

    assert_eq!(fixture.advance().unwrap(), 1);
    let initial = fixture.latest_frame().expect("initial recorded frame");
    assert!(initial.texts().any(|text| text.text == "0"));
    assert!(initial.records().iter().any(|record| {
        matches!(record, DrawRecord::Text(text) if text.text == "Increment counter")
    }));
    assert_eq!(fixture.advance().unwrap(), 0);

    fixture.pointer(PointerEvent::PrimaryDown(200.0, 200.0));
    fixture.pointer(PointerEvent::PrimaryUp(200.0, 200.0));
    assert_eq!(model.value.get(), 1);
    assert_eq!(fixture.advance().unwrap(), 1);
    assert!(fixture
        .latest_frame()
        .unwrap()
        .texts()
        .any(|text| text.text == "1"));
    assert_eq!(fixture.advance().unwrap(), 0);
}
