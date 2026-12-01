use crate::abstraction::{RenderSurface, Renderer};
use crate::color::Color;
use crate::data::Orientation::{Horizontal, Vertical};
use crate::data::{Length, ScaleScope};
use glutin::config::{Config, ConfigTemplateBuilder, GlConfig};
use glutin::context::{
    ContextApi, ContextAttributesBuilder, NotCurrentGlContext, PossiblyCurrentContext,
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
use std::ffi::CString;
use std::fmt::Formatter;
use std::num::NonZeroU32;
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
    FailedToCreateInterface,
    FailedToCreateDirectContext,
    InvalidFramebufferBinding,
    InvalidDrawableSize,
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
            Errors::FailedToCreateInterface => write!(f, "Failed to create interface"),
            Errors::FailedToCreateDirectContext => write!(f, "Failed to create Skia GL context"),
            Errors::InvalidFramebufferBinding => write!(f, "Invalid framebuffer binding"),
            Errors::InvalidDrawableSize => write!(f, "Invalid drawable size"),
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
}

struct Drawable {
    surface: Surface,
    gr_context: skia_safe::gpu::DirectContext,
    gl_context: PossiblyCurrentContext,
    gl_surface: glutin::surface::Surface<WindowSurface>,
    framebuffer_info: FramebufferInfo,
}

fn drawable_extent(width: u32, height: u32) -> Option<(NonZeroU32, NonZeroU32)> {
    Some((NonZeroU32::new(width)?, NonZeroU32::new(height)?))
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
        if let Some(drawable) = &mut self.drawable {
            drawable.surface.canvas().draw_rect(&rect, &paint);
        }
    }
    fn translate(&mut self, scale: ScaleScope, x: Length<f32>, y: Length<f32>) {
        let x = scale.to_pixels(x, Horizontal);
        let y = scale.to_pixels(y, Vertical);
        let rect = sb::Vector::new(x, y);
        if let Some(drawable) = &mut self.drawable {
            drawable.surface.canvas().translate(rect);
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
        let Some((width, height)) = drawable_extent(width, height) else {
            return Ok(());
        };
        match &mut self.drawable {
            Some(drawable) => {
                drawable
                    .gl_surface
                    .resize(&drawable.gl_context, width, height);
                drawable.surface = wrap_surface(
                    &mut drawable.gr_context,
                    &self.config,
                    drawable.framebuffer_info,
                    width,
                    height,
                )?;
            }
            None => {
                self.drawable = Some(Drawable::new(&self.window, &self.config, width, height)?);
            }
        }
        Ok(())
    }

    fn start_rendering(&mut self) {
        if let Some(drawable) = &mut self.drawable {
            let canvas = drawable.surface.canvas();
            canvas.reset_matrix();
            canvas.clear(WHITE);
        }
    }

    fn renderer(&mut self) -> &mut dyn Renderer {
        self
    }

    fn finish_rendering(&mut self) -> Result<(), Box<dyn Error>> {
        if let Some(drawable) = &mut self.drawable {
            drawable.gr_context.flush_and_submit();
            drawable.gl_surface.swap_buffers(&drawable.gl_context)?;
        }
        Ok(())
    }
}

impl Drawable {
    fn new(
        window: &Window,
        gl_config: &Config,
        width: NonZeroU32,
        height: NonZeroU32,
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
            width,
            height,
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
        gl::load_with(|symbol| {
            CString::new(symbol)
                .map(|symbol| gl_config.display().get_proc_address(symbol.as_c_str()))
                .unwrap_or(std::ptr::null())
        });
        let interface = match sb::gpu::gl::Interface::new_load_with_cstr(|s| {
            gl_config.display().get_proc_address(s)
        }) {
            None => return Err(Box::new(Errors::FailedToCreateInterface)),
            Some(d) => d,
        };
        let mut gr_context = match sb::gpu::direct_contexts::make_gl(interface, None) {
            None => return Err(Box::new(Errors::FailedToCreateDirectContext)),
            Some(d) => d,
        };

        let fb_info = {
            let mut fboid: ::gl::types::GLint = 0;
            unsafe { ::gl::GetIntegerv(::gl::FRAMEBUFFER_BINDING, &mut fboid) };

            let fboid = fboid
                .try_into()
                .map_err(|_| Box::new(Errors::InvalidFramebufferBinding) as Box<dyn Error>)?;
            FramebufferInfo {
                fboid,
                format: skia_safe::gpu::gl::Format::RGBA8.into(),
                ..Default::default()
            }
        };
        let surface = wrap_surface(&mut gr_context, gl_config, fb_info, width, height)?;
        Ok(Self {
            surface,
            gl_surface,
            gr_context,
            gl_context,
            framebuffer_info: fb_info,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn zero_extent_defers_the_native_drawable() {
        for size in [(0, 0), (0, 320), (480, 0)] {
            assert!(drawable_extent(size.0, size.1).is_none());
        }
        let (width, height) = drawable_extent(321, 481).unwrap();
        assert_eq!((width.get(), height.get()), (321, 481));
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
    width: NonZeroU32,
    height: NonZeroU32,
) -> Result<Surface, Box<dyn Error>> {
    let width: i32 = width.get().try_into()?;
    let height: i32 = height.get().try_into()?;
    let target = backend_render_targets::make_gl(
        (width, height),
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
    pub fn canvas(&mut self) -> Option<&Canvas> {
        self.drawable
            .as_mut()
            .map(|drawable| drawable.surface.canvas())
    }
}
