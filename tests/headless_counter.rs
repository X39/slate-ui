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

    let named_click = fixture.click("increment");
    assert!(
        named_click.is_ok(),
        "named increment click failed: {:?}",
        named_click.err()
    );
    assert_eq!(model.value.get(), 2);
    assert_eq!(fixture.advance().unwrap(), 1);
    assert_eq!(fixture.advance().unwrap(), 0);

    let frame = fixture.latest_frame().unwrap();
    frame.assert_text("2").unwrap();
    let bounds = frame.named_bounds("increment").unwrap();
    assert_eq!(
        (bounds.x, bounds.y, bounds.width, bounds.height),
        (168.0, 180.0, 144.0, 44.0)
    );
    assert!(bounds.x.is_finite() && bounds.y.is_finite());
    assert!(bounds.width > 0.0 && bounds.height > 0.0);
    assert!(bounds.x >= 0.0 && bounds.y >= 0.0);
    assert!(bounds.x + bounds.width <= 480.0);
    assert!(bounds.y + bounds.height <= 320.0);
    let value = frame.texts().find(|text| text.text == "2").unwrap();
    assert!(bounds.y > value.baseline);

    let point = (
        bounds.x + bounds.width / 2.0,
        bounds.y + bounds.height / 2.0,
    );
    fixture.pointer(PointerEvent::PrimaryDown(point.0, point.1));
    fixture.pointer(PointerEvent::Cancel);
    fixture.pointer(PointerEvent::PrimaryUp(point.0, point.1));
    assert_eq!(model.value.get(), 2);
    assert_eq!(fixture.advance().unwrap(), 1);
    assert_eq!(fixture.advance().unwrap(), 0);

    model.value.set(40);
    assert_eq!(fixture.advance().unwrap(), 1);
    fixture.latest_frame().unwrap().assert_text("40").unwrap();
    assert_eq!(fixture.advance().unwrap(), 0);

    fixture.pointer(PointerEvent::PrimaryDown(point.0, point.1));
    let invalid_document = COUNTER_DOCUMENT.replace("{Binding value}", "{Binding missing}");
    let error = fixture
        .replace_bound(
            &registry,
            "rejected_counter.sxml",
            &invalid_document,
            &model,
        )
        .unwrap_err();
    assert_eq!(error.source_name, "rejected_counter.sxml");
    assert_eq!(error.line, 7);
    assert_eq!(error.construct, "Text=\"{Binding missing}\"");
    assert!(error.reason.contains("unknown property 'missing'"));
    fixture.pointer(PointerEvent::PrimaryUp(point.0, point.1));
    assert_eq!(model.value.get(), 40);
    assert_eq!(fixture.advance().unwrap(), 1);
    fixture.latest_frame().unwrap().assert_text("40").unwrap();

    fixture.click("increment").unwrap();
    assert_eq!(model.value.get(), 41);
    assert_eq!(fixture.advance().unwrap(), 1);
    fixture.latest_frame().unwrap().assert_text("41").unwrap();
    assert_eq!(fixture.advance().unwrap(), 0);
}
