use crate::abstraction::{Component, RenderSurface};
use crate::window::AppWindow;
use std::error::Error;
use std::fmt::{Display, Formatter};
use winit::application::ApplicationHandler;
use winit::error::EventLoopError;
use winit::event::{StartCause, WindowEvent};
use winit::event_loop::{ActiveEventLoop, EventLoop};
use winit::window::WindowId;

type EventLoopAttributes = ();
type SurfaceFactory = dyn Fn(&ActiveEventLoop) -> Result<Box<dyn RenderSurface>, Box<dyn Error>>;
type ResumedCallback = dyn Fn(&mut App, &ActiveEventLoop) -> Result<(), Box<dyn Error>>;

#[derive(Debug)]
pub enum AppError {
    EventLoop(EventLoopError),
    SurfaceCreation(Box<dyn Error>),
    InvalidWindowHandle,
    WindowLimit,
}

impl Display for AppError {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::EventLoop(error) => write!(f, "winit event loop failed: {error}"),
            Self::SurfaceCreation(error) => write!(f, "render surface creation failed: {error}"),
            Self::InvalidWindowHandle => write!(f, "window handle is no longer valid"),
            Self::WindowLimit => write!(f, "window registry reached its capacity"),
        }
    }
}

impl Error for AppError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::EventLoop(error) => Some(error),
            Self::SurfaceCreation(error) => Some(error.as_ref()),
            _ => None,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct WindowHandle {
    index: usize,
    generation: usize,
}

pub struct AppBuilder {
    resumed: Option<Box<ResumedCallback>>,
}

impl Default for AppBuilder {
    fn default() -> Self {
        Self::new()
    }
}

impl AppBuilder {
    pub fn new() -> Self {
        Self { resumed: None }
    }

    pub fn on_resumed<F>(mut self, callback: F) -> Self
    where
        F: Fn(&mut App, &ActiveEventLoop) -> Result<(), Box<dyn Error>> + 'static,
    {
        self.resumed = Some(Box::new(callback));
        self
    }

    pub fn run<F>(mut self, surface_factory: F) -> Result<App, Box<dyn Error>>
    where
        F: Fn(&ActiveEventLoop) -> Result<Box<dyn RenderSurface>, Box<dyn Error>> + 'static,
    {
        let event_loop = EventLoop::<EventLoopAttributes>::with_user_event()
            .build()
            .map_err(|error| Box::new(AppError::EventLoop(error)) as Box<dyn Error>)?;
        let mut app = App::new(surface_factory);
        app.resumed = self.resumed.take();
        event_loop
            .run_app(&mut app)
            .map_err(|error| Box::new(AppError::EventLoop(error)) as Box<dyn Error>)?;
        if let Some(error) = app.last_error.take() {
            Err(error)
        } else {
            Ok(app)
        }
    }
}

pub struct App {
    resumed: Option<Box<ResumedCallback>>,
    windows: Vec<AppWindow>,
    last_error: Option<Box<dyn Error>>,
    surface_factory: Box<SurfaceFactory>,
}

impl App {
    fn new<F>(surface_factory: F) -> Self
    where
        F: Fn(&ActiveEventLoop) -> Result<Box<dyn RenderSurface>, Box<dyn Error>> + 'static,
    {
        Self {
            resumed: None,
            windows: Vec::new(),
            last_error: None,
            surface_factory: Box::new(surface_factory),
        }
    }

    pub fn create_window(
        &mut self,
        event_loop: &ActiveEventLoop,
    ) -> Result<WindowHandle, AppError> {
        let surface = (self.surface_factory)(event_loop).map_err(AppError::SurfaceCreation)?;
        let native_id = surface.window_id();

        if let Some((index, vacant)) = self
            .windows
            .iter_mut()
            .enumerate()
            .find(|(_, window)| window.id.is_none())
        {
            let generation = vacant.generation.saturating_add(1);
            *vacant = AppWindow::new(Some(native_id), Some(surface), generation);
            return Ok(WindowHandle { index, generation });
        }

        if self.windows.len() == isize::MAX as usize {
            return Err(AppError::WindowLimit);
        }
        let index = self.windows.len();
        self.windows
            .push(AppWindow::new(Some(native_id), Some(surface), 1));
        Ok(WindowHandle {
            index,
            generation: 1,
        })
    }

    pub fn mount(
        &mut self,
        handle: WindowHandle,
        root: Box<dyn Component>,
    ) -> Result<(), AppError> {
        let window = self
            .windows
            .get_mut(handle.index)
            .filter(|window| window.id.is_some() && window.generation == handle.generation)
            .ok_or(AppError::InvalidWindowHandle)?;
        window.mount(root);
        Ok(())
    }

    fn find_window_index(&self, native_id: WindowId) -> Option<usize> {
        self.windows
            .iter()
            .position(|window| window.id == Some(native_id))
    }

    fn fail(&mut self, event_loop: &ActiveEventLoop, error: Box<dyn Error>) {
        self.last_error = Some(error);
        event_loop.exit();
    }

    fn active_window_count(&self) -> usize {
        self.windows
            .iter()
            .filter(|window| window.id.is_some())
            .count()
    }
}

impl ApplicationHandler<EventLoopAttributes> for App {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        if let Some(callback) = self.resumed.take() {
            if let Err(error) = callback(self, event_loop) {
                self.fail(event_loop, error);
            }
        }
    }

    fn new_events(&mut self, _event_loop: &ActiveEventLoop, _cause: StartCause) {}

    fn window_event(
        &mut self,
        event_loop: &ActiveEventLoop,
        window_id: WindowId,
        event: WindowEvent,
    ) {
        let Some(index) = self.find_window_index(window_id) else {
            return;
        };
        match event {
            WindowEvent::Resized(size) => {
                if let Err(error) = self.windows[index].resize(size.width, size.height) {
                    self.fail(event_loop, error);
                }
            }
            WindowEvent::RedrawRequested => {
                if let Err(error) = self.windows[index].redraw() {
                    self.fail(event_loop, error);
                }
            }
            WindowEvent::CloseRequested => {
                self.windows[index].render_surface = None;
            }
            WindowEvent::Destroyed => {
                self.windows[index].id = None;
                if self.active_window_count() == 0 {
                    event_loop.exit();
                }
            }
            _ => {}
        }
    }

    fn about_to_wait(&mut self, _event_loop: &ActiveEventLoop) {}
}
