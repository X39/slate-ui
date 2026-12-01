use super::{logical_size, Component, Length, Renderer, ScaleScope, Size};
use slate_ui::components::LABEL_LINE_HEIGHT;

pub(super) struct Caption {
    words: Vec<Box<dyn Component>>,
    origins: Vec<f32>,
}

impl Caption {
    pub(super) fn new(words: Vec<Box<dyn Component>>) -> Self {
        Self {
            words,
            origins: Vec::new(),
        }
    }
}

impl Component for Caption {
    fn measure(&self, available: Size<f32>, scale: ScaleScope) -> Size<f32> {
        let mut width = 0.0;
        for word in &self.words {
            let advance = logical_size(word.measure(available, scale), scale).0;
            if advance > 0.0 {
                if width > 0.0 {
                    width += 4.0;
                }
                width += advance;
            }
        }
        Size::new_units(width, LABEL_LINE_HEIGHT)
    }

    fn arrange(&mut self, given: Size<f32>, scale: ScaleScope) -> Size<f32> {
        self.origins.clear();
        let (width, height) = logical_size(given, scale);
        let mut used = 0.0;
        if height >= LABEL_LINE_HEIGHT {
            for word in &mut self.words {
                let desired = logical_size(word.measure(given, scale), scale).0;
                let origin = if used > 0.0 { used + 4.0 } else { 0.0 };
                let remaining = (width - origin).max(0.0);
                let actual = logical_size(
                    word.arrange(Size::new_units(remaining, height), scale),
                    scale,
                )
                .0;
                self.origins.push(origin);
                if actual > 0.0 {
                    used = origin + actual;
                }
                if desired > remaining {
                    break;
                }
            }
        }
        for origin in &mut self.origins {
            *origin += (width - used) / 2.0;
        }
        Size::new_units(used, height.min(LABEL_LINE_HEIGHT))
    }

    fn render(&self, renderer: &mut dyn Renderer, scale: ScaleScope) {
        for (word, &x) in self.words.iter().zip(&self.origins) {
            renderer.translate(scale, Length::Units(x), Length::Units(0.0));
            word.render(renderer, scale);
            renderer.translate(scale, Length::Units(-x), Length::Units(0.0));
        }
    }
}
