use crate::components::{TextMetrics, LABEL_LINE_HEIGHT};
use crate::sxml::parser::{SlateContext, SLATE_NAMESPACE};
use crate::{Color, Command, Component, Length, PointerEvent, Renderer, ScaleScope, Size};
use std::rc::Rc;

pub struct Button {
    label: String,
    #[cfg(feature = "headless-test")]
    name: Option<String>,
    command: Rc<dyn Command>,
    metrics: Rc<dyn TextMetrics>,
    width: f32,
    height: f32,
    label_x: f32,
    baseline: f32,
    label_visible: bool,
    pressed_inset: f32,
    pressed_stroke: f32,
    armed: bool,
    pressed: bool,
}

impl Button {
    pub fn register(context: &mut SlateContext, metrics: Rc<dyn TextMetrics>) {
        context.register_bound_factory(SLATE_NAMESPACE, "Button", move |element, bindings| {
            let label = element
                .take_property("", "Text")
                .ok_or_else(|| element.token.error("Button requires a Text label"))?;
            if label.value.trim_start().starts_with('{') {
                return Err(label.token.error(
                    "Button.Text requires a literal label. Set Text to the button caption.",
                ));
            }
            let name = element.take_property("", "Name");
            if let Some(name) = name.as_ref() {
                if name.value.trim().is_empty() {
                    return Err(name.token.error("Button.Name cannot be empty"));
                }
            }
            let attribute = element.take_property("", "onClick").ok_or_else(|| {
                element
                    .token
                    .error("Button.onClick requires a command. Use {Callback member}.")
            })?;
            let command = bindings.command(&attribute, "Button.onClick")?;
            Ok(Box::new(Self {
                label: label.value,
                #[cfg(feature = "headless-test")]
                name: name.map(|property| property.value),
                command,
                metrics: metrics.clone(),
                width: 0.,
                height: 0.,
                label_x: 0.,
                baseline: 0.,
                label_visible: false,
                pressed_inset: 0.,
                pressed_stroke: 0.,
                armed: false,
                pressed: false,
            }))
        });
    }

    fn contains(&self, x: f32, y: f32) -> bool {
        x >= 0. && y >= 0. && x < self.width && y < self.height
    }
}

impl Component for Button {
    fn measure(&self, _: Size<f32>, scale: ScaleScope) -> Size<f32> {
        Size::new_units(self.metrics.advance(&self.label, scale) + 32., 44.)
    }
    fn arrange(&mut self, given: Size<f32>, scale: ScaleScope) -> Size<f32> {
        let width_px: f32 = scale.to_pixels_horizontal(given.width);
        let height_px: f32 = scale.to_pixels_vertical(given.height);
        self.width = scale.to_units_horizontal(Length::Pixels(width_px));
        self.height = scale.to_units_vertical(Length::Pixels(height_px));
        let label_width = self.metrics.advance(&self.label, scale);
        self.label_visible = label_width <= self.width && LABEL_LINE_HEIGHT <= self.height;
        self.label_x = ((self.width - label_width) / 2.).max(0.);
        self.baseline = (self.height - LABEL_LINE_HEIGHT) / 2. + self.metrics.baseline(scale);
        self.pressed_stroke = 1_f32.min(self.width.min(self.height).max(0.));
        self.pressed_inset =
            4_f32.min(((self.width.min(self.height) - self.pressed_stroke) / 2.).max(0.));
        if self.width <= 0. || self.height <= 0. {
            self.pointer(PointerEvent::Cancel);
        }
        given
    }
    fn pointer(&mut self, event: PointerEvent) -> bool {
        let before = self.pressed;
        match event {
            PointerEvent::PrimaryDown(x, y) => {
                self.armed = self.contains(x, y);
                self.pressed = self.armed;
            }
            PointerEvent::Move(x, y) => self.pressed = self.armed && self.contains(x, y),
            PointerEvent::Leave => self.pressed = false,
            PointerEvent::PrimaryUp(x, y) => {
                let activate = self.armed && self.contains(x, y);
                self.armed = false;
                self.pressed = false;
                if activate {
                    self.command.invoke()
                }
            }
            PointerEvent::Cancel => {
                self.armed = false;
                self.pressed = false;
            }
        }
        before != self.pressed
    }
    fn render(&self, renderer: &mut dyn Renderer, scale: ScaleScope) {
        if self.width <= 0. || self.height <= 0. {
            return;
        }
        #[cfg(feature = "headless-test")]
        if let Some(name) = self.name.as_deref() {
            renderer.record_named_bounds(name, 0.0, 0.0, self.width, self.height);
        }
        let mut fill = |x, y, w, h, color| {
            renderer.draw_rectangle(
                scale,
                Length::Units(x),
                Length::Units(y),
                Length::Units(w),
                Length::Units(h),
                color,
            )
        };
        fill(
            0.,
            0.,
            self.width,
            self.height,
            Color::from_rgb(0x26, 0x3b, 0x50),
        );
        if self.pressed {
            let inset = self.pressed_inset;
            let stroke = self.pressed_stroke;
            let horizontal_width = self.width - inset * 2.;
            if horizontal_width > 0. && stroke > 0. {
                fill(inset, inset, horizontal_width, stroke, Color::WHITE);
                fill(
                    inset,
                    self.height - inset - stroke,
                    horizontal_width,
                    stroke,
                    Color::WHITE,
                );
            }
            let vertical_height = self.height - (inset + stroke) * 2.;
            if vertical_height > 0. && stroke > 0. {
                fill(inset, inset + stroke, stroke, vertical_height, Color::WHITE);
                fill(
                    self.width - inset - stroke,
                    inset + stroke,
                    stroke,
                    vertical_height,
                    Color::WHITE,
                );
            }
        }
        if self.label_visible {
            renderer.draw_text(
                scale,
                &self.label,
                self.label_x,
                self.baseline,
                Color::WHITE,
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Metrics;

    impl TextMetrics for Metrics {
        fn advance(&self, _: &str, _: ScaleScope) -> f32 {
            24.
        }

        fn baseline(&self, _: ScaleScope) -> f32 {
            12.
        }
    }

    #[derive(Debug)]
    struct Rectangle {
        x: f32,
        y: f32,
        width: f32,
        height: f32,
    }

    #[derive(Default)]
    struct RecordingRenderer {
        rectangles: Vec<Rectangle>,
        texts: Vec<String>,
    }

    impl Renderer for RecordingRenderer {
        fn draw_rectangle(
            &mut self,
            scale: ScaleScope,
            x: Length<f32>,
            y: Length<f32>,
            width: Length<f32>,
            height: Length<f32>,
            _: Color,
        ) {
            self.rectangles.push(Rectangle {
                x: scale.to_pixels_horizontal(x),
                y: scale.to_pixels_vertical(y),
                width: scale.to_pixels_horizontal(width),
                height: scale.to_pixels_vertical(height),
            });
        }

        fn draw_text(&mut self, _: ScaleScope, text: &str, _: f32, _: f32, _: Color) {
            self.texts.push(text.to_owned());
        }

        fn translate(&mut self, _: ScaleScope, _: Length<f32>, _: Length<f32>) {}
    }

    #[test]
    fn constrained_pressed_button_draws_only_inside_its_arranged_bounds() {
        let scale = ScaleScope::new(32, 32, 1., 1.);
        for (width, height) in [(1., 1.), (5., 5.), (9., 3.), (3., 9.), (9., 9.)] {
            let mut button = Button {
                label: "Increment".into(),
                #[cfg(feature = "headless-test")]
                name: None,
                command: Rc::new(|| {}),
                metrics: Rc::new(Metrics),
                width: 0.,
                height: 0.,
                label_x: 0.,
                baseline: 0.,
                label_visible: false,
                pressed_inset: 0.,
                pressed_stroke: 0.,
                armed: false,
                pressed: false,
            };
            button.arrange(Size::new_units(width, height), scale);
            assert!(button.pointer(PointerEvent::PrimaryDown(width / 2., height / 2.)));

            let mut renderer = RecordingRenderer::default();
            button.render(&mut renderer, scale);

            assert!(renderer.texts.is_empty());
            assert!(!renderer.rectangles.is_empty());
            for rectangle in renderer.rectangles {
                assert!(rectangle.x >= 0., "{:?}", rectangle);
                assert!(rectangle.y >= 0., "{:?}", rectangle);
                assert!(rectangle.width > 0., "{:?}", rectangle);
                assert!(rectangle.height > 0., "{:?}", rectangle);
                assert!(rectangle.x + rectangle.width <= width, "{:?}", rectangle);
                assert!(rectangle.y + rectangle.height <= height, "{:?}", rectangle);
            }
        }
    }
}
