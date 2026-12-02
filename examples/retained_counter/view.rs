use super::caption::Caption;
use slate_ui::components::{Button, TextBlock, TextMetrics, LABEL_LINE_HEIGHT};
use slate_ui::sxml::parser::{SlateContext, SLATE_NAMESPACE};
use slate_ui::{Color, Component, Length, PointerEvent, Renderer, ScaleScope, Size};
use std::rc::Rc;
pub(super) fn logical_size(size: Size<f32>, scale: ScaleScope) -> (f32, f32) {
    (
        scale.to_units_horizontal(size.width),
        scale.to_units_vertical(size.height),
    )
}

fn pixel_aligned_origin(scale: ScaleScope, x: f32, y: f32) -> (f32, f32) {
    let px: f32 = scale.to_pixels_horizontal(Length::Units(x));
    let py: f32 = scale.to_pixels_vertical(Length::Units(y));
    (
        scale.to_units_horizontal(Length::Pixels(px)),
        scale.to_units_vertical(Length::Pixels(py)),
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
pub(super) struct Zero {
    #[cfg(test)]
    pub(super) measured: std::rc::Rc<std::cell::Cell<Option<Size<f32>>>>,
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
    button: Option<Box<dyn Component>>,
    button_x: f32,
    button_y: f32,
    width: f32,
    height: f32,
    zero_x: f32,
    zero_y: f32,
    zero: Box<dyn Component>,
    caption: Box<dyn Component>,
}

impl Component for Panel {
    fn pointer(&mut self, event: PointerEvent) -> bool {
        let local = event.relative_to(self.button_x, self.button_y);
        self.button.as_mut().is_some_and(|b| b.pointer(local))
    }
    fn measure(&self, available: Size<f32>, scale: ScaleScope) -> Size<f32> {
        let (width, height) = logical_size(available, scale);
        if let Some(button) = &self.button {
            button.measure(available, scale);
        }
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
        if let Some(button) = &mut self.button {
            let area = (self.width - 16.).max(0.);
            let width = area.min(144.);
            let button_top = self.height - 16. - 44.;
            let required = logical_size(button.measure(given, scale), scale).0;
            // The native Segoe face can exceed the preferred label area by a few
            // units. At full control width retain the complete label and center it.
            let fits_label = width >= required || (width == 144. && required <= width + 16.);
            let show_button = fits_label && button_top >= LABEL_LINE_HEIGHT + 16.;
            let caption_bottom = 16. + LABEL_LINE_HEIGHT;
            let show_caption = if show_button {
                button_top - caption_bottom >= LABEL_LINE_HEIGHT + 16.
            } else {
                (self.height - LABEL_LINE_HEIGHT) / 2. >= caption_bottom + 8.
            };
            let upper = if show_caption && show_button {
                caption_bottom
            } else {
                0.
            };
            let lower = if show_button { button_top } else { self.height };
            self.zero_y = (upper + lower - LABEL_LINE_HEIGHT) / 2.;
            let value_size = self.zero.arrange(
                Size::new_units(area, self.height.min(LABEL_LINE_HEIGHT)),
                scale,
            );
            self.zero_x = (self.width - logical_size(value_size, scale).0) / 2.;
            let caption_size = if show_caption {
                Size::new_units(area, LABEL_LINE_HEIGHT)
            } else {
                Size::new_units(0., 0.)
            };
            self.caption.arrange(caption_size, scale);
            (self.button_x, self.button_y) =
                pixel_aligned_origin(scale, (self.width - width) / 2., button_top);
            let button_size = if show_button {
                Size::new_units(width, 44.)
            } else {
                Size::new_units(0., 0.)
            };
            button.arrange(button_size, scale);
            return given;
        }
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

        if let Some(button) = &self.button {
            renderer.translate(
                scale,
                Length::Units(self.button_x),
                Length::Units(self.button_y),
            );
            button.render(renderer, scale);
            renderer.translate(
                scale,
                Length::Units(-self.button_x),
                Length::Units(-self.button_y),
            );
        }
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

#[cfg(test)]
#[derive(Clone, Copy, Default)]
pub(super) struct RootWork {
    pub builds: usize,
    pub measures: usize,
    pub arrangements: usize,
    pub draws: usize,
}

#[cfg(test)]
thread_local! { pub(super) static ROOT_WORK: std::cell::Cell<RootWork> = std::cell::Cell::new(RootWork::default()); }

#[cfg(test)]
fn count_work(update: impl FnOnce(&mut RootWork)) {
    let mut work = ROOT_WORK.get();
    update(&mut work);
    ROOT_WORK.set(work);
}

pub(super) struct CounterRoot {
    width: f32,
    height: f32,
    panel_x: f32,
    panel_y: f32,
    panel: Panel,
}

#[cfg(test)]
pub(super) const COUNTER_DOCUMENT: &str = include_str!("bound_counter.sxml");

#[cfg(any(test, feature = "skia-gl"))]
pub(super) const COMPILED_COUNTER: slate_ui::sxml::CompiledDocument =
    include!(concat!(env!("OUT_DIR"), "/retained_counter.rs"));
const APP_NAMESPACE: &str = "urn:slate-ui:counter";

impl CounterRoot {
    pub(super) fn new(caption: Box<dyn Component>, zero: Box<dyn Component>) -> Self {
        #[cfg(test)]
        count_work(|w| w.builds += 1);
        Self {
            width: 0.0,
            height: 0.0,
            panel_x: 0.0,
            panel_y: 0.0,
            panel: Panel {
                button: None,
                button_x: 0.,
                button_y: 0.,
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

pub(super) fn register_view(context: &mut SlateContext) {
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
        let button = match (zero.name.namespace.as_str(), zero.name.local.as_str()) {
            (APP_NAMESPACE, "Zero") => None,
            (SLATE_NAMESPACE, "TextBlock") => {
                let button = children
                    .next()
                    .ok_or_else(|| element.token.error("expected Button after value"))?;
                if button.name.namespace != SLATE_NAMESPACE || button.name.local != "Button" {
                    return Err(button.token.error("expected Button after value"));
                }
                Some(button.into_component())
            }
            _ => return Err(zero.token.error("expected a Zero or a value TextBlock")),
        };
        if let Some(extra) = children.next() {
            return Err(extra.token.error("unexpected child after counter content"));
        }
        let mut root = CounterRoot::new(caption.into_component(), zero.into_component());
        root.panel.button = button;
        Ok(Box::new(root))
    });
}

pub(super) fn counter_context(metrics: Rc<dyn TextMetrics>) -> SlateContext {
    let mut context = SlateContext::new();
    Button::register(&mut context, metrics.clone());
    TextBlock::register(&mut context, metrics);
    register_view(&mut context);
    context.register_factory(APP_NAMESPACE, "Zero", |_| Ok(Box::new(Zero::default())));
    context
}

impl Component for CounterRoot {
    fn pointer(&mut self, event: PointerEvent) -> bool {
        self.panel
            .pointer(event.relative_to(self.panel_x, self.panel_y))
    }
    fn measure(&self, available: Size<f32>, scale: ScaleScope) -> Size<f32> {
        #[cfg(test)]
        count_work(|w| w.measures += 1);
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
        #[cfg(test)]
        count_work(|w| w.arrangements += 1);
        (self.width, self.height) = logical_size(given, scale);
        let panel_width = f32::min(320.0, (self.width - 48.0).max(0.0));
        let panel_height = f32::min(160.0, (self.height - 48.0).max(0.0));
        (self.panel_x, self.panel_y) = pixel_aligned_origin(
            scale,
            (self.width - panel_width) / 2.,
            (self.height - panel_height) / 2.,
        );
        self.panel
            .arrange(Size::new_units(panel_width, panel_height), scale);
        given
    }

    fn render(&self, renderer: &mut dyn Renderer, scale: ScaleScope) {
        #[cfg(test)]
        count_work(|w| w.draws += 1);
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
