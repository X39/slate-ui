use crate::abstraction::{Component, RenderSurface};
use crate::components;
use crate::data::{Length, ScaleScope, Size};
use crate::sxml::parser::SlateContext;
use winit::window::WindowId;

pub struct AppWindow {
    pub(crate) id: Option<WindowId>,
    pub(crate) generation: usize,
    pub(crate) render_surface: Option<Box<dyn RenderSurface>>,
    pub window_width_px: usize,
    pub window_height_px: usize,
    pub horizontal_pixels_per_cm: f32,
    pub vertical_pixels_per_cm: f32,
}

impl AppWindow {
    pub fn set_pixels_per_cm(&mut self, horizontal: f32, vertical: f32) {
        self.horizontal_pixels_per_cm = horizontal;
        self.vertical_pixels_per_cm = vertical;
    }

    pub fn set_window_pixels(&mut self, width: usize, height: usize) {
        self.window_width_px = width;
        self.window_height_px = height;
    }
}

impl AppWindow {
    pub fn set_window_content<T>(&mut self, context: &mut SlateContext) {
        todo!("Somehow set the window content in relation with the window xml components. Possibly, add a 'Render Surface' method to the content (creating a Content trait first), which will render the actual components'")
    }
    pub(crate) fn new(
        id: Option<WindowId>,
        render_surface: Option<Box<dyn RenderSurface>>,
        generation: usize,
    ) -> AppWindow {
        AppWindow {
            id,
            render_surface,
            generation,
            window_height_px: 0,
            window_width_px: 0,
            horizontal_pixels_per_cm: 96f32,
            vertical_pixels_per_cm: 96f32,
        }
    }

    pub fn scale_scope(&self) -> ScaleScope {
        ScaleScope::new(
            self.window_height_px,
            self.window_width_px,
            self.horizontal_pixels_per_cm,
            self.vertical_pixels_per_cm,
        )
    }

    pub fn window_size_in_pixels(&self) -> Size<usize> {
        Size::new_pixels(self.window_width_px, self.window_width_px)
    }
    pub fn window_size_in_units(&self) -> Size<f32> {
        let scale_scope = self.scale_scope();
        let width = Length::Pixels(self.window_width_px as f32);
        let height = Length::Pixels(self.window_height_px as f32);
        Size::new_units(
            scale_scope.to_units_horizontal(width),
            scale_scope.to_units_vertical(height),
        )
    }

    pub fn render(&mut self) {
        let scale_scope = self.scale_scope();
        let window_size = self.window_size_in_units();
        let render_surface = self.render_surface.as_mut().unwrap();
        render_surface.start_rendering();

        render_surface.translate(scale_scope, Length::Pixels(0f32), Length::Pixels(3f32));
        let mut scroll_bar = components::ScrollBar::new();
        scroll_bar.max_value = 100f32;
        scroll_bar.value = 0f32;
        scroll_bar.bar_value = 40f32;
        scroll_bar.thickness = Length::Pixels(14f32);
        scroll_bar.measure(window_size, scale_scope);
        scroll_bar.arrange(window_size, scale_scope);
        scroll_bar.render(render_surface.renderer(), scale_scope);
        render_surface.translate(scale_scope, Length::Pixels(0f32), Length::Pixels(17f32));

        render_surface.translate(scale_scope, Length::Pixels(0f32), Length::Pixels(3f32));
        let mut scroll_bar = components::ScrollBar::new();
        scroll_bar.max_value = 100f32;
        scroll_bar.value = 25f32;
        scroll_bar.bar_value = 40f32;
        scroll_bar.thickness = Length::Pixels(14f32);
        scroll_bar.measure(window_size, scale_scope);
        scroll_bar.arrange(window_size, scale_scope);
        scroll_bar.render(render_surface.renderer(), scale_scope);
        render_surface.translate(scale_scope, Length::Pixels(0f32), Length::Pixels(17f32));

        render_surface.translate(scale_scope, Length::Pixels(0f32), Length::Pixels(3f32));
        let mut scroll_bar = components::ScrollBar::new();
        scroll_bar.max_value = 100f32;
        scroll_bar.value = 50f32;
        scroll_bar.bar_value = 40f32;
        scroll_bar.thickness = Length::Pixels(14f32);
        scroll_bar.measure(window_size, scale_scope);
        scroll_bar.arrange(window_size, scale_scope);
        scroll_bar.render(render_surface.renderer(), scale_scope);
        render_surface.translate(scale_scope, Length::Pixels(0f32), Length::Pixels(17f32));

        render_surface.translate(scale_scope, Length::Pixels(0f32), Length::Pixels(3f32));
        let mut scroll_bar = components::ScrollBar::new();
        scroll_bar.max_value = 100f32;
        scroll_bar.value = 75f32;
        scroll_bar.bar_value = 40f32;
        scroll_bar.thickness = Length::Pixels(14f32);
        scroll_bar.measure(window_size, scale_scope);
        scroll_bar.arrange(window_size, scale_scope);
        scroll_bar.render(render_surface.renderer(), scale_scope);
        render_surface.translate(scale_scope, Length::Pixels(0f32), Length::Pixels(17f32));

        render_surface.finish_rendering();
    }
}
