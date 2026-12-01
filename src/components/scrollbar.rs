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
    fn measure(&self, available: Size<f32>, scale: ScaleScope) -> Size<f32> {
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
        let p_value = (self.value - self.min_value) / (self.max_value - self.min_value);
        let p_bar = f32::min(self.bar_value / (self.max_value - self.min_value), 1.0);
        self.size = match self.mode {
            Orientation::Horizontal => {
                self.render_thickness = f32::min(
                    scale.to_pixels_horizontal(self.thickness),
                    scale.to_pixels_horizontal(given.height),
                );
                let width: f32 = scale.to_pixels_horizontal(given.width);
                let bar_total: f32 = width - self.render_thickness - self.render_thickness;
                self.bar_length = bar_total * p_bar;
                self.bar_offset = (bar_total - self.bar_length) * p_value;
                Size::<f32> {
                    height: Length::Pixels(self.render_thickness),
                    width: given.width,
                }
            }
            Orientation::Vertical => {
                self.render_thickness = f32::min(
                    scale.to_pixels_vertical(self.thickness),
                    scale.to_pixels_vertical(given.width),
                );
                let height: f32 = scale.to_pixels_vertical(given.height);
                let bar_total: f32 = height - self.render_thickness - self.render_thickness;
                self.bar_length = bar_total * p_bar;
                self.bar_offset = (bar_total - self.bar_length) * p_value;
                Size::<f32> {
                    height: given.height,
                    width: Length::Pixels(self.render_thickness),
                }
            }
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
        todo!()
    }

    fn can_set_text(&self) -> bool {
        todo!()
    }

    fn set_text(&mut self, text: String) -> Result<(), Box<dyn Error>> {
        todo!()
    }

    fn can_add_child(&self) -> bool {
        todo!()
    }

    fn add_child(&mut self, child: Box<dyn DeclarativeComponent>) -> Result<(), Box<dyn Error>> {
        todo!()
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
                let y = Length::Pixels(bar_offset);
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
