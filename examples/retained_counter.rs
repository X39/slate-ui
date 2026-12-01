#[path = "retained_counter/model.rs"]
mod model;
#[path = "retained_counter/caption.rs"]
mod caption;
use caption::Caption;
use slate_ui::components::{TextBlock, TextMetrics, LABEL_LINE_HEIGHT};
use slate_ui::sxml::parser::SlateContext;
use slate_ui::sxml::parser::SLATE_NAMESPACE;
use slate_ui::{Color, Component, Length, Renderer, ScaleScope, Size};
use std::rc::Rc;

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

fn logical_size(size: Size<f32>, scale: ScaleScope) -> (f32, f32) {
    (
        scale.to_units_horizontal(size.width),
        scale.to_units_vertical(size.height),
    )
}

fn draw_rect(
    renderer: &mut dyn Renderer,
    scale: ScaleScope,
    x: f32,
    y: f32,
    width: f32,
    height: f32,
    color: Color,
) {
    if width > 0.0 && height > 0.0 {
        renderer.draw_rectangle(
            scale,
            Length::Units(x),
            Length::Units(y),
            Length::Units(width),
            Length::Units(height),
            color,
        );
    }
}

#[derive(Default)]
struct Zero {
    #[cfg(test)]
    measured: std::rc::Rc<std::cell::Cell<Option<Size<f32>>>>,
    width: f32,
    height: f32,
    stroke: f32,
}

impl Component for Zero {
    fn measure(&self, available: Size<f32>, scale: ScaleScope) -> Size<f32> {
        #[cfg(test)]
        self.measured.set(Some(available));
        let (width, height) = logical_size(available, scale);
        let factor = f32::min(1.0, f32::min(width / 48.0, height / 64.0)).max(0.0);
        Size::new_units(48.0 * factor, 64.0 * factor)
    }

    fn arrange(&mut self, given: Size<f32>, scale: ScaleScope) -> Size<f32> {
        let measured = self.measure(given, scale);
        (self.width, self.height) = logical_size(measured, scale);
        self.stroke = 8.0 * (self.width / 48.0);
        measured
    }

    fn render(&self, renderer: &mut dyn Renderer, scale: ScaleScope) {
        let accent = Color::from_rgb(0x26, 0x3b, 0x50);
        draw_rect(renderer, scale, 0.0, 0.0, self.width, self.stroke, accent);
        draw_rect(
            renderer,
            scale,
            0.0,
            self.stroke,
            self.stroke,
            self.height - self.stroke * 2.0,
            accent,
        );
        draw_rect(
            renderer,
            scale,
            self.width - self.stroke,
            self.stroke,
            self.stroke,
            self.height - self.stroke * 2.0,
            accent,
        );
        draw_rect(
            renderer,
            scale,
            0.0,
            self.height - self.stroke,
            self.width,
            self.stroke,
            accent,
        );
    }
}

struct Panel {
    width: f32,
    height: f32,
    zero_x: f32,
    zero_y: f32,
    zero: Box<dyn Component>,
    caption: Box<dyn Component>,
}

impl Component for Panel {
    fn measure(&self, available: Size<f32>, scale: ScaleScope) -> Size<f32> {
        let (width, height) = logical_size(available, scale);
        self.caption.measure(
            Size::new_units((width - 16.0).max(0.0), LABEL_LINE_HEIGHT),
            scale,
        );
        self.zero.measure(
            Size::new_units((width - 8.0).max(0.0), (height - 8.0).max(0.0)),
            scale,
        );
        available
    }

    fn arrange(&mut self, given: Size<f32>, scale: ScaleScope) -> Size<f32> {
        (self.width, self.height) = logical_size(given, scale);
        let inner_width = (self.width - 8.0).max(0.0);
        let inner_height = (self.height - 8.0).max(0.0);
        let zero_size = self
            .zero
            .arrange(Size::new_units(inner_width, inner_height), scale);
        let (zero_width, zero_height) = logical_size(zero_size, scale);
        self.zero_x = 4.0 + (inner_width - zero_width) / 2.0;
        self.zero_y = 4.0 + (inner_height - zero_height) / 2.0;
        let space = (self.zero_y - 8.0 - 16.0).max(0.0);
        self.caption
            .arrange(Size::new_units((self.width - 16.0).max(0.0), space), scale);
        given
    }

    fn render(&self, renderer: &mut dyn Renderer, scale: ScaleScope) {
        draw_rect(
            renderer,
            scale,
            0.0,
            0.0,
            self.width,
            self.height,
            Color::LIGHT_GRAY,
        );
        renderer.translate(scale, Length::Units(8.0), Length::Units(16.0));
        self.caption.render(renderer, scale);
        renderer.translate(scale, Length::Units(-8.0), Length::Units(-16.0));
        renderer.translate(
            scale,
            Length::Units(self.zero_x),
            Length::Units(self.zero_y),
        );
        self.zero.render(renderer, scale);
        renderer.translate(
            scale,
            Length::Units(-self.zero_x),
            Length::Units(-self.zero_y),
        );

        let accent = Color::from_rgb(0x26, 0x3b, 0x50);
        let outline = f32::min(4.0, f32::min(self.width, self.height) / 2.0).max(0.0);
        draw_rect(renderer, scale, 0.0, 0.0, self.width, outline, accent);
        draw_rect(
            renderer,
            scale,
            0.0,
            outline,
            outline,
            self.height - outline * 2.0,
            accent,
        );
        draw_rect(
            renderer,
            scale,
            self.width - outline,
            outline,
            outline,
            self.height - outline * 2.0,
            accent,
        );
        draw_rect(
            renderer,
            scale,
            0.0,
            self.height - outline,
            self.width,
            outline,
            accent,
        );
    }
}

struct CounterRoot {
    width: f32,
    height: f32,
    panel_x: f32,
    panel_y: f32,
    panel: Panel,
}

const COUNTER_DOCUMENT: &str = include_str!("counter.sxml");
const APP_NAMESPACE: &str = "urn:slate-ui:counter";

impl CounterRoot {
    fn new(caption: Box<dyn Component>, zero: Box<dyn Component>) -> Self {
        Self {
            width: 0.0,
            height: 0.0,
            panel_x: 0.0,
            panel_y: 0.0,
            panel: Panel {
                width: 0.0,
                height: 0.0,
                zero_x: 0.0,
                zero_y: 0.0,
                caption,
                zero,
            },
        }
    }
}

fn register_view(context: &mut SlateContext) {
    context.register_factory(APP_NAMESPACE, "Caption", |element| {
        let mut words = Vec::new();
        for child in element.take_children()? {
            if child.name.namespace != SLATE_NAMESPACE || child.name.local != "TextBlock" {
                return Err(child.token.error("expected a TextBlock caption child"));
            }
            words.push(child.into_component());
        }
        Ok(Box::new(Caption::new(words)))
    });
    context.register_factory(APP_NAMESPACE, "CounterView", |element| {
        let mut children = element.take_children()?.into_iter();
        let caption = children
            .next()
            .ok_or_else(|| element.token.error("expected a Caption child"))?;
        if caption.name.namespace != APP_NAMESPACE || caption.name.local != "Caption" {
            return Err(caption.token.error("expected a Caption child"));
        }
        let zero = children
            .next()
            .ok_or_else(|| element.token.error("expected a Zero child"))?;
        if zero.name.namespace != APP_NAMESPACE || zero.name.local != "Zero" {
            return Err(zero.token.error("expected a Zero child"));
        }
        if let Some(extra) = children.next() {
            return Err(extra.token.error("unexpected child after Zero"));
        }
        Ok(Box::new(CounterRoot::new(
            caption.into_component(),
            zero.into_component(),
        )))
    });
}

fn counter_context(metrics: Rc<dyn TextMetrics>) -> SlateContext {
    let mut context = SlateContext::new();
    TextBlock::register(&mut context, metrics);
    register_view(&mut context);
    context.register_factory(APP_NAMESPACE, "Zero", |_| Ok(Box::new(Zero::default())));
    context
}

impl Component for CounterRoot {
    fn measure(&self, available: Size<f32>, scale: ScaleScope) -> Size<f32> {
        let (width, height) = logical_size(available, scale);
        self.panel.measure(
            Size::new_units(
                f32::min(320.0, (width - 48.0).max(0.0)),
                f32::min(160.0, (height - 48.0).max(0.0)),
            ),
            scale,
        );
        available
    }

    fn arrange(&mut self, given: Size<f32>, scale: ScaleScope) -> Size<f32> {
        (self.width, self.height) = logical_size(given, scale);
        let panel_width = f32::min(320.0, (self.width - 48.0).max(0.0));
        let panel_height = f32::min(160.0, (self.height - 48.0).max(0.0));
        self.panel_x = (self.width - panel_width) / 2.0;
        self.panel_y = (self.height - panel_height) / 2.0;
        self.panel
            .arrange(Size::new_units(panel_width, panel_height), scale);
        given
    }

    fn render(&self, renderer: &mut dyn Renderer, scale: ScaleScope) {
        draw_rect(
            renderer,
            scale,
            0.0,
            0.0,
            self.width,
            self.height,
            Color::WHITE,
        );
        renderer.translate(
            scale,
            Length::Units(self.panel_x),
            Length::Units(self.panel_y),
        );
        self.panel.render(renderer, scale);
        renderer.translate(
            scale,
            Length::Units(-self.panel_x),
            Length::Units(-self.panel_y),
        );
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
    while let Some(flag) = args.next() {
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
    let mounted = Rc::new(std::cell::Cell::new(None));
    let mut builder = AppBuilder::new();
    if let Some(path) = replacement {
        let registry = registry.clone();
        let mounted = mounted.clone();
        let mut pending = Some(path);
        builder = builder.on_resized(move |app, handle, width, height| {
            if Some(handle) == mounted.get() && height > width {
                if let Some(path) = pending.take() {
                    let label = path.to_string_lossy();
                    match std::fs::read_to_string(&path) {
                        Ok(xml) => {
                            if let Err(error) = app.load_and_mount(handle, &registry, &label, &xml)
                            {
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
                app.load_and_mount(handle, &registry, &path.to_string_lossy(), &xml)?;
            } else {
                app.load_and_mount(handle, &registry, "counter.sxml", COUNTER_DOCUMENT)?;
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
        let swapped = COUNTER_DOCUMENT
            .replace("Text=\"Counter\"", "Text=\"temp\"")
            .replace("Text=\"value\"", "Text=\"Counter\"")
            .replace("Text=\"temp\"", "Text=\"value\"");
        for (xml, expected, first_width) in [
            (COUNTER_DOCUMENT, ["Counter", "value"], 49.),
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
        let long = COUNTER_DOCUMENT
            .replace("Text=\"Counter\"", "Text=\"é日ablong\"")
            .replace("Text=\"value\"", "Text=\"x\"");
        let frame = record_document(&long, 88., 320., 1.);
        assert_eq!(frame.words.len(), 1);
        assert_eq!(
            (frame.words[0].text.as_str(), frame.words[0].x),
            ("é日a", 34.0)
        );
        assert!(record_document(COUNTER_DOCUMENT, 480., 150., 1.)
            .words
            .is_empty());
        assert!(record_document(COUNTER_DOCUMENT, 63., 320., 1.)
            .words
            .is_empty());
    }

    #[test]
    fn embedded_text_literal_controls_caption_ink() {
        for word in ["Counter", "Changed"] {
            let frame = record_document(
                &COUNTER_DOCUMENT.replace("Text=\"Counter\"", &format!("Text=\"{word}\"")),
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
            .load("counter.sxml", COUNTER_DOCUMENT)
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
        let error = missing
            .load("counter.sxml", COUNTER_DOCUMENT)
            .err()
            .unwrap();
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
        fn advance(&self, text: &str, _: ScaleScope) -> f32 { 6.*text.chars().count() as f32 }
        fn baseline(&self, _: ScaleScope) -> f32 {12.}
    }
    fn bound_source() -> String {
        COUNTER_DOCUMENT.replace("<app:Zero/>", r#"<TextBlock Text="{Binding value}"/><Button Text="Increment counter" onClick="{Callback increment}"/>"#)
    }
    #[test]
    fn pointer_bound_view() {
        let model=CounterModel::new();
        let view=counter_context(Rc::new(Metrics)).load_bound("bound",&bound_source(),&model);
        assert!(view.is_ok(), "registered bound view should build: {:?}", view.err());
    }
}
