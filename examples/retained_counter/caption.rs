use super::{logical_size, Component, Length, Renderer, ScaleScope, Size};
use slate_ui::components::LABEL_LINE_HEIGHT;

pub(super) struct Caption {
    words: Vec<Box<dyn Component>>,
    origins: Vec<(usize, f32)>,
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
        let mut visible = height >= LABEL_LINE_HEIGHT && width > 0.0;
        for (index, word) in self.words.iter_mut().enumerate() {
            if !visible {
                word.arrange(Size::new_units(0.0, 0.0), scale);
                continue;
            }
            let desired = logical_size(word.measure(given, scale), scale).0;
            let origin = if used > 0.0 { used + 4.0 } else { 0.0 };
            let remaining = (width - origin).max(0.0);
            let actual = logical_size(
                word.arrange(Size::new_units(remaining, height), scale),
                scale,
            )
            .0;
            if remaining > 0.0 {
                self.origins.push((index, origin));
            }
            if actual > 0.0 {
                used = origin + actual;
            }
            visible = desired <= remaining;
        }
        for (_, origin) in &mut self.origins {
            *origin += (width - used) / 2.0;
        }
        Size::new_units(used, height.min(LABEL_LINE_HEIGHT))
    }

    fn render(&self, renderer: &mut dyn Renderer, scale: ScaleScope) {
        for &(index, x) in &self.origins {
            renderer.translate(scale, Length::Units(x), Length::Units(0.0));
            self.words[index].render(renderer, scale);
            renderer.translate(scale, Length::Units(-x), Length::Units(0.0));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{cell::RefCell, rc::Rc};

    struct Probe(Rc<RefCell<Vec<Size<f32>>>>);

    impl Component for Probe {
        fn measure(&self, _: Size<f32>, _: ScaleScope) -> Size<f32> {
            Size::new_units(20.0, LABEL_LINE_HEIGHT)
        }
        fn arrange(&mut self, given: Size<f32>, scale: ScaleScope) -> Size<f32> {
            self.0.borrow_mut().push(given);
            let (w, h) = logical_size(given, scale);
            Size::new_units(w.min(20.0), h.min(LABEL_LINE_HEIGHT))
        }
        fn render(&self, _: &mut dyn Renderer, _: ScaleScope) {}
    }

    #[test]
    fn hidden_children_receive_zero_bounds_on_every_arrange() {
        let calls = [Rc::new(RefCell::new(vec![])), Rc::new(RefCell::new(vec![]))];
        let mut caption = Caption::new(
            calls
                .iter()
                .map(|calls| Box::new(Probe(calls.clone())) as Box<dyn Component>)
                .collect(),
        );
        let scale = ScaleScope::new(80, 40, 1.0, 1.0);
        let zero = Size::new_units(0., 0.);
        for (width, height) in [(80., 20.), (10., 20.), (80., 20.), (80., 8.)] {
            caption.arrange(Size::new_units(width, height), scale);
        }
        assert!(caption.origins.is_empty());
        assert_eq!(
            *calls[0].borrow(),
            [
                Size::new_units(80., 20.),
                Size::new_units(10., 20.),
                Size::new_units(80., 20.),
                zero
            ]
        );
        assert_eq!(
            *calls[1].borrow(),
            [
                Size::new_units(56., 20.),
                zero,
                Size::new_units(56., 20.),
                zero
            ]
        );
    }
}
