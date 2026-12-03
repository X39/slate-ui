use crate::abstraction::{Component, ContextRegisterable, DeclarativeComponent, Renderer, Visual};
use crate::color::Color;
use crate::data::{Length, Orientation, ScaleScope, Size};
use crate::sxml::parser::SlateContext;
use crate::visuals;
use std::error::Error;

pub struct ScrollBar {
    /// The orientation of the scroll bar.
    // #[property]
    pub mode: Orientation,
    /// The thickness of the scroll bar.
    // #[property]
    pub thickness: Length<f32>,
    /// The minimum value of the scroll bar
    // #[property]
    pub min_value: f32,
    /// The actual value of the scroll bar
    // #[property]
    pub value: f32,
    /// The maximum value of the scroll bar
    // #[property]
    pub max_value: f32,
    /// The value the bar represents.
    // #[property]
    pub bar_value: f32,

    render_thickness: f32,
    size: Size<f32>,
    bar_length: f32,
    bar_offset: f32,
}
impl ContextRegisterable for ScrollBar {
    fn register(context: &mut SlateContext) {
        context.register_component::<ScrollBar>("http://slate-ui.dev/schema", "ScrollBar");
    }
}
impl Component for ScrollBar {
    fn measure(&self, available: Size<f32>, _scale: ScaleScope) -> Size<f32> {
        match self.mode {
            Orientation::Horizontal => Size::<f32> {
                height: self.thickness,
                width: available.width,
            },
            Orientation::Vertical => Size::<f32> {
                height: available.height,
                width: self.thickness,
            },
        }
    }

    fn arrange(&mut self, given: Size<f32>, scale: ScaleScope) -> Size<f32> {
        let width: f32 = scale.to_pixels_horizontal(given.width);
        let height: f32 = scale.to_pixels_vertical(given.height);
        let (extent, cross_extent, requested): (f32, f32, f32) = match self.mode {
            Orientation::Horizontal => (width, height, scale.to_pixels_vertical(self.thickness)),
            Orientation::Vertical => (height, width, scale.to_pixels_horizontal(self.thickness)),
        };
        let extent = extent.max(0.0);
        self.render_thickness = requested
            .max(0.0)
            .min(cross_extent.max(0.0))
            .min(extent / 2.0);
        let track = extent - 2.0 * self.render_thickness;
        let range = f64::from(self.max_value) - f64::from(self.min_value);
        let fraction = |value: f64, fallback: f32| {
            if range.is_finite() && range > 0.0 && value.is_finite() {
                (value / range).clamp(0.0, 1.0) as f32
            } else {
                fallback
            }
        };
        self.bar_length = track * fraction(f64::from(self.bar_value), 1.0);
        let value = f64::from(self.value) - f64::from(self.min_value);
        self.bar_offset = (track - self.bar_length) * fraction(value, 0.0);
        self.size = match self.mode {
            Orientation::Horizontal => Size::new_pixels(extent, self.render_thickness),
            Orientation::Vertical => Size::new_pixels(self.render_thickness, extent),
        };
        self.size
    }

    fn render(&self, renderer: &mut dyn Renderer, scale: ScaleScope) {
        self.render_primitives(renderer, scale);
    }
}

impl DeclarativeComponent for ScrollBar {
    fn create_new_boxed() -> Box<dyn DeclarativeComponent>
    where
        Self: Sized,
    {
        Box::new(Self::new())
    }

    fn can_set_text(&self) -> bool {
        false
    }

    fn set_text(&mut self, _text: String) -> Result<(), Box<dyn Error>> {
        Err("ScrollBar does not accept text".into())
    }

    fn can_add_child(&self) -> bool {
        false
    }

    fn add_child(&mut self, _child: Box<dyn DeclarativeComponent>) -> Result<(), Box<dyn Error>> {
        Err("ScrollBar does not accept children".into())
    }
}

impl ScrollBar {
    fn render_primitives(&self, renderer: &mut dyn Renderer, scale: ScaleScope) {
        let thickness = self.render_thickness;
        let bar_length = self.bar_length;
        let bar_offset = self.bar_offset;
        match self.mode {
            Orientation::Horizontal => {
                let length: f32 = scale.to_pixels_horizontal(self.size.width);

                // Thumb Left
                let y = Length::Pixels(0f32);
                let x = Length::Pixels(0f32);
                let height = Length::Pixels(thickness);
                let width = Length::Pixels(thickness);
                visuals::Rectangle {
                    y,
                    x,
                    width,
                    height,
                    fill: Color::GRAY,
                }
                .draw(renderer, scale);

                // Thumb Right
                let y = Length::Pixels(0f32);
                let x = Length::Pixels(length - thickness);
                let height = Length::Pixels(thickness);
                let width = Length::Pixels(thickness);
                visuals::Rectangle {
                    y,
                    x,
                    width,
                    height,
                    fill: Color::GRAY,
                }
                .draw(renderer, scale);

                // Scroll Area
                let y = Length::Pixels(0f32);
                let x = Length::Pixels(thickness);
                let height = Length::Pixels(thickness);
                let width = Length::Pixels(length - thickness - thickness);
                visuals::Rectangle {
                    y,
                    x,
                    width,
                    height,
                    fill: Color::LIGHT_GRAY,
                }
                .draw(renderer, scale);

                // Scroll Bar
                let y = Length::Pixels(0f32);
                let x = Length::Pixels(bar_offset + thickness);
                let height = Length::Pixels(thickness);
                let width = Length::Pixels(bar_length);
                visuals::Rectangle {
                    y,
                    x,
                    width,
                    height,
                    fill: Color::DARK_GRAY,
                }
                .draw(renderer, scale);
            }
            Orientation::Vertical => {
                let length: f32 = scale.to_pixels_vertical(self.size.height);

                // Thumb Top
                let x = Length::Pixels(0f32);
                let y = Length::Pixels(0f32);
                let width = Length::Pixels(thickness);
                let height = Length::Pixels(thickness);
                visuals::Rectangle {
                    y,
                    x,
                    width,
                    height,
                    fill: Color::AQUA,
                }
                .draw(renderer, scale);

                // Thumb Bottom
                let x = Length::Pixels(0f32);
                let y = Length::Pixels(length - thickness);
                let width = Length::Pixels(thickness);
                let height = Length::Pixels(thickness);
                visuals::Rectangle {
                    y,
                    x,
                    width,
                    height,
                    fill: Color::BEIGE,
                }
                .draw(renderer, scale);

                // Scroll Area
                let x = Length::Pixels(0f32);
                let y = Length::Pixels(thickness);
                let width = Length::Pixels(thickness);
                let height = Length::Pixels(length - thickness - thickness);
                visuals::Rectangle {
                    y,
                    x,
                    width,
                    height,
                    fill: Color::GRAY,
                }
                .draw(renderer, scale);

                // Scroll Bar
                let x = Length::Pixels(0f32);
                let y = Length::Pixels(bar_offset + thickness);
                let width = Length::Pixels(thickness);
                let height = Length::Pixels(bar_length);
                visuals::Rectangle {
                    y,
                    x,
                    width,
                    height,
                    fill: Color::GOLD,
                }
                .draw(renderer, scale);
            }
        }
    }
}

impl ScrollBar {
    pub fn new() -> ScrollBar {
        ScrollBar {
            bar_offset: 0f32,
            bar_value: 0f32,
            max_value: 0f32,
            value: 0f32,
            bar_length: 0f32,
            size: Size::<f32>::default(),
            mode: Orientation::Horizontal,
            thickness: Length::Pixels(0f32),
            render_thickness: 0f32,
            min_value: 0f32,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn thumb_stays_inside_track_and_uses_cross_axis_thickness() {
        let scale = ScaleScope::new(200, 80, 1.0, 1.0);
        let mut bar = ScrollBar::new();
        bar.thickness = Length::Percentage(0.1);
        let bounds = Size::new_pixels(200.0, 80.0);
        bar.arrange(bounds, scale);
        assert_eq!(
            (bar.render_thickness, bar.bar_length, bar.bar_offset),
            (8.0, 184.0, 0.0)
        );

        bar.mode = Orientation::Vertical;
        bar.max_value = 10.0;
        bar.value = 20.0;
        bar.bar_value = 5.0;
        bar.arrange(bounds, scale);
        assert_eq!(
            (bar.render_thickness, bar.bar_length, bar.bar_offset),
            (20.0, 20.0, 20.0)
        );
        bar.arrange(Size::new_pixels(200.0, 2.0), scale);
        assert_eq!(
            (bar.render_thickness, bar.bar_length, bar.bar_offset),
            (1.0, 0.0, 0.0)
        );
    }
}
