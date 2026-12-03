#[path = "../examples/retained_counter/caption.rs"]
mod caption;
#[path = "../examples/retained_counter/model.rs"]
mod model;
#[path = "../examples/retained_counter/view.rs"]
mod view;

use model::CounterModel;
use slate_ui::components::TextMetrics;
use slate_ui::{
    Color, Component, DrawRecord, HeadlessFixture, Length, PointerEvent, RecordingRenderer,
    Renderer, ScaleScope, Size,
};
use std::rc::Rc;
use view::{counter_context, logical_size, COUNTER_DOCUMENT};

const COMPILED_COUNTER: slate_ui::sxml::CompiledDocument =
    include!(concat!(env!("OUT_DIR"), "/retained_counter.rs"));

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
fn compiled_and_runtime_counters_render_and_respond_identically() {
    let registry = counter_context(Rc::new(FixedMetrics));
    let compiled_model = CounterModel::new();
    let runtime_model = CounterModel::new();
    let viewport = Size::new_units(480.0, 320.0);
    let compiled_view = registry
        .load_compiled_bound(COMPILED_COUNTER, &compiled_model)
        .unwrap();
    let mut compiled = HeadlessFixture::mount_bound(compiled_view, viewport, 1.0).unwrap();
    let mut runtime = HeadlessFixture::mount(
        &registry,
        "bound_counter.sxml",
        COUNTER_DOCUMENT,
        &runtime_model,
        viewport,
        1.0,
    )
    .unwrap();

    let mut snapshots = Vec::new();
    for (fixture, model) in [
        (&mut compiled, &compiled_model),
        (&mut runtime, &runtime_model),
    ] {
        assert_eq!(fixture.advance().unwrap(), 1);
        fixture.latest_frame().unwrap().assert_text("0").unwrap();
        let mut frames = vec![fixture.latest_frame().unwrap().clone()];
        assert_eq!(fixture.advance().unwrap(), 0);

        let bounds = frames[0].named_bounds("increment").unwrap();
        let x = bounds.x + bounds.width / 2.0;
        let y = bounds.y + bounds.height / 2.0;
        fixture.pointer(PointerEvent::PrimaryDown(x, y));
        assert_eq!(fixture.advance().unwrap(), 1);
        frames.push(fixture.latest_frame().unwrap().clone());
        assert_eq!(
            frames[1].rectangles().count(),
            frames[0].rectangles().count() + 4
        );
        fixture.pointer(PointerEvent::Cancel);
        fixture.pointer(PointerEvent::PrimaryUp(x, y));
        assert_eq!(model.value.get(), 0);
        assert_eq!(fixture.advance().unwrap(), 1);
        frames.push(fixture.latest_frame().unwrap().clone());
        assert_eq!(frames[2], frames[0]);

        fixture.click("increment").unwrap();
        assert_eq!(model.value.get(), 1);
        assert_eq!(fixture.advance().unwrap(), 1);
        fixture.latest_frame().unwrap().assert_text("1").unwrap();
        frames.push(fixture.latest_frame().unwrap().clone());

        model.value.set(40);
        assert_eq!(fixture.advance().unwrap(), 1);
        fixture.latest_frame().unwrap().assert_text("40").unwrap();
        frames.push(fixture.latest_frame().unwrap().clone());
        assert_eq!(fixture.advance().unwrap(), 0);
        snapshots.push(frames);
    }
    assert_eq!(snapshots[0], snapshots[1]);

    let invalid = COUNTER_DOCUMENT.replace("</app:CounterView>", "</app:Wrong>");
    let error = compiled
        .replace_bound(&registry, "invalid.sxml", &invalid, &compiled_model)
        .unwrap_err();
    assert_eq!(
        (error.source_name.as_str(), error.line, error.column),
        ("invalid.sxml", 16, 3)
    );
    assert_eq!(error.construct, "app:Wrong");
    assert_eq!(compiled.latest_frame(), runtime.latest_frame());
    compiled.click("increment").unwrap();
    assert_eq!(compiled_model.value.get(), 41);
    assert_eq!(compiled.advance().unwrap(), 1);
    compiled.latest_frame().unwrap().assert_text("41").unwrap();
}

#[test]
fn compiled_binding_errors_retain_original_source_location() {
    struct EmptyModel;
    impl slate_ui::ViewModel for EmptyModel {
        fn resolve(&self, _: &str) -> Option<slate_ui::Member> {
            None
        }
    }

    let registry = counter_context(Rc::new(FixedMetrics));
    let compiled = registry
        .load_compiled_bound(COMPILED_COUNTER, &EmptyModel)
        .err()
        .unwrap();
    let runtime = registry
        .load_bound("bound_counter.sxml", COUNTER_DOCUMENT, &EmptyModel)
        .err()
        .unwrap();
    assert!(compiled.source_name.ends_with("bound_counter.sxml"));
    assert_eq!(
        (compiled.line, compiled.column),
        (runtime.line, runtime.column)
    );
    assert_eq!(compiled.construct, runtime.construct);
    assert_eq!(compiled.reason, runtime.reason);
    assert!(compiled.reason.contains("unknown property 'value'"));

    let mut registry = registry;
    registry.register_factory(
        slate_ui::sxml::parser::SLATE_NAMESPACE,
        "Border",
        |element| Err(element.token.error("rejected template visual")),
    );
    let model = CounterModel::new();
    let compiled = registry
        .load_compiled_bound(COMPILED_COUNTER, &model)
        .err()
        .unwrap();
    let runtime = registry
        .load_bound("bound_counter.sxml", COUNTER_DOCUMENT, &model)
        .err()
        .unwrap();
    assert_eq!(compiled.construct, "Border");
    assert_eq!(compiled.reason, "rejected template visual");
    assert_eq!(compiled.construct, runtime.construct);
    assert_eq!(compiled.reason, runtime.reason);
    assert_eq!(
        (compiled.line, compiled.column),
        (runtime.line, runtime.column)
    );
}

#[test]
fn shared_template_builds_independent_visual_trees_and_gestures() {
    let registry = counter_context(Rc::new(FixedMetrics));
    let model = CounterModel::new();
    let document = COUNTER_DOCUMENT
        .replace("app:CounterView", "StackPanel")
        .replace("#263B50", "#336699");
    let (body, close) = document.rsplit_once("</StackPanel>").unwrap();
    let document = format!(
        "{body}<Button Name=\"second\" Text=\"Add one\" onClick=\"{{Callback increment}}\" Template=\"CounterButton\"/></StackPanel>{close}"
    );
    let mut fixture = HeadlessFixture::mount(
        &registry,
        "shared.sxml",
        &document,
        &model,
        Size::new_units(480.0, 320.0),
        1.0,
    )
    .unwrap();
    assert_eq!(fixture.advance().unwrap(), 1);
    let idle = fixture.latest_frame().unwrap().clone();
    let first = idle.named_bounds("increment").unwrap();
    let second = idle.named_bounds("second").unwrap();
    assert!(first.y + first.height <= second.y);
    assert_eq!(idle.rectangles().count(), 2);
    for (bounds, label) in [(first, "Increment counter"), (second, "Add one")] {
        let text = idle.texts().find(|text| text.text == label).unwrap();
        assert_eq!(text.color, Color::WHITE);
        assert!(text.baseline > bounds.y && text.baseline < bounds.y + bounds.height);
        assert!(idle
            .rectangles()
            .any(|rect| rect.fill == Color::from_rgb(0x33, 0x66, 0x99)
                && (rect.x, rect.y, rect.width, rect.height)
                    == (bounds.x, bounds.y, bounds.width, bounds.height)));

        let x = bounds.x + bounds.width / 2.0;
        let y = bounds.y + bounds.height / 2.0;
        fixture.pointer(PointerEvent::PrimaryDown(x, y));
        assert_eq!(fixture.advance().unwrap(), 1);
        let pressed = fixture.latest_frame().unwrap();
        assert_eq!(
            pressed.texts().collect::<Vec<_>>(),
            idle.texts().collect::<Vec<_>>()
        );
        let outline: Vec<_> = pressed
            .rectangles()
            .filter(|rect| rect.fill == Color::WHITE)
            .collect();
        assert_eq!(outline.len(), 4);
        assert!(outline.iter().all(|rect| rect.y >= bounds.y + 4.0
            && rect.y + rect.height <= bounds.y + bounds.height - 4.0));
        fixture.pointer(PointerEvent::Cancel);
        fixture.pointer(PointerEvent::PrimaryUp(x, y));
        assert_eq!(model.value.get(), 0);
        assert_eq!(fixture.advance().unwrap(), 1);
        assert_eq!(fixture.latest_frame(), Some(&idle));
    }

    let unknown = document.replace("Template=\"CounterButton\"", "Template=\"Missing\"");
    let error = fixture
        .replace_bound(&registry, "bad-template.sxml", &unknown, &model)
        .unwrap_err();
    assert_eq!(error.construct, "Template");
    assert!(error.reason.contains("unknown ControlTemplate 'Missing'"));
    assert_eq!(fixture.latest_frame(), Some(&idle));
    fixture.click("second").unwrap();
    assert_eq!(model.value.get(), 1);
    fixture.advance().unwrap();
    fixture.latest_frame().unwrap().assert_text("1").unwrap();
}

#[test]
fn malformed_templates_report_the_failing_construct() {
    let registry = counter_context(Rc::new(FixedMetrics));
    let model = CounterModel::new();
    for (body, construct, reason) in [
        (
            r#"<ControlTemplate Key="t"/>"#,
            "ControlTemplate",
            "requires a visual root",
        ),
        (
            r#"<ControlTemplate Key="t"><StackPanel/><StackPanel/></ControlTemplate>"#,
            "StackPanel",
            "requires exactly one visual root",
        ),
        (
            r#"<ControlTemplate Key="t"><StackPanel/></ControlTemplate>
            <ControlTemplate Key="t"><StackPanel/></ControlTemplate>"#,
            "ControlTemplate",
            "duplicate ControlTemplate key",
        ),
        (
            r#"<ControlTemplate Key="t"><Button Template="t" Text="loop" onClick="{Callback increment}"/></ControlTemplate>
            <Button Template="t" Text="outer" onClick="{Callback increment}"/>"#,
            "Template",
            "cannot be used inside a ControlTemplate",
        ),
        (
            r#"<TextBlock Text="{TemplateBinding Text}"/>"#,
            "Text",
            "requires a Button template",
        ),
    ] {
        let document = format!(
            r#"<StackPanel xmlns="http://slate-ui.dev/schema">
            {body}
        </StackPanel>"#
        );
        let error = registry
            .load_bound("invalid-template.sxml", &document, &model)
            .err()
            .unwrap();
        assert_eq!(error.construct, construct);
        assert_eq!(error.source_name, "invalid-template.sxml");
        assert!(error.line > 1 && error.column > 1);
        assert!(error.reason.contains(reason), "{}", error);
    }
}

#[test]
fn headless_counter_mounts_advances_and_routes_logical_pointer_input() {
    let model = CounterModel::new();
    let registry = counter_context(Rc::new(FixedMetrics));
    let empty_name_document = COUNTER_DOCUMENT.replace("Name=\"increment\"", "Name=\"\"");
    let empty_name_error = match HeadlessFixture::mount(
        &registry,
        "empty_name.sxml",
        &empty_name_document,
        &model,
        Size::new_units(480.0, 320.0),
        1.0,
    ) {
        Err(error) => error,
        Ok(_) => panic!("empty Button.Name unexpectedly mounted"),
    };
    assert!(empty_name_error
        .sxml_error()
        .unwrap()
        .reason
        .contains("Button.Name cannot be empty"));
    assert!(std::error::Error::source(&empty_name_error).is_some());

    let mut standalone = RecordingRenderer::default();
    standalone.draw_rectangle(
        ScaleScope::new(10, 10, 1.0, 1.0),
        Length::Units(1.0),
        Length::Units(2.0),
        Length::Units(3.0),
        Length::Units(4.0),
        Color::WHITE,
    );
    assert_eq!(standalone.finish().rectangles().count(), 1);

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
    assert!(matches!(
        initial.records().first(),
        Some(DrawRecord::Rectangle(_))
    ));
    let initial_bounds = initial.named_bounds("increment").unwrap();
    assert!(initial_bounds.x.is_finite() && initial_bounds.y.is_finite());
    assert!(initial_bounds.width > 0.0 && initial_bounds.height > 0.0);
    assert!(initial_bounds.x >= 0.0 && initial_bounds.y >= 0.0);
    assert!(initial_bounds.x + initial_bounds.width <= 480.0);
    assert!(initial_bounds.y + initial_bounds.height <= 320.0);
    let initial_value = initial.texts().find(|text| text.text == "0").unwrap();
    assert!(initial_bounds.y > initial_value.baseline);
    let point = (
        initial_bounds.x + initial_bounds.width / 2.0,
        initial_bounds.y + initial_bounds.height / 2.0,
    );
    assert_eq!(fixture.advance().unwrap(), 0);

    fixture.pointer(PointerEvent::PrimaryDown(point.0, point.1));
    fixture.pointer(PointerEvent::PrimaryUp(point.0, point.1));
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
    assert_eq!(error.construct, "Text");
    assert!(error.reason.contains("unknown property 'missing'"));
    fixture.pointer(PointerEvent::PrimaryUp(point.0, point.1));
    assert_eq!(model.value.get(), 40);
    assert_eq!(fixture.advance().unwrap(), 1);
    fixture.latest_frame().unwrap().assert_text("40").unwrap();
    assert_eq!(fixture.advance().unwrap(), 0);

    fixture.click("increment").unwrap();
    assert_eq!(model.value.get(), 41);
    assert_eq!(fixture.advance().unwrap(), 1);
    fixture.latest_frame().unwrap().assert_text("41").unwrap();
    assert_eq!(fixture.advance().unwrap(), 0);

    fixture
        .replace_bound(
            &registry,
            "replacement_counter.sxml",
            COUNTER_DOCUMENT,
            &model,
        )
        .unwrap();
    assert!(fixture
        .click("increment")
        .unwrap_err()
        .to_string()
        .contains("call advance first"));
    assert_eq!(model.value.get(), 41);
    assert_eq!(fixture.advance().unwrap(), 1);
    assert_eq!(fixture.advance().unwrap(), 0);
    fixture.click("increment").unwrap();
    assert_eq!(model.value.get(), 42);
    assert_eq!(fixture.advance().unwrap(), 1);
    fixture.latest_frame().unwrap().assert_text("42").unwrap();
    assert_eq!(fixture.advance().unwrap(), 0);
}
