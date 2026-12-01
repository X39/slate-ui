use crate::abstraction::{RenderSurface, Renderer};
use crate::color::Color;
use crate::components::{TextMetrics, LABEL_LINE_HEIGHT, LABEL_SIZE};
use crate::data::Orientation::{Horizontal, Vertical};
use crate::data::{Length, ScaleScope};
use glutin::config::{Config, ConfigTemplateBuilder, GlConfig};
use glutin::context::{
    ContextApi, ContextAttributesBuilder, NotCurrentGlContext, PossiblyCurrentContext,
    PossiblyCurrentGlContext,
};
use glutin::display::{Display, DisplayApiPreference, GetGlDisplay, GlDisplay};
use glutin::surface::{GlSurface, SurfaceAttributesBuilder, WindowSurface};
use skia_safe as sb;
use skia_safe::colors::WHITE;
use skia_safe::gpu::ganesh::gl::backend_render_targets;
use skia_safe::gpu::gl::FramebufferInfo;
use skia_safe::gpu::SurfaceOrigin;
use skia_safe::{gpu, Canvas, ColorType, Surface};
use std::convert::TryInto;
use std::error::Error;
use std::ffi::CStr;
use std::fmt::Formatter;
use std::num::{NonZeroU32, TryFromIntError};
use winit::dpi::{LogicalSize, Size};
use winit::event_loop::ActiveEventLoop;
use winit::raw_window_handle::{HasDisplayHandle, HasWindowHandle};
use winit::window::{Window, WindowAttributes, WindowId};

#[derive(Debug)]
pub enum Errors {
    NoMatchingConfig,
    FailedToCreateContextUsingGlutinAndGles(Box<dyn Error>, Box<dyn Error>),
    FailedToCreateGlSurface(Box<dyn Error>),
    FailedToCreateGlContextForSurface(Box<dyn Error>),
    FailedToActivateContext(glutin::error::Error),
    FailedToCreateInterface,
    FailedToCreateDirectContext,
    InvalidFramebufferBinding(TryFromIntError),
    InvalidDrawableSize(TryFromIntError),
    FailedToWrapBackendTarget,
}
impl std::fmt::Display for Errors {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        match self {
            Errors::NoMatchingConfig => write!(f, "No matching OpenGL window configuration"),
            Errors::FailedToCreateContextUsingGlutinAndGles(glutin_err, gles_err) => write!(
                f,
                "Failed to create context with both glutin ({}) and gles ({})",
                glutin_err, gles_err
            ),
            Errors::FailedToCreateGlSurface(err) => {
                write!(f, "Failed to create gl surface ({})", err)
            }
            Errors::FailedToCreateGlContextForSurface(err) => {
                write!(f, "Failed to create gl context for surface ({})", err)
            }
            Errors::FailedToActivateContext(err) => {
                write!(
                    f,
                    "Failed to activate the window's OpenGL context ({})",
                    err
                )
            }
            Errors::FailedToCreateInterface => write!(f, "Failed to create interface"),
            Errors::FailedToCreateDirectContext => write!(f, "Failed to create Skia GL context"),
            Errors::InvalidFramebufferBinding(_) => write!(f, "Invalid framebuffer binding"),
            Errors::InvalidDrawableSize(_) => write!(f, "Drawable dimensions exceed Skia's limit"),
            Errors::FailedToWrapBackendTarget => write!(f, "Failed to wrap backend target"),
        }
    }
}
impl Error for Errors {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::FailedToCreateContextUsingGlutinAndGles(_, last_error)
            | Self::FailedToCreateGlSurface(last_error)
            | Self::FailedToCreateGlContextForSurface(last_error) => Some(last_error.as_ref()),
            Self::FailedToActivateContext(error) => Some(error),
            Self::InvalidFramebufferBinding(error) | Self::InvalidDrawableSize(error) => {
                Some(error)
            }
            _ => None,
        }
    }
}

fn select_config(configs: impl Iterator<Item = Config>) -> Result<Config, Errors> {
    // Prefer a transparent config, then the least multisampling for Skia.
    configs
        .min_by_key(|config| {
            (
                !config.supports_transparency().unwrap_or(false),
                config.num_samples(),
            )
        })
        .ok_or(Errors::NoMatchingConfig)
}

fn create_window_config(
    event_loop: &ActiveEventLoop,
    attributes: WindowAttributes,
) -> Result<(Window, Config), Box<dyn Error>> {
    let template = ConfigTemplateBuilder::new()
        .with_alpha_size(8)
        .with_transparency(true);

    // WGL needs a native window when it loads extensions and selects a pixel format.
    #[cfg(windows)]
    let window = event_loop.create_window(attributes)?;
    #[cfg(windows)]
    let handle = window.window_handle()?.as_raw();
    #[cfg(windows)]
    let template = template.compatible_with_native_window(handle);
    #[cfg(windows)]
    let preference = DisplayApiPreference::WglThenEgl(Some(handle));
    #[cfg(target_os = "macos")]
    let preference = DisplayApiPreference::Cgl;
    #[cfg(target_os = "android")]
    let preference = DisplayApiPreference::Egl;
    #[cfg(all(
        unix,
        not(any(target_os = "macos", target_os = "android", target_os = "ios"))
    ))]
    let preference =
        DisplayApiPreference::GlxThenEgl(Box::new(winit::platform::x11::register_xlib_error_hook));

    // The event loop owns the display handle, and on Windows the window stays
    // alive throughout config selection and all subsequent use of the surface.
    let display = unsafe { Display::new(event_loop.display_handle()?.as_raw(), preference)? };
    let config = select_config(unsafe { display.find_configs(template.build())? })?;
    #[cfg(not(windows))]
    let window = glutin_winit::finalize_window(event_loop, attributes, &config)?;
    Ok((window, config))
}
pub struct SkiaRenderer {
    // Drop the drawable and its config before the native window they refer to.
    drawable: Option<Drawable>,
    config: Config,
    window: Window,
    initial_size: (u32, u32),
    draw_error: Option<Errors>,
    label_face: Option<SkiaTextMetrics>,
}

struct Drawable {
    surface: Surface,
    gr_context: skia_safe::gpu::DirectContext,
    gl_context: PossiblyCurrentContext,
    gl_surface: glutin::surface::Surface<WindowSurface>,
    framebuffer_info: FramebufferInfo,
}

#[derive(Clone, Copy, Debug)]
struct DrawableExtent {
    width: NonZeroU32,
    height: NonZeroU32,
    skia_size: (i32, i32),
}

impl DrawableExtent {
    fn new(width: u32, height: u32) -> Result<Option<Self>, Errors> {
        let (Some(width), Some(height)) = (NonZeroU32::new(width), NonZeroU32::new(height)) else {
            return Ok(None);
        };
        // Validate both APIs' dimensions before mutating the native drawable.
        let skia_size = (
            width
                .get()
                .try_into()
                .map_err(Errors::InvalidDrawableSize)?,
            height
                .get()
                .try_into()
                .map_err(Errors::InvalidDrawableSize)?,
        );
        Ok(Some(Self {
            width,
            height,
            skia_size,
        }))
    }
}

#[derive(Clone)]
pub struct SkiaTextMetrics(sb::Typeface);

impl SkiaTextMetrics {
    pub fn system() -> Result<Self, Box<dyn Error>> {
        thread_local! {
            static FACE: Option<sb::Typeface> = {
                use sb::font_style::{Slant, Weight, Width};
                let manager = sb::FontMgr::new();
                let style = sb::FontStyle::new(Weight::SEMI_BOLD, Width::NORMAL, Slant::Upright);
                manager.match_family_style("Segoe UI", style)
                    .or_else(|| manager.match_family_style("sans-serif", style))
                    .or_else(|| manager.legacy_make_typeface(None, style))
            };
        }
        FACE.with(|face| {
            face.clone()
                .map(Self)
                .ok_or_else(|| "No system label font available".into())
        })
    }

    fn font(&self, scale: ScaleScope) -> sb::Font {
        let size: f32 = scale.to_pixels_vertical(Length::Units(LABEL_SIZE));
        sb::Font::from_typeface(self.0.clone(), size)
    }
}

impl TextMetrics for SkiaTextMetrics {
    fn advance(&self, text: &str, scale: ScaleScope) -> f32 {
        scale.to_units_horizontal(Length::Pixels(self.font(scale).measure_str(text, None).0))
    }

    fn baseline(&self, scale: ScaleScope) -> f32 {
        let (_, metrics) = self.font(scale).metrics();
        let ascent: f32 = scale.to_units_vertical(Length::Pixels(metrics.ascent));
        let descent: f32 = scale.to_units_vertical(Length::Pixels(metrics.descent));
        (LABEL_LINE_HEIGHT - descent - ascent) / 2.0
    }
}

impl Renderer for SkiaRenderer {
    fn draw_rectangle(
        &mut self,
        scale: ScaleScope,
        x: Length<f32>,
        y: Length<f32>,
        width: Length<f32>,
        height: Length<f32>,
        fill: Color,
    ) {
        let x: f32 = scale.to_pixels(x, Horizontal);
        let y: f32 = scale.to_pixels(y, Vertical);
        let width: f32 = scale.to_pixels(width, Horizontal);
        let height: f32 = scale.to_pixels(height, Vertical);

        let rect = sb::Rect::new(x, y, width + x, height + y);
        let color = sb::Color4f::new(
            fill.red() as f32 / 255f32,
            fill.green() as f32 / 255f32,
            fill.blue() as f32 / 255f32,
            fill.alpha() as f32 / 255f32,
        );
        let paint = sb::Paint::new(&color, None);
        if let Some(canvas) = self.drawing_canvas() {
            canvas.draw_rect(&rect, &paint);
        }
    }
    fn draw_text(&mut self, scale: ScaleScope, text: &str, x: f32, baseline: f32, color: Color) {
        let Some(face) = &self.label_face else {
            return;
        };
        let font = face.font(scale);
        let x: f32 = scale.to_pixels_horizontal(Length::Units(x));
        let y: f32 = scale.to_pixels_vertical(Length::Units(baseline));
        let mut paint = sb::Paint::default();
        paint.set_anti_alias(true).set_color(sb::Color::from_argb(
            color.alpha(),
            color.red(),
            color.green(),
            color.blue(),
        ));
        if let Some(canvas) = self.drawing_canvas() {
            canvas.draw_str(text, (x, y), &font, &paint);
        }
    }

    fn translate(&mut self, scale: ScaleScope, x: Length<f32>, y: Length<f32>) {
        let x = scale.to_pixels(x, Horizontal);
        let y = scale.to_pixels(y, Vertical);
        let rect = sb::Vector::new(x, y);
        if let Some(canvas) = self.drawing_canvas() {
            canvas.translate(rect);
        }
    }
}

impl RenderSurface for SkiaRenderer {
    fn create(event_loop: &ActiveEventLoop) -> Result<Box<Self>, Box<dyn Error>> {
        let attributes = WindowAttributes::default()
            .with_title("Slate UI counter")
            .with_inner_size(Size::Logical(LogicalSize::<f64>::new(480f64, 320f64)));
        let (window, config) = create_window_config(event_loop, attributes)?;
        let size = window.inner_size();
        let mut renderer = Box::new(Self {
            drawable: None,
            config,
            window,
            initial_size: size.into(),
            draw_error: None,
            label_face: SkiaTextMetrics::system().ok(),
        });
        renderer.resize(size.width, size.height)?;
        Ok(renderer)
    }

    fn window_id(&self) -> WindowId {
        self.window.id()
    }

    fn drawable_size(&self) -> (u32, u32) {
        self.window.inner_size().into()
    }

    fn initial_drawable_size(&self) -> (u32, u32) {
        self.initial_size
    }

    fn scale_factor(&self) -> f32 {
        self.window.scale_factor() as f32
    }

    fn request_redraw(&self) {
        self.window.request_redraw();
    }

    fn resize(&mut self, width: u32, height: u32) -> Result<(), Box<dyn Error>> {
        let Some(size) = DrawableExtent::new(width, height)? else {
            return Ok(());
        };
        match &mut self.drawable {
            Some(drawable) => {
                drawable.activate()?;
                drawable
                    .gl_surface
                    .resize(&drawable.gl_context, size.width, size.height);
                drawable.surface = wrap_surface(
                    &mut drawable.gr_context,
                    &self.config,
                    drawable.framebuffer_info,
                    size.skia_size,
                )?;
            }
            None => {
                self.drawable = Some(Drawable::new(&self.window, &self.config, size)?);
            }
        }
        Ok(())
    }

    fn start_rendering(&mut self) -> Result<(), Box<dyn Error>> {
        if let Some(drawable) = &mut self.drawable {
            drawable.activate()?;
            let canvas = drawable.surface.canvas();
            canvas.reset_matrix();
            canvas.clear(WHITE);
        }
        Ok(())
    }

    fn renderer(&mut self) -> &mut dyn Renderer {
        self
    }

    fn finish_rendering(&mut self) -> Result<(), Box<dyn Error>> {
        if let Some(error) = self.draw_error.take() {
            return Err(Box::new(error));
        }
        if let Some(drawable) = &mut self.drawable {
            drawable.activate()?;
            drawable.gr_context.flush_and_submit();
            drawable.gl_surface.swap_buffers(&drawable.gl_context)?;
        }
        Ok(())
    }

    fn close(&mut self) -> Result<(), Box<dyn Error>> {
        if let Some(drawable) = self.drawable.take() {
            drawable.close()?;
        }
        Ok(())
    }
}

impl Drop for SkiaRenderer {
    fn drop(&mut self) {
        // Explicit close returns the error to the host. An implicit drop
        // still needs to release or abandon resources under the same rules.
        let _ = self.close();
    }
}

impl Drawable {
    fn activate(&self) -> Result<(), Errors> {
        // Each context belongs to a single window surface for its lifetime.
        if !self.gl_context.is_current() {
            self.gl_context
                .make_current(&self.gl_surface)
                .map_err(Errors::FailedToActivateContext)?;
        }
        Ok(())
    }

    fn close(mut self) -> Result<(), Box<dyn Error>> {
        if let Err(error) = self.activate() {
            // Skia must not delete GL objects in another window's context.
            self.gr_context.abandon();
            return Err(Box::new(error));
        }
        drop(self.surface);
        drop(self.gr_context);
        self.gl_context.make_not_current()?;
        Ok(())
    }

    fn new(
        window: &Window,
        gl_config: &Config,
        size: DrawableExtent,
    ) -> Result<Self, Box<dyn Error>> {
        let raw_window_handle = window.window_handle()?.as_raw();
        let context_attributes = ContextAttributesBuilder::new().build(Some(raw_window_handle));
        let fallback_context_attributes = ContextAttributesBuilder::new()
            .with_context_api(ContextApi::Gles(None))
            .build(Some(raw_window_handle));
        let not_current_gl_context = unsafe {
            match gl_config
                .display()
                .create_context(gl_config, &context_attributes)
            {
                Ok(d) => d,
                Err(glutin_err) => match gl_config
                    .display()
                    .create_context(gl_config, &fallback_context_attributes)
                {
                    Ok(d) => d,
                    Err(gles_error) => {
                        return Err(Box::new(Errors::FailedToCreateContextUsingGlutinAndGles(
                            Box::new(glutin_err),
                            Box::new(gles_error),
                        )))
                    }
                },
            }
        };
        let attrs = SurfaceAttributesBuilder::<WindowSurface>::new().build(
            raw_window_handle,
            size.width,
            size.height,
        );
        let gl_surface = unsafe {
            match gl_config.display().create_window_surface(gl_config, &attrs) {
                Ok(d) => d,
                Err(err) => return Err(Box::new(Errors::FailedToCreateGlSurface(Box::new(err)))),
            }
        };
        let gl_context = match not_current_gl_context.make_current(&gl_surface) {
            Ok(d) => d,
            Err(err) => {
                return Err(Box::new(Errors::FailedToCreateGlContextForSurface(
                    Box::new(err),
                )))
            }
        };
        let target = Self::create_skia_target(gl_config, size.skia_size);
        let (surface, gr_context, framebuffer_info) = match target {
            Ok(target) => target,
            Err(error) => {
                if let Err(cleanup) = gl_context.make_not_current() {
                    log::warn!(
                        "Failed to release GL context after Skia target creation failed: {cleanup}"
                    );
                }
                return Err(error);
            }
        };
        Ok(Self {
            surface,
            gr_context,
            gl_context,
            gl_surface,
            framebuffer_info,
        })
    }

    fn create_skia_target(
        gl_config: &Config,
        skia_size: (i32, i32),
    ) -> Result<(Surface, gpu::DirectContext, FramebufferInfo), Box<dyn Error>> {
        let display = gl_config.display();
        let interface =
            match sb::gpu::gl::Interface::new_load_with_cstr(|s| display.get_proc_address(s)) {
                None => return Err(Box::new(Errors::FailedToCreateInterface)),
                Some(d) => d,
            };
        let mut gr_context = match sb::gpu::direct_contexts::make_gl(interface, None) {
            None => return Err(Box::new(Errors::FailedToCreateDirectContext)),
            Some(d) => d,
        };

        let fb_info = {
            // Resolve this single query from the active display. A global GL
            // function table could belong to a different window or driver.
            let address = display.get_proc_address(CStr::from_bytes_with_nul(b"glGetIntegerv\0")?);
            if address.is_null() {
                return Err(Box::new(Errors::FailedToCreateInterface));
            }
            type GetInteger = unsafe extern "system" fn(gl::types::GLenum, *mut gl::types::GLint);
            let mut fboid = 0;
            unsafe {
                let get_integer: GetInteger = std::mem::transmute(address);
                get_integer(gl::FRAMEBUFFER_BINDING, &mut fboid);
            }

            let fboid = fboid
                .try_into()
                .map_err(Errors::InvalidFramebufferBinding)?;
            FramebufferInfo {
                fboid,
                format: skia_safe::gpu::gl::Format::RGBA8.into(),
                ..Default::default()
            }
        };
        let surface = wrap_surface(&mut gr_context, gl_config, fb_info, skia_size)?;
        Ok((surface, gr_context, fb_info))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn zero_extent_defers_the_native_drawable() {
        for size in [(0, 0), (0, 320), (480, 0), (u32::MAX, 0)] {
            assert!(DrawableExtent::new(size.0, size.1).unwrap().is_none());
        }
        let extent = DrawableExtent::new(321, 481).unwrap().unwrap();
        assert_eq!((extent.width.get(), extent.height.get()), (321, 481));
        assert_eq!(extent.skia_size, (321, 481));
    }

    #[test]
    fn oversized_drawable_preserves_the_conversion_cause() {
        let too_large = i32::MAX as u32 + 1;
        for (width, height) in [(too_large, 1), (1, too_large)] {
            let error = DrawableExtent::new(width, height).unwrap_err();
            assert!(matches!(error, Errors::InvalidDrawableSize(_)));
            assert!(error.source().unwrap().is::<TryFromIntError>());
        }
    }

    #[test]
    fn empty_config_selection_returns_creation_diagnostic() {
        let error = select_config(std::iter::empty()).unwrap_err();
        assert!(matches!(error, Errors::NoMatchingConfig));
        assert!(error.to_string().contains("No matching OpenGL"));
    }

    #[test]
    fn native_errors_expose_the_wrapped_backend_cause() {
        let cause = || Box::new(std::io::Error::other("driver failure")) as Box<dyn Error>;
        for error in [
            Errors::FailedToCreateGlSurface(cause()),
            Errors::FailedToCreateGlContextForSurface(cause()),
            Errors::FailedToCreateContextUsingGlutinAndGles(cause(), cause()),
        ] {
            assert!(error.source().unwrap().is::<std::io::Error>());
        }
    }
}

fn wrap_surface(
    context: &mut gpu::DirectContext,
    config: &Config,
    info: FramebufferInfo,
    size: (i32, i32),
) -> Result<Surface, Box<dyn Error>> {
    let target = backend_render_targets::make_gl(
        size,
        config.num_samples() as usize,
        config.stencil_size() as usize,
        info,
    );
    gpu::surfaces::wrap_backend_render_target(
        context,
        &target,
        SurfaceOrigin::BottomLeft,
        ColorType::RGBA8888,
        None,
        None,
    )
    .ok_or_else(|| Box::new(Errors::FailedToWrapBackendTarget) as Box<dyn Error>)
}

impl SkiaRenderer {
    /// Gets the active canvas, or no canvas before the first positive resize.
    /// Finish using it before activating another window on this thread.
    pub fn canvas(&mut self) -> Result<Option<&Canvas>, Errors> {
        let Some(drawable) = &mut self.drawable else {
            return Ok(None);
        };
        drawable.activate()?;
        Ok(Some(drawable.surface.canvas()))
    }

    fn drawing_canvas(&mut self) -> Option<&Canvas> {
        if self.draw_error.is_some() {
            return None;
        }
        let drawable = self.drawable.as_mut()?;
        if let Err(error) = drawable.activate() {
            // Renderer primitives are infallible. Propagate the first failure
            // at finish_rendering before this frame can be presented.
            self.draw_error = Some(error);
            return None;
        }
        Some(drawable.surface.canvas())
    }
}
