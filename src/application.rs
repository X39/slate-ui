use crate::abstraction::{Component, ContextRegisterable, RenderSurface, Renderer};
use crate::renderers::SkiaRenderer;
use crate::sxml::parser::SlateContext;
use crate::window::AppWindow;
use log::{error, info, log, warn};
use std::error::Error;
use std::fmt::{Display, Formatter};
use std::time::Instant;
use winit::application::ApplicationHandler;
use winit::error::{EventLoopError, OsError};
use winit::event::{DeviceEvent, DeviceId, StartCause, WindowEvent};
use winit::event_loop;
use winit::event_loop::{ActiveEventLoop, EventLoop, EventLoopBuilder};
use winit::window::{Window, WindowAttributes, WindowId};

#[derive(Debug)]
pub enum AppErrors {
    Error(Box<dyn Error>),
    WinitEventLoopError(EventLoopError),
    MaxWindowCountReached(usize),
    WindowEventIssuedButNoAssociatedWindowCouldBeFound,
    RenderSurfaceCreationFailed(Box<dyn Error>),
}

impl Display for AppErrors {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        match self {
            AppErrors::Error(err) => write!(f, "Error ({:?})", err),
            AppErrors::WinitEventLoopError(err) => write!(f, "Winit event loop error ({:?})", err),
            AppErrors::MaxWindowCountReached(err) => {
                write!(f, "Max window count reached ({})", err)
            }
            AppErrors::WindowEventIssuedButNoAssociatedWindowCouldBeFound => write!(
                f,
                "Window event issued but no associated window could be found"
            ),
            AppErrors::RenderSurfaceCreationFailed(err) => {
                write!(f, "Render surface creation failed ({})", *err)
            }
        }
    }
}

impl Error for AppErrors {}

#[derive(Debug)]
pub enum AppEvents {}

#[derive(Default)]
struct AppCallbacks {
    resume_time_reached: Option<Box<dyn Fn(&mut App, &ActiveEventLoop, Instant, Instant)>>,
    wait_cancelled: Option<Box<dyn Fn(&mut App, &ActiveEventLoop, Instant, Option<Instant>)>>,
    poll: Option<Box<dyn Fn(&mut App, &ActiveEventLoop)>>,
    init: Option<Box<dyn Fn(&mut App, &ActiveEventLoop)>>,
}
pub struct AppBuilder {
    callbacks: Option<AppCallbacks>,
    context: Option<SlateContext>,
}

type EventLoopAttributes = AppEvents;

impl AppBuilder {
    pub fn register<T>(mut self) -> AppBuilder
    where
        T: ContextRegisterable + Sized,
    {
        let mut context = self.context.take().unwrap();
        T::register(&mut context);
        self.context = Some(context);
        self
    }

    pub fn new() -> Self {
        AppBuilder {
            callbacks: Some(AppCallbacks::default()),
            context: Some(SlateContext::new()),
        }
    }
    pub fn run<
        F: Fn(&ActiveEventLoop) -> Result<Box<dyn RenderSurface>, Box<dyn Error>> + 'static,
    >(
        &mut self,
        f: F,
    ) -> Result<App, Box<dyn Error>> {
        let event_loop = match EventLoop::<EventLoopAttributes>::with_user_event().build() {
            Ok(d) => d,
            Err(e) => return Err(Box::new(AppErrors::WinitEventLoopError(e))),
        };
        let mut app = App::new(f);
        app.callbacks = self.callbacks.take().unwrap_or(AppCallbacks::default());
        app.context = self.context.take().unwrap();
        match event_loop.run_app(&mut app) {
            Ok(_) => match app.last_error {
                None => Ok(app),
                Some(e) => Err(e),
            },
            Err(e) => Err(Box::new(AppErrors::WinitEventLoopError(e))),
        }
    }

    /// # From the docs
    /// Sent if the time specified by [`ControlFlow::WaitUntil`] has been reached. Contains the
    /// moment the timeout was requested and the requested resume time. The actual resume time is
    /// guaranteed to be equal to or after the requested resume time.
    ///
    /// [`ControlFlow::WaitUntil`]: crate::event_loop::ControlFlow::WaitUntil
    pub fn on_resume_time_reached(
        mut self,
        callback: Box<dyn Fn(&mut App, &ActiveEventLoop, Instant, Instant)>,
    ) -> AppBuilder {
        if let Some(callbacks) = &mut self.callbacks {
            callbacks.resume_time_reached = Some(callback);
        }
        self
    }

    /// # From the docs
    /// Sent if the OS has new events to send to the window, after a wait was requested. Contains
    /// the moment the wait was requested and the resume time, if requested.
    pub fn on_wait_cancelled(
        mut self,
        callback: Box<dyn Fn(&mut App, &ActiveEventLoop, Instant, Option<Instant>)>,
    ) -> AppBuilder {
        if let Some(callbacks) = &mut self.callbacks {
            callbacks.wait_cancelled = Some(callback);
        }
        self
    }

    /// # From the docs
    /// Sent if the event loop is being resumed after the loop's control flow was set to
    /// [`ControlFlow::Poll`].
    ///
    /// [`ControlFlow::Poll`]: crate::event_loop::ControlFlow::Poll
    pub fn on_poll(mut self, callback: Box<dyn Fn(&mut App, &ActiveEventLoop)>) -> AppBuilder {
        if let Some(callbacks) = &mut self.callbacks {
            callbacks.poll = Some(callback);
        }
        self
    }

    /// # From the docs
    /// Sent once, immediately after `run` is called. Indicates that the loop was just initialized.
    pub fn on_init(mut self, callback: Box<dyn Fn(&mut App, &ActiveEventLoop)>) -> AppBuilder {
        if let Some(callbacks) = &mut self.callbacks {
            callbacks.init = Some(callback);
        }
        self
    }
}

pub struct AppWindowId {
    index: usize,
    pub generation: usize,
}
pub struct App {
    callbacks: AppCallbacks,
    context: SlateContext,
    windows: Vec<AppWindow>,
    last_error: Option<Box<dyn Error>>,
    surface_factory:
        Box<dyn Fn(&ActiveEventLoop) -> Result<Box<dyn RenderSurface>, Box<dyn Error>>>,
}

enum AppFindWindowResult {
    Found(AppWindowId),
    FoundButClosing(AppWindowId),
    NotFound,
}

impl App {
    fn new<F: Fn(&ActiveEventLoop) -> Result<Box<dyn RenderSurface>, Box<dyn Error>> + 'static>(
        renderer_factory: F,
    ) -> Self {
        App {
            context: SlateContext::default(),
            callbacks: AppCallbacks::default(),
            windows: vec![],
            last_error: None,
            surface_factory: Box::new(renderer_factory),
        }
    }

    pub(crate) fn count_active_windows(&self) -> usize {
        let mut count: usize = 0;
        for window in &self.windows {
            if window.id.is_some() {
                count = count + 1;
            }
        }
        return count;
    }
    pub fn find_window(&self, window_id: WindowId) -> AppFindWindowResult {
        for (index, tuple) in self.windows.iter().enumerate() {
            match tuple.id {
                None => {}
                Some(tuple_window_id) => {
                    if tuple_window_id == window_id {
                        return match tuple.render_surface {
                            None => AppFindWindowResult::FoundButClosing(AppWindowId {
                                index,
                                generation: tuple.generation,
                            }),
                            Some(_) => AppFindWindowResult::Found(AppWindowId {
                                index,
                                generation: tuple.generation,
                            }),
                        };
                    }
                }
            }
        }
        AppFindWindowResult::NotFound
    }
    pub fn create_window(
        &mut self,
        event_loop: &ActiveEventLoop,
    ) -> Result<AppWindowId, AppErrors> {
        let render_surface = match (self.surface_factory)(event_loop) {
            Ok(d) => d,
            Err(e) => return Err(AppErrors::RenderSurfaceCreationFailed(e)),
        };

        // Try to reuse old slot
        let index = self.windows.len();
        for i in 0..index {
            match self.windows[i].id {
                None => {
                    let generation = self.windows[i].generation + 1;
                    self.windows[i] = AppWindow::new(
                        Some(render_surface.window_id()),
                        Some(render_surface),
                        generation,
                    );
                    self.windows[i].render();
                    return Ok(AppWindowId {
                        index: i,
                        generation,
                    });
                }
                Some(_) => {}
            }
        }

        // Create new slot

        // We must check this as push may panic:
        // "Panics if the new capacity exceeds isize::MAX bytes."
        if self.windows.len() + 1 == isize::MAX as usize {
            return Err(AppErrors::MaxWindowCountReached(isize::MAX as usize));
        }
        let app_window = AppWindow::new(Some(render_surface.window_id()), Some(render_surface), 1);
        self.windows.push(app_window);
        let app_window = self.windows.last_mut().unwrap();
        app_window.render();
        Ok(AppWindowId {
            index,
            generation: 1,
        })
    }

    pub fn set_last_error(&mut self, error: Box<dyn Error>) {
        self.last_error = Some(error);
    }

    pub fn set_window_content<T>(&mut self, app_window_id: AppWindowId) {
        let window = &mut self.windows[app_window_id.index];
        window.set_window_content::<T>(&mut self.context);
    }
}

impl ApplicationHandler<EventLoopAttributes> for App {
    fn new_events(&mut self, event_loop: &ActiveEventLoop, cause: StartCause) {
        info!("Application received new events with cause {:?}", cause);
        match cause {
            StartCause::ResumeTimeReached {
                start,
                requested_resume,
            } => {
                let opt = self.callbacks.resume_time_reached.take();
                if let Some(callback) = &opt {
                    callback(self, event_loop, start, requested_resume);
                }
                self.callbacks.resume_time_reached = opt;
            }
            StartCause::WaitCancelled {
                start,
                requested_resume,
            } => {
                let opt = self.callbacks.wait_cancelled.take();
                if let Some(callback) = &opt {
                    callback(self, event_loop, start, requested_resume);
                }
                self.callbacks.wait_cancelled = opt;
            }
            StartCause::Poll => {
                let opt = self.callbacks.poll.take();
                if let Some(callback) = &opt {
                    callback(self, event_loop);
                }
                self.callbacks.poll = opt;
            }
            StartCause::Init => {
                let opt = self.callbacks.init.take();
                if let Some(callback) = &opt {
                    callback(self, event_loop);
                }
                self.callbacks.init = opt;
            }
        }
    }

    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        info!("Resume event issued, the application will continue");
    }

    fn user_event(&mut self, event_loop: &ActiveEventLoop, event: AppEvents) {
        info!("User event received: event {:?}", event);
    }

    fn window_event(
        &mut self,
        event_loop: &ActiveEventLoop,
        window_id: WindowId,
        event: WindowEvent,
    ) {
        info!(
            "Window event received: window {:?}, event {:?}",
            window_id, event
        );

        let app_window_id = match self.find_window(window_id) {
            AppFindWindowResult::Found(d) => d,
            AppFindWindowResult::FoundButClosing(d) => {
                match event {
                    WindowEvent::Destroyed => {
                        self.windows[d.index].id = None;
                        let active_windows = self.count_active_windows();
                        if (active_windows == 0) {
                            info!("Last window was destroyed, stopping event loop");
                            event_loop.exit();
                        }
                    }
                    _ => {}
                }
                return; // Ignore event
            }
            AppFindWindowResult::NotFound => {
                error!("Window event issued but no associated window found");
                self.set_last_error(Box::new(
                    AppErrors::WindowEventIssuedButNoAssociatedWindowCouldBeFound,
                ));
                event_loop.exit();
                return;
            }
        };
        match event {
            WindowEvent::ActivationTokenDone { .. } => {}
            WindowEvent::Resized(resolution) => {
                self.windows[app_window_id.index]
                    .set_window_pixels(resolution.width as usize, resolution.height as usize);
            }
            WindowEvent::Moved(_) => {}
            WindowEvent::CloseRequested => {
                self.windows[app_window_id.index].render_surface = None;
            }
            WindowEvent::Destroyed => {}
            WindowEvent::DroppedFile(_) => {}
            WindowEvent::HoveredFile(_) => {}
            WindowEvent::HoveredFileCancelled => {}
            WindowEvent::Focused(_) => {}
            WindowEvent::KeyboardInput { .. } => {}
            WindowEvent::ModifiersChanged(_) => {}
            WindowEvent::Ime(_) => {}
            WindowEvent::CursorLeft { .. } => {}
            WindowEvent::CursorMoved { .. } => {}
            WindowEvent::CursorEntered { .. } => {}
            WindowEvent::MouseWheel { .. } => {}
            WindowEvent::MouseInput { .. } => {}
            WindowEvent::PinchGesture { .. } => {}
            WindowEvent::PanGesture { .. } => {}
            WindowEvent::DoubleTapGesture { .. } => {}
            WindowEvent::RotationGesture { .. } => {}
            WindowEvent::TouchpadPressure { .. } => {}
            WindowEvent::AxisMotion { .. } => {}
            WindowEvent::Touch(_) => {}
            WindowEvent::ScaleFactorChanged { .. } => {}
            WindowEvent::ThemeChanged(_) => {}
            WindowEvent::Occluded(_) => {}
            WindowEvent::RedrawRequested => {}
        }
    }

    fn device_event(
        &mut self,
        event_loop: &ActiveEventLoop,
        device_id: DeviceId,
        event: DeviceEvent,
    ) {
        info!(
            "Device event received: device {:?}, event {:?}",
            device_id, event
        );
    }

    fn about_to_wait(&mut self, event_loop: &ActiveEventLoop) {
        for window in self.windows.iter_mut() {
            window.render();
        }
        info!("Application is waiting for new events");
    }

    fn suspended(&mut self, event_loop: &ActiveEventLoop) {
        info!("Suspend event issued, the application will exit");
    }

    fn exiting(&mut self, event_loop: &ActiveEventLoop) {
        info!("Shutdown event issued, the application will exit");
    }

    fn memory_warning(&mut self, event_loop: &ActiveEventLoop) {
        warn!("Low memory warning was issued, the Application might crash");
    }
}
