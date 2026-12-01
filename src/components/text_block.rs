use crate::sxml::parser::{SlateContext, SLATE_NAMESPACE};
use crate::{Color, Component, Renderer, ScaleScope, Size};
use std::rc::Rc;

pub const LABEL_SIZE: f32 = 14.0;
pub const LABEL_LINE_HEIGHT: f32 = LABEL_SIZE * 1.2;

/// Logical advances and baseline for the renderer's semibold label face.
pub trait TextMetrics {
    fn advance(&self, text: &str, scale: ScaleScope) -> f32;
    fn baseline(&self, scale: ScaleScope) -> f32;
}

pub struct TextBlock {
    text: String,
    metrics: Rc<dyn TextMetrics>,
    visible_end: usize,
    baseline: f32,
}

impl TextBlock {
    pub fn register(context: &mut SlateContext, metrics: Rc<dyn TextMetrics>) {
        context.register_factory(SLATE_NAMESPACE, "TextBlock", move |element| {
            let text = element
                .take_property("", "Text")
                .ok_or_else(|| element.token.error("expected a Text literal"))?
                .value;
            Ok(Box::new(Self {
                text,
                metrics: metrics.clone(),
                visible_end: 0,
                baseline: 0.0,
            }))
        });
    }
}

impl Component for TextBlock {
    fn measure(&self, _: Size<f32>, scale: ScaleScope) -> Size<f32> {
        Size::new_units(self.metrics.advance(&self.text, scale), LABEL_LINE_HEIGHT)
    }

    fn arrange(&mut self, given: Size<f32>, scale: ScaleScope) -> Size<f32> {
        let width: f32 = scale.to_units_horizontal(given.width);
        let height: f32 = scale.to_units_vertical(given.height);
        self.visible_end = 0;
        self.baseline = self.metrics.baseline(scale);
        if height >= LABEL_LINE_HEIGHT && width > 0.0 {
            for end in std::iter::once(self.text.len())
                .chain(self.text.char_indices().rev().map(|(i, _)| i))
            {
                let advance = self.metrics.advance(&self.text[..end], scale);
                if advance <= width {
                    self.visible_end = end;
                    return Size::new_units(advance, LABEL_LINE_HEIGHT);
                }
            }
        }
        Size::new_units(0.0, 0.0)
    }

    fn render(&self, renderer: &mut dyn Renderer, scale: ScaleScope) {
        if self.visible_end > 0 {
            renderer.draw_text(
                scale,
                &self.text[..self.visible_end],
                0.0,
                self.baseline,
                Color::from_rgb(0x26, 0x3b, 0x50),
            );
        }
    }
}
