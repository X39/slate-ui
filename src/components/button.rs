use crate::components::{TextMetrics, LABEL_LINE_HEIGHT};
use crate::sxml::parser::{SlateContext, SLATE_NAMESPACE};
use crate::{Color, Command, Component, Length, PointerEvent, Renderer, ScaleScope, Size};
use std::rc::Rc;

pub struct Button {
    label: String,
    command: Command,
    metrics: Rc<dyn TextMetrics>,
    width: f32,
    height: f32,
    label_x: f32,
    baseline: f32,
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
            let attribute = element.take_property("", "onClick").ok_or_else(|| {
                element
                    .token
                    .error("Button.onClick requires a command. Use {Callback member}.")
            })?;
            let command = bindings.command(&attribute, "Button.onClick")?;
            Ok(Box::new(Self {
                label: label.value,
                command,
                metrics: metrics.clone(),
                width: 0.,
                height: 0.,
                label_x: 0.,
                baseline: 0.,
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
        self.label_x = (self.width - self.metrics.advance(&self.label, scale)) / 2.;
        self.baseline = (self.height - LABEL_LINE_HEIGHT) / 2. + self.metrics.baseline(scale);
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
            fill(4., 4., self.width - 8., 1., Color::WHITE);
            fill(4., self.height - 5., self.width - 8., 1., Color::WHITE);
            fill(4., 5., 1., self.height - 10., Color::WHITE);
            fill(self.width - 5., 5., 1., self.height - 10., Color::WHITE);
        }
        renderer.draw_text(
            scale,
            &self.label,
            self.label_x,
            self.baseline,
            Color::WHITE,
        );
    }
}
