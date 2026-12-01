use slate_ui::{Color, Component, Length, Renderer, ScaleScope, Size};

#[derive(Clone, Debug, PartialEq)]
struct DrawOp {
    x: f32,
    y: f32,
    width: f32,
    height: f32,
    color: Color,
}

#[derive(Default)]
struct RecordingRenderer {
    operations: Vec<DrawOp>,
}

impl Renderer for RecordingRenderer {
    fn draw_rectangle(
        &mut self,
        scale: ScaleScope,
        x: Length<f32>,
        y: Length<f32>,
        width: Length<f32>,
        height: Length<f32>,
        fill: Color,
    ) {
        self.operations.push(DrawOp {
            x: scale.to_units_horizontal(x),
            y: scale.to_units_vertical(y),
            width: scale.to_units_horizontal(width),
            height: scale.to_units_vertical(height),
            color: fill,
        });
    }

    fn translate(&mut self, _scale: ScaleScope, _x: Length<f32>, _y: Length<f32>) {}
}

struct CounterRoot;

impl Component for CounterRoot {
    fn measure(&self, available: Size<f32>, _scale: ScaleScope) -> Size<f32> {
        available
    }

    fn arrange(&mut self, given: Size<f32>, _scale: ScaleScope) -> Size<f32> {
        given
    }

    fn render(&self, _renderer: &mut dyn Renderer, _scale: ScaleScope) {}
}

fn main() {}

#[cfg(test)]
mod tests {
    use super::*;

    fn op(x: f32, y: f32, width: f32, height: f32, color: Color) -> DrawOp {
        DrawOp {
            x,
            y,
            width,
            height,
            color,
        }
    }

    #[test]
    fn recording_renderer_landscape_path() {
        let scale = ScaleScope::new(480, 320, 1.0, 1.0);
        let mut root = CounterRoot;
        let viewport = Size::new_units(480.0, 320.0);
        root.measure(viewport, scale);
        root.arrange(viewport, scale);
        let mut renderer = RecordingRenderer::default();
        root.render(&mut renderer, scale);

        let accent = Color::from_rgb(0x26, 0x3b, 0x50);
        assert_eq!(
            renderer.operations,
            vec![
                op(0.0, 0.0, 480.0, 320.0, Color::WHITE),
                op(80.0, 80.0, 320.0, 160.0, Color::LIGHT_GRAY),
                op(216.0, 128.0, 48.0, 8.0, accent),
                op(216.0, 136.0, 8.0, 48.0, accent),
                op(256.0, 136.0, 8.0, 48.0, accent),
                op(216.0, 184.0, 48.0, 8.0, accent),
                op(80.0, 80.0, 320.0, 4.0, accent),
                op(80.0, 84.0, 4.0, 152.0, accent),
                op(396.0, 84.0, 4.0, 152.0, accent),
                op(80.0, 236.0, 320.0, 4.0, accent),
            ]
        );
    }
}
