#[path = "retained_counter/caption.rs"]
mod caption;
#[path = "retained_counter/model.rs"]
mod model;
#[path = "retained_counter/view.rs"]
mod view;
#[cfg(test)]
use caption::Caption;
#[cfg(test)]
use slate_ui::components::{TextBlock, TextMetrics};
#[cfg(test)]
use slate_ui::sxml::parser::SlateContext;
#[cfg(test)]
use slate_ui::Color;
use slate_ui::{Component, Length, Renderer, ScaleScope, Size};
use std::rc::Rc;
use view::*;

#[cfg(any(test, feature = "skia-gl"))]
const COMPILED_COUNTER: slate_ui::sxml::CompiledDocument =
    include!(concat!(env!("OUT_DIR"), "/retained_counter.rs"));

#[cfg(test)]
#[derive(Debug)]
struct RecordedWord {
    text: String,
    x: f32,
    baseline: f32,
    color: Color,
    after_rectangles: usize,
}

#[cfg(test)]
#[derive(Clone, Debug, PartialEq)]
struct DrawOp {
    x: f32,
    y: f32,
    width: f32,
    height: f32,
    color: Color,
}

#[cfg(test)]
#[derive(Default)]
struct RecordingRenderer {
    operations: Vec<DrawOp>,
    words: Vec<RecordedWord>,
    offset_x: f32,
    offset_y: f32,
}

#[cfg(test)]
impl Renderer for RecordingRenderer {
    fn draw_rectangle(
        &mut self,
        scale: ScaleScope,
        x: Length<f32>,
        y: Length<f32>,
        width: Length<f32>,
        height: Length<f32>,
        fill: Color,
    ) {
        let x: f32 = scale.to_pixels_horizontal(x);
        let y: f32 = scale.to_pixels_vertical(y);
        let width: f32 = scale.to_pixels_horizontal(width);
        let height: f32 = scale.to_pixels_vertical(height);
        self.operations.push(DrawOp {
            x: self.offset_x + x,
            y: self.offset_y + y,
            width,
            height,
            color: fill,
        });
    }

    fn draw_text(&mut self, scale: ScaleScope, text: &str, x: f32, baseline: f32, color: Color) {
        let x: f32 = scale.to_pixels_horizontal(Length::Units(x));
        let y: f32 = scale.to_pixels_vertical(Length::Units(baseline));
        self.words.push(RecordedWord {
            text: text.to_owned(),
            x: self.offset_x + x,
            baseline: self.offset_y + y,
            color,
            after_rectangles: self.operations.len(),
        });
    }

    fn translate(&mut self, scale: ScaleScope, x: Length<f32>, y: Length<f32>) {
        let x: f32 = scale.to_pixels_horizontal(x);
        let y: f32 = scale.to_pixels_vertical(y);
        self.offset_x += x;
        self.offset_y += y;
    }
}

#[cfg(not(feature = "skia-gl"))]
fn main() {}

#[cfg(feature = "skia-gl")]
fn run() -> Result<(), Box<dyn std::error::Error>> {
    use slate_ui::abstraction::RenderSurface;
    use slate_ui::application::AppBuilder;
    use slate_ui::renderers::{SkiaRenderer, SkiaTextMetrics};
    use std::path::PathBuf;

    let mut args = std::env::args_os().skip(1);
    let mut initial = None;
    let mut replacement = None;
    let mut portrait_value: Option<i32> = None;
    while let Some(flag) = args.next() {
        if flag == "--set-on-portrait" {
            if portrait_value.is_some() {
                return Err("duplicate --set-on-portrait".into());
            }
            let raw = args
                .next()
                .ok_or("--set-on-portrait needs a signed 32-bit integer")?;
            portrait_value = Some(
                raw.to_str()
                    .and_then(|s| s.parse().ok())
                    .ok_or("--set-on-portrait needs a signed 32-bit integer")?,
            );
            continue;
        }
        let target = match flag.to_str() {
            Some("--initial") => &mut initial,
            Some("--replacement") => &mut replacement,
            _ => return Err(format!("unknown argument {}", flag.to_string_lossy()).into()),
        };
        if target.is_some() {
            return Err(format!("duplicate argument {}", flag.to_string_lossy()).into());
        }
        *target = Some(PathBuf::from(args.next().ok_or_else(|| {
            format!("expected a file after {}", flag.to_string_lossy())
        })?));
    }
    let registry = Rc::new(counter_context(Rc::new(SkiaTextMetrics::system()?)));
    let model = Rc::new(model::CounterModel::new());
    let mounted = Rc::new(std::cell::Cell::new(None));
    let mut builder = AppBuilder::new();
    if replacement.is_some() || portrait_value.is_some() {
        let registry = registry.clone();
        let mounted = mounted.clone();
        let model = model.clone();
        let mut pending = replacement;
        builder = builder.on_resized(move |app, handle, width, height| {
            if Some(handle) == mounted.get() && height > width {
                if let Some(value) = portrait_value.take() {
                    model.value.set(value);
                }
                if let Some(path) = pending.take() {
                    let label = path.to_string_lossy();
                    match std::fs::read_to_string(&path) {
                        Ok(xml) => {
                            if let Err(error) = app.load_and_mount_bound(
                                handle,
                                &registry,
                                &label,
                                &xml,
                                model.as_ref(),
                            ) {
                                eprintln!("{error}");
                            }
                        }
                        Err(error) => eprintln!("{label}: {error}"),
                    }
                }
            }
        });
    }
    builder
        .on_resumed(move |app, event_loop| {
            let handle = app.create_window(event_loop)?;
            if let Some(path) = &initial {
                let xml = std::fs::read_to_string(path)
                    .map_err(|e| format!("{}: {e}", path.display()))?;
                app.load_and_mount_bound(
                    handle,
                    &registry,
                    &path.to_string_lossy(),
                    &xml,
                    model.as_ref(),
                )?;
            } else {
                let view = registry.load_compiled_bound(COMPILED_COUNTER, model.as_ref())?;
                app.mount_bound(handle, view)?;
            }
            mounted.set(Some(handle));
            Ok(())
        })
        .run(|event_loop| {
            SkiaRenderer::create(event_loop).map(|surface| surface as Box<dyn RenderSurface>)
        })?;
    Ok(())
}

#[cfg(feature = "skia-gl")]
fn main() -> std::process::ExitCode {
    let result = run();
    if let Err(error) = result {
        eprintln!("{error}");
        return std::process::ExitCode::FAILURE;
    }
    std::process::ExitCode::SUCCESS
}

#[cfg(test)]
mod tests {
    use super::*;
    const STATIC_DOCUMENT: &str = include_str!("retained_counter/static_counter.sxml");

    struct FixedMetrics;
    impl TextMetrics for FixedMetrics {
        fn advance(&self, text: &str, _: ScaleScope) -> f32 {
            text.chars().count() as f32 * 7.0
        }
        fn baseline(&self, _: ScaleScope) -> f32 {
            12.0
        }
    }

    fn record_document(xml: &str, width: f32, height: f32, density: f32) -> RecordingRenderer {
        let mut root = counter_context(Rc::new(FixedMetrics))
            .load("counter.sxml", xml)
            .unwrap();
        let scale = ScaleScope::new(
            (width * density) as usize,
            (height * density) as usize,
            density,
            density,
        );
        let bounds = Size::new_units(width, height);
        root.measure(bounds, scale);
        root.arrange(bounds, scale);
        let mut recorder = RecordingRenderer::default();
        root.render(&mut recorder, scale);
        recorder
    }

    fn op(x: f32, y: f32, width: f32, height: f32, color: Color) -> DrawOp {
        DrawOp {
            x,
            y,
            width,
            height,
            color,
        }
    }

    fn draw_frame(root: &mut CounterRoot, width: f32, height: f32) -> Vec<DrawOp> {
        let scale = ScaleScope::new(width as usize, height as usize, 1.0, 1.0);
        let viewport = Size::new_units(width, height);
        root.measure(viewport, scale);
        root.arrange(viewport, scale);
        let mut renderer = RecordingRenderer::default();
        root.render(&mut renderer, scale);
        renderer.operations
    }

    #[test]
    fn caption_order_positions_and_truncation_follow_source() {
        let swapped = STATIC_DOCUMENT
            .replace("Text=\"Counter\"", "Text=\"temp\"")
            .replace("Text=\"value\"", "Text=\"Counter\"")
            .replace("Text=\"temp\"", "Text=\"value\"");
        for (xml, expected, first_width) in [
            (STATIC_DOCUMENT, ["Counter", "value"], 49.),
            (&swapped, ["value", "Counter"], 35.),
        ] {
            for (width, height, density) in [(480., 320., 1.), (320., 480., 1.), (480., 320., 1.75)]
            {
                let frame = record_document(xml, width, height, density);
                assert_eq!(
                    frame
                        .words
                        .iter()
                        .map(|w| w.text.as_str())
                        .collect::<Vec<_>>(),
                    expected
                );
                let x = width / 2. - 44.;
                assert_eq!(
                    (frame.words[0].x, frame.words[1].x),
                    (
                        (x * density).round(),
                        ((x + first_width + 4.) * density).round()
                    )
                );
                for word in &frame.words {
                    assert_eq!(word.baseline, (height / 2. - 80. + 16. + 12.) * density);
                    assert_eq!(word.after_rectangles, 2);
                }
            }
        }
        let long = STATIC_DOCUMENT
            .replace("Text=\"Counter\"", "Text=\"é日ablong\"")
            .replace("Text=\"value\"", "Text=\"x\"");
        let frame = record_document(&long, 88., 320., 1.);
        assert_eq!(frame.words.len(), 1);
        assert_eq!(
            (frame.words[0].text.as_str(), frame.words[0].x),
            ("é日a", 34.0)
        );
        assert!(record_document(STATIC_DOCUMENT, 480., 150., 1.)
            .words
            .is_empty());
        assert!(record_document(STATIC_DOCUMENT, 63., 320., 1.)
            .words
            .is_empty());
    }

    #[test]
    fn embedded_text_literal_controls_caption_ink() {
        for word in ["Counter", "Changed"] {
            let frame = record_document(
                &STATIC_DOCUMENT.replace("Text=\"Counter\"", &format!("Text=\"{word}\"")),
                480.,
                320.,
                1.,
            );
            assert_eq!(frame.words[0].text, word);
            assert_eq!(frame.words[0].color, Color::from_rgb(0x26, 0x3b, 0x50));
            assert_eq!(frame.words[0].baseline, 108.);
            assert_eq!(frame.words[0].after_rectangles, 2);
        }
    }

    #[test]
    fn embedded_document_supplies_the_four_zero_strokes() {
        let scale = ScaleScope::new(480, 320, 1.0, 1.0);
        let mut root = counter_context(Rc::new(FixedMetrics))
            .load("counter.sxml", STATIC_DOCUMENT)
            .unwrap();
        root.arrange(Size::new_units(480.0, 320.0), scale);
        let mut recorder = RecordingRenderer::default();
        root.render(&mut recorder, scale);
        let ink = Color::from_rgb(0x26, 0x3b, 0x50);
        assert_eq!(
            &recorder.operations[2..6],
            &[
                op(216.0, 128.0, 48.0, 8.0, ink),
                op(216.0, 136.0, 8.0, 48.0, ink),
                op(256.0, 136.0, 8.0, 48.0, ink),
                op(216.0, 184.0, 48.0, 8.0, ink),
            ]
        );
        let mut missing = SlateContext::new();
        register_view(&mut missing);
        TextBlock::register(&mut missing, Rc::new(FixedMetrics));
        let error = missing.load("counter.sxml", STATIC_DOCUMENT).err().unwrap();
        assert!(error.to_string().contains("app:Zero"));
    }

    #[test]
    fn measurement_reaches_the_leaf_before_arrange_at_double_density() {
        let scale = ScaleScope::new(640, 960, 2.0, 2.0);
        let viewport = Size::new_pixels(640.0, 960.0);
        let zero = Zero::default();
        let measured = zero.measured.clone();
        let mut root = CounterRoot::new(Box::new(Caption::new(vec![])), Box::new(zero));
        assert_eq!(root.measure(viewport, scale), viewport);
        assert_eq!(measured.get(), Some(Size::new_units(264.0, 152.0)));
        assert_eq!(root.arrange(viewport, scale), viewport);

        let mut renderer = RecordingRenderer::default();
        root.render(&mut renderer, scale);
        assert_eq!(
            renderer.operations[0],
            op(0.0, 0.0, 640.0, 960.0, Color::WHITE)
        );
        assert_eq!(
            renderer.operations[1],
            op(48.0, 320.0, 544.0, 320.0, Color::LIGHT_GRAY)
        );
        assert_eq!(
            renderer.operations[2],
            op(272.0, 416.0, 96.0, 16.0, Color::from_rgb(0x26, 0x3b, 0x50))
        );
    }

    #[test]
    fn fractional_scale_preserves_the_full_drawable_extent() {
        let scale = ScaleScope::new(601, 479, 1.75, 1.75);
        let mut root = CounterRoot::new(Box::new(Caption::new(vec![])), Box::new(Zero::default()));
        let viewport = Size::new_pixels(601.0, 479.0);
        root.measure(viewport, scale);
        root.arrange(viewport, scale);
        let mut renderer = RecordingRenderer::default();
        root.render(&mut renderer, scale);
        assert_eq!(
            renderer.operations[0],
            op(0.0, 0.0, 601.0, 479.0, Color::WHITE)
        );
    }

    #[test]
    fn recording_renderer_landscape_path() {
        let mut root = CounterRoot::new(Box::new(Caption::new(vec![])), Box::new(Zero::default()));
        let accent = Color::from_rgb(0x26, 0x3b, 0x50);
        assert_eq!(
            draw_frame(&mut root, 480.0, 320.0),
            vec![
                op(0.0, 0.0, 480.0, 320.0, Color::WHITE),
                op(80.0, 80.0, 320.0, 160.0, Color::LIGHT_GRAY),
                op(216.0, 128.0, 48.0, 8.0, accent),
                op(216.0, 136.0, 8.0, 48.0, accent),
                op(256.0, 136.0, 8.0, 48.0, accent),
                op(216.0, 184.0, 48.0, 8.0, accent),
                op(80.0, 80.0, 320.0, 4.0, accent),
                op(80.0, 84.0, 4.0, 152.0, accent),
                op(396.0, 84.0, 4.0, 152.0, accent),
                op(80.0, 236.0, 320.0, 4.0, accent),
            ]
        );
    }

    #[test]
    fn recording_renderer_contract_matrix() {
        let accent = Color::from_rgb(0x26, 0x3b, 0x50);
        let mut root = CounterRoot::new(Box::new(Caption::new(vec![])), Box::new(Zero::default()));
        let portrait = draw_frame(&mut root, 320.0, 480.0);
        assert_eq!(
            portrait,
            vec![
                op(0.0, 0.0, 320.0, 480.0, Color::WHITE),
                op(24.0, 160.0, 272.0, 160.0, Color::LIGHT_GRAY),
                op(136.0, 208.0, 48.0, 8.0, accent),
                op(136.0, 216.0, 8.0, 48.0, accent),
                op(176.0, 216.0, 8.0, 48.0, accent),
                op(136.0, 264.0, 48.0, 8.0, accent),
                op(24.0, 160.0, 272.0, 4.0, accent),
                op(24.0, 164.0, 4.0, 152.0, accent),
                op(292.0, 164.0, 4.0, 152.0, accent),
                op(24.0, 316.0, 272.0, 4.0, accent),
            ]
        );

        let narrow = draw_frame(&mut root, 50.0, 50.0);
        assert!(narrow.iter().all(|draw| {
            draw.width > 0.0
                && draw.height > 0.0
                && draw.x >= 0.0
                && draw.y >= 0.0
                && draw.x + draw.width <= 50.0
                && draw.y + draw.height <= 50.0
        }));

        let first = draw_frame(&mut root, 480.0, 320.0);
        let root_address = &root as *const CounterRoot;
        let second = draw_frame(&mut root, 480.0, 320.0);
        assert_eq!(first, second);
        assert_eq!(root_address, &root as *const CounterRoot);
    }
}

#[cfg(test)]
mod bound_tests {
    use super::*;
    use model::CounterModel;

    struct Metrics;
    impl TextMetrics for Metrics {
        fn advance(&self, text: &str, _: ScaleScope) -> f32 {
            6. * text.chars().count() as f32
        }
        fn baseline(&self, _: ScaleScope) -> f32 {
            12.
        }
    }
    fn arrange_frame(
        root: &mut dyn Component,
        width: f32,
        height: f32,
        density: f32,
    ) -> RecordingRenderer {
        let scale = ScaleScope::new(
            (width * density) as usize,
            (height * density) as usize,
            density,
            density,
        );
        let given = Size::new_units(width, height);
        root.measure(given, scale);
        root.arrange(given, scale);
        let mut frame = RecordingRenderer::default();
        root.render(&mut frame, scale);
        frame
    }
    #[test]
    fn bound_value_layout() {
        let model = CounterModel::new();
        let mut root = counter_context(Rc::new(Metrics))
            .load_compiled_bound(COMPILED_COUNTER, &model)
            .unwrap()
            .root;
        for (w, h, d, x, y) in [
            (480., 320., 1., 168., 180.),
            (320., 480., 1., 88., 260.),
            (480., 320., 1.75, 168., 180.),
        ] {
            let frame = arrange_frame(&mut *root, w, h, d);
            let labels: Vec<_> = frame.words.iter().map(|word| word.text.as_str()).collect();
            assert_eq!(labels, ["Counter", "value", "0", "Increment counter"]);
            let button = frame
                .operations
                .iter()
                .find(|op| op.width == 144. * d && op.height == 44. * d)
                .unwrap();
            assert_eq!(
                (button.x, button.y, button.color),
                (x * d, y * d, Color::from_rgb(0x26, 0x3b, 0x50))
            );
            assert_eq!(frame.words[3].color, Color::WHITE);
            assert!((frame.words[3].x + (6. * 17. / 2.) * d - w * d / 2.).abs() <= 1.);
            assert!((frame.words[2].baseline - (y - 42. + 12.) * d).abs() <= 1.);
        }
        for (w, h, words) in [
            (480., 155., vec!["0", "Increment counter"]),
            (120., 320., vec!["Counter", "v", "0"]),
            (180., 320., vec!["Counter", "value", "0"]),
            (480., 120., vec!["0"]),
        ] {
            let frame = arrange_frame(&mut *root, w, h, 1.);
            assert_eq!(
                frame
                    .words
                    .iter()
                    .map(|w| w.text.as_str())
                    .collect::<Vec<_>>(),
                words
            );
            if !words.contains(&"Increment counter") {
                assert!(!root.pointer(slate_ui::PointerEvent::PrimaryDown(w / 2., h / 2.)));
                assert!(!root.pointer(slate_ui::PointerEvent::PrimaryUp(w / 2., h / 2.)));
                assert_eq!(model.value.get(), 0);
            }
        }
        assert_eq!(arrange_frame(&mut *root, 480., 320., 1.).words.len(), 4);
    }
    #[test]
    fn bound_value_overflow() {
        let model = CounterModel::new();
        let mut root = counter_context(Rc::new(Metrics))
            .load_bound("bound", COUNTER_DOCUMENT, &model)
            .unwrap()
            .root;
        for (value, width, expected) in [
            (9, 480., "9"),
            (10, 480., "10"),
            (-421, 80., "…"),
            (-421, 69., ""),
            (42, 320., "42"),
        ] {
            model.value.set(value);
            let frame = arrange_frame(&mut *root, width, 320., 1.);
            let numeric = frame.words.iter().find(|w| {
                w.text
                    .starts_with(|c: char| c == '-' || c == '…' || c.is_ascii_digit())
            });
            assert_eq!(numeric.map_or("", |w| w.text.as_str()), expected);
            if let Some(word) = numeric {
                assert!(
                    (word.x + (6. * expected.chars().count() as f32) / 2. - width / 2.).abs() <= 1.
                );
            }
        }
        model.value.set(-12345);
        let mut frame = RecordingRenderer::default();
        root.render(&mut frame, ScaleScope::new(320, 320, 1., 1.));
        assert!(frame.words.iter().any(|w| w.text == "42"));
    }
    #[test]
    fn pointer_bounds_and_feedback() {
        use slate_ui::PointerEvent::*;
        use std::cell::Cell;
        let mut model = CounterModel::new();
        let calls = Rc::new(Cell::new(0));
        let record = calls.clone();
        let increment = model.increment.clone();
        model.increment = Rc::new(move || {
            record.set(record.get() + 1);
            increment.invoke();
        });
        let mut root = counter_context(Rc::new(Metrics))
            .load_bound("bound", COUNTER_DOCUMENT, &model)
            .unwrap()
            .root;
        let density = 1.75;
        let frame = arrange_frame(&mut *root, 481., 321., density);
        let b = frame
            .operations
            .iter()
            .find(|r| r.width == 144. * density)
            .unwrap();
        let (left, top, right, bottom) = (
            b.x / density,
            b.y / density,
            (b.x + b.width) / density,
            (b.y + b.height) / density,
        );
        for (x, y) in [(right, top), (left, bottom), (left - 1., top)] {
            assert!(!root.pointer(PrimaryDown(x, y)));
            root.pointer(Move(left + 1., top + 1.));
            assert!(!root.pointer(PrimaryUp(left + 1., top + 1.)));
        }
        let scale = ScaleScope::new(842, 562, density, density);
        let paint = |root: &dyn Component| {
            let mut r = RecordingRenderer::default();
            root.render(&mut r, scale);
            r
        };
        assert!(root.pointer(PrimaryDown(left, top)));
        let pressed = paint(&*root);
        assert!(pressed.operations.iter().any(|r| r.color == Color::WHITE
            && r.width == (136. * density).round()
            && r.height == density.round()));
        assert!(root.pointer(Leave));
        assert_eq!(paint(&*root).operations, frame.operations);
        assert!(root.pointer(Move(left + 1., top + 1.)));
        assert_eq!(paint(&*root).operations, pressed.operations);
        assert!(root.pointer(PrimaryUp(right, top)));
        assert_eq!(calls.get(), 0);
        assert!(root.pointer(PrimaryDown(left, top)));
        assert!(root.pointer(PrimaryUp(left, top)));
        assert!(!root.pointer(PrimaryUp(left, top)));
        assert_eq!(calls.get(), 1);
    }
    #[test]
    fn pointer_bound_view() {
        let model = CounterModel::new();
        let view = counter_context(Rc::new(Metrics)).load_bound("bound", COUNTER_DOCUMENT, &model);
        let mut root = view.unwrap().root;
        let scale = ScaleScope::new(480, 320, 1., 1.);
        let size = Size::new_units(480., 320.);
        root.arrange(size, scale);
        let mut frame = RecordingRenderer::default();
        root.render(&mut frame, scale);
        assert!(frame.words.iter().any(|w| w.text == "Increment counter"));
        assert_eq!(model.value.get(), 0);
        assert!(root.pointer(slate_ui::PointerEvent::PrimaryDown(200., 200.)));
        assert_eq!(model.value.get(), 0);
        assert!(root.pointer(slate_ui::PointerEvent::PrimaryUp(200., 200.)));
        assert_eq!(model.value.get(), 1);
        root.arrange(size, scale);
        frame.words.clear();
        root.render(&mut frame, scale);
        assert!(frame.words.iter().any(|w| w.text == "1"));
    }
}
