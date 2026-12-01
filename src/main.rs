use slate_ui::abstraction::RenderSurface;
use slate_ui::application::AppBuilder;
use slate_ui::renderers::SkiaRenderer;
use slate_ui::{Color, Component, Length, Renderer, ScaleScope, Size};

#[derive(Default)]
struct BlankRoot {
    size: Size<f32>,
}

impl Component for BlankRoot {
    fn measure(&self, available: Size<f32>, _scale: ScaleScope) -> Size<f32> {
        available
    }

    fn arrange(&mut self, given: Size<f32>, _scale: ScaleScope) -> Size<f32> {
        self.size = given;
        given
    }

    fn render(&self, renderer: &mut dyn Renderer, scale: ScaleScope) {
        renderer.draw_rectangle(
            scale,
            Length::Units(0.0),
            Length::Units(0.0),
            self.size.width,
            self.size.height,
            Color::WHITE,
        );
    }
}

fn main() -> std::process::ExitCode {
    let result = AppBuilder::new()
        .on_resumed(|app, event_loop| {
            let handle = app.create_window(event_loop)?;
            app.mount(handle, Box::new(BlankRoot::default()))?;
            Ok(())
        })
        .run(|event_loop| {
            SkiaRenderer::create(event_loop).map(|surface| surface as Box<dyn RenderSurface>)
        });
    if let Err(error) = result {
        eprintln!("Slate UI failed: {error}");
        return std::process::ExitCode::FAILURE;
    }
    std::process::ExitCode::SUCCESS
}
