use crate::abstraction::{Renderer, Visual};
use crate::color::Color;
use crate::data::{Length, ScaleScope};

// #[visual]
pub struct Rectangle {
    pub x: Length<f32>,
    pub y: Length<f32>,
    pub width: Length<f32>,
    pub height: Length<f32>,
    pub fill: Color,
}

impl Visual for Rectangle {
    fn draw(&self, renderer: &mut dyn Renderer, scale_scope: ScaleScope) {
        renderer.draw_rectangle(scale_scope, self.x, self.y, self.width, self.height, self.fill);
    }
}