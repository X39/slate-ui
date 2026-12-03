use crate::sxml::parser::{SlateContext, SLATE_NAMESPACE};
use crate::{Color, Component, Renderer, ScaleScope, Size};
use std::rc::Rc;

pub const LABEL_SIZE: f32 = 14.0;
pub const LABEL_LINE_HEIGHT: f32 = LABEL_SIZE * 1.2;

/// Logical advances and baseline for the renderer's semibold label face.
pub trait TextMetrics {
    /// Measures the complete prefix. Its advance must be nondecreasing as scalars
    /// are appended, including zero-advance marks.
    fn advance(&self, text: &str, scale: ScaleScope) -> f32;
    fn baseline(&self, scale: ScaleScope) -> f32;
}

pub struct TextBlock {
    text: String,
    property: Option<Rc<dyn crate::DisplayProperty>>,
    metrics: Rc<dyn TextMetrics>,
    foreground: Color,
    visible_end: usize,
    baseline: f32,
}

impl TextBlock {
    fn fitting_prefix(&self, width: f32, scale: ScaleScope) -> (usize, f32) {
        let full = self.metrics.advance(&self.text, scale);
        if full <= width || self.text.is_empty() {
            return (self.text.len(), full);
        }

        // Search byte positions but measure complete scalars. Equal advances can
        // span several scalar boundaries, so retain the rightmost fitting prefix.
        let mut low = 0;
        let mut high = self.text.len() - 1;
        let mut fit = (0, 0.0);
        while low < high {
            let middle = low + (high - low).div_ceil(2);
            let end = self.text.floor_char_boundary(middle);
            let advance = self.metrics.advance(&self.text[..end], scale);
            if advance <= width {
                low = middle;
                fit = (end, advance);
            } else {
                high = middle - 1;
            }
        }
        fit
    }

    pub fn register(context: &mut SlateContext, metrics: Rc<dyn TextMetrics>) {
        context.register_bound_factory(SLATE_NAMESPACE, "TextBlock", move |element, bindings| {
            let text = element
                .take_property("", "Text")
                .ok_or_else(|| element.token.error("expected Text"))?;
            let (text, property) = if text.value.trim() == "{TemplateBinding Text}" {
                (bindings.template_text(&text)?.to_owned(), None)
            } else if text.value.trim_start().starts_with('{') {
                let property = bindings.property(&text, "TextBlock.Text")?;
                (text.value, Some(property))
            } else {
                (text.value, None)
            };
            let foreground = element
                .take_property("", "Foreground")
                .map(super::border::parse_color)
                .transpose()?
                .unwrap_or(Color::from_rgb(0x26, 0x3b, 0x50));
            Ok(Box::new(Self {
                text,
                property,
                metrics: metrics.clone(),
                foreground,
                visible_end: 0,
                baseline: 0.0,
            }))
        });
    }
}

impl Component for TextBlock {
    fn measure(&self, _: Size<f32>, scale: ScaleScope) -> Size<f32> {
        Size::new_units(
            self.metrics.advance(
                self.property
                    .as_ref()
                    .map(|p| p.text())
                    .as_deref()
                    .unwrap_or(&self.text),
                scale,
            ),
            LABEL_LINE_HEIGHT,
        )
    }

    fn arrange(&mut self, given: Size<f32>, scale: ScaleScope) -> Size<f32> {
        let width: f32 = scale.to_units_horizontal(given.width);
        let height: f32 = scale.to_units_vertical(given.height);
        if let Some(property) = &self.property {
            self.text = property.text();
        }
        self.visible_end = 0;
        self.baseline = self.metrics.baseline(scale);
        if height >= LABEL_LINE_HEIGHT && width > 0.0 {
            if self.property.is_some() && self.metrics.advance(&self.text, scale) > width {
                self.text = "…".into();
                let advance = self.metrics.advance(&self.text, scale);
                if advance > width {
                    return Size::new_units(0., 0.);
                }
            }
            let (end, advance) = self.fitting_prefix(width, scale);
            self.visible_end = end;
            return Size::new_units(advance, LABEL_LINE_HEIGHT);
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
                self.foreground,
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::Cell;

    struct CountedMetrics(Cell<usize>);
    impl TextMetrics for CountedMetrics {
        fn advance(&self, text: &str, _: ScaleScope) -> f32 {
            self.0.set(self.0.get() + 1);
            // The acute mark has no advance and "fi" has a combined advance.
            let glyphs: f32 = text
                .chars()
                .map(|c| match c {
                    '\u{301}' => 0.,
                    '日' => 12.,
                    _ => 5.,
                })
                .sum();
            glyphs - text.matches("fi").count() as f32 * 2.
        }
        fn baseline(&self, _: ScaleScope) -> f32 {
            12.
        }
    }

    #[test]
    fn long_label_finds_the_longest_fitting_scalar_prefix_with_bounded_measurements() {
        let metrics = Rc::new(CountedMetrics(Cell::new(0)));
        let mut label = TextBlock {
            property: None,
            text: format!("fi日e\u{301}{}", "z".repeat(4096)),
            metrics: metrics.clone(),
            foreground: Color::BLACK,
            visible_end: 0,
            baseline: 0.,
        };
        let scale = ScaleScope::new(480, 320, 1., 1.);
        for (width, expected) in [
            (7., "f"),
            (8., "fi"),
            (19., "fi"),
            (20., "fi日"),
            (25., "fi日e\u{301}"),
        ] {
            metrics.0.set(0);
            label.arrange(Size::new_units(width, LABEL_LINE_HEIGHT), scale);
            assert_eq!(&label.text[..label.visible_end], expected);
            assert!(metrics.0.get() <= 16, "{} measurements", metrics.0.get());
        }
    }
}
