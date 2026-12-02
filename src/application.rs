use crate::abstraction::{Component, RenderSurface, SurfaceError, SurfaceOperation};
use crate::sxml::parser::{BoundView, SlateContext, SxmlError};
use crate::window::AppWindow;
use std::error::Error;
use std::fmt::{Display, Formatter};
use winit::application::ApplicationHandler;
use winit::error::EventLoopError;
use winit::event::{StartCause, WindowEvent};
use winit::event_loop::{ActiveEventLoop, EventLoop};
use winit::window::WindowId;

use std::rc::Rc;
use std::sync::Arc;

/// Open a desktop window for an SXML view and keep its view model alive until close.
pub fn run_view(
    source: &'static str,
    sxml: &'static str,
    model: impl crate::ViewModel + 'static,
) -> Result<(), Box<dyn Error>> {
    use crate::renderers::{SkiaRenderer, SkiaTextMetrics};
    let controls = SlateContext::with_controls(Rc::new(SkiaTextMetrics::system()?));
    let model = Rc::new(model);
    let context = model.clone();
    AppBuilder::new()
        .on_resumed(move |app, events| {
            let window = app.create_window(events)?;
            app.load_and_mount_bound(window, &controls, source, sxml, context.as_ref())?;
            Ok(())
        })
        .run(|events| Ok(SkiaRenderer::create(events)?))?;
    Ok(())
}

#[derive(Clone, Debug)]
pub struct BindingWake {
    window: WindowHandle,
    mount: Arc<()>,
}
type EventLoopAttributes = BindingWake;
type SurfaceFactory = dyn Fn(&ActiveEventLoop) -> Result<Box<dyn RenderSurface>, Box<dyn Error>>;
type ResumedCallback = dyn Fn(&mut App, &ActiveEventLoop) -> Result<(), Box<dyn Error>>;

type ResizeCallback = dyn FnMut(&mut App, WindowHandle, u32, u32);

#[derive(Debug)]
pub enum AppError {
    Sxml(SxmlError),
    EventLoop(EventLoopError),
    Surface(SurfaceError),
    StaleWindowHandle,
    WindowLimit,
}

impl Display for AppError {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::EventLoop(error) => write!(f, "winit event loop failed: {error}"),
            Self::Surface(error) => Display::fmt(error, f),
            Self::Sxml(error) => Display::fmt(error, f),
            Self::StaleWindowHandle => write!(f, "window handle is stale or no longer live"),
            Self::WindowLimit => write!(f, "window registry reached its capacity"),
        }
    }
}

impl Error for AppError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::EventLoop(error) => Some(error),
            Self::Surface(error) => Some(error),
            Self::Sxml(error) => Some(error),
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
    resized: Option<Box<ResizeCallback>>,
}

impl Default for AppBuilder {
    fn default() -> Self {
        Self::new()
    }
}

impl AppBuilder {
    pub fn new() -> Self {
        Self {
            resumed: None,
            resized: None,
        }
    }

    pub fn on_resumed<F>(mut self, callback: F) -> Self
    where
        F: Fn(&mut App, &ActiveEventLoop) -> Result<(), Box<dyn Error>> + 'static,
    {
        self.resumed = Some(Box::new(callback));
        self
    }

    /// Receives successful native resizes with a positive drawable extent.
    pub fn on_resized(
        mut self,
        callback: impl FnMut(&mut App, WindowHandle, u32, u32) + 'static,
    ) -> Self {
        self.resized = Some(Box::new(callback));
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
        let proxy = event_loop.create_proxy();
        app.send_wake = Rc::new(move |wake| {
            let _ = proxy.send_event(wake);
        });
        app.resumed = self.resumed.take();
        app.resized = self.resized.take();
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
    resized: Option<Box<ResizeCallback>>,
    windows: Vec<AppWindow>,
    last_error: Option<Box<dyn Error>>,
    surface_factory: Box<SurfaceFactory>,
    send_wake: Rc<dyn Fn(BindingWake)>,
}

impl App {
    fn new<F>(surface_factory: F) -> Self
    where
        F: Fn(&ActiveEventLoop) -> Result<Box<dyn RenderSurface>, Box<dyn Error>> + 'static,
    {
        Self {
            resumed: None,
            resized: None,
            windows: Vec::new(),
            last_error: None,
            surface_factory: Box::new(surface_factory),
            send_wake: Rc::new(|_| {}),
        }
    }

    pub fn create_window(
        &mut self,
        event_loop: &ActiveEventLoop,
    ) -> Result<WindowHandle, AppError> {
        let result = (self.surface_factory)(event_loop);
        self.insert_surface_result(result)
    }

    fn insert_surface_result(
        &mut self,
        result: Result<Box<dyn RenderSurface>, Box<dyn Error>>,
    ) -> Result<WindowHandle, AppError> {
        let surface = result.map_err(|error| {
            AppError::Surface(SurfaceError::new(SurfaceOperation::CreateSurface, error))
        })?;
        self.insert_surface(surface)
    }

    fn insert_surface(
        &mut self,
        surface: Box<dyn RenderSurface>,
    ) -> Result<WindowHandle, AppError> {
        let native_id = surface.window_id();

        if let Some((index, vacant, generation)) = self
            .windows
            .iter_mut()
            .enumerate()
            .filter(|(_, window)| window.is_vacant())
            .find_map(|(index, window)| {
                let generation = window.generation.checked_add(1)?;
                Some((index, window, generation))
            })
        {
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

    pub fn close(&mut self, handle: WindowHandle) -> Result<(), AppError> {
        self.resolve_mut(handle, AppWindow::can_close)?
            .begin_close()
            .map_err(AppError::Surface)
    }

    pub fn resize(
        &mut self,
        handle: WindowHandle,
        width: u32,
        height: u32,
    ) -> Result<(), Box<dyn Error>> {
        self.resolve_mut(handle, AppWindow::is_operable)
            .map_err(|error| Box::new(error) as Box<dyn Error>)?
            .resize(width, height)?;
        Ok(())
    }

    /// Ask the event loop to redraw this window. Presentation occurs on RedrawRequested.
    pub fn redraw(&mut self, handle: WindowHandle) -> Result<(), Box<dyn Error>> {
        self.resolve_mut(handle, AppWindow::is_operable)
            .map_err(|error| Box::new(error) as Box<dyn Error>)?
            .redraw()?;
        Ok(())
    }

    fn resolve_mut(
        &mut self,
        handle: WindowHandle,
        accepts: fn(&AppWindow) -> bool,
    ) -> Result<&mut AppWindow, AppError> {
        self.windows
            .get_mut(handle.index)
            .filter(|window| window.generation == handle.generation && accepts(window))
            .ok_or(AppError::StaleWindowHandle)
    }

    fn destroy_window(&mut self, native_id: WindowId) -> Result<bool, SurfaceError> {
        let Some(index) = self.find_window_index(native_id) else {
            return Ok(self.active_window_count() == 0);
        };
        self.windows[index].destroy()?;
        Ok(self.active_window_count() == 0)
    }

    /// Replaces the retained root only after the entire source has loaded successfully.
    pub fn load_and_mount(
        &mut self,
        handle: WindowHandle,
        registry: &SlateContext,
        source_name: &str,
        xml: &str,
    ) -> Result<(), AppError> {
        let window = self.resolve_mut(handle, AppWindow::is_operable)?;
        window.cancel_pointer();
        let candidate = registry.load(source_name, xml).map_err(AppError::Sxml)?;
        window.mount(candidate);
        Ok(())
    }

    pub fn load_and_mount_bound(
        &mut self,
        handle: WindowHandle,
        registry: &SlateContext,
        source_name: &str,
        xml: &str,
        model: &dyn crate::ViewModel,
    ) -> Result<(), AppError> {
        let window = self.resolve_mut(handle, AppWindow::is_operable)?;
        window.cancel_pointer();
        let view = registry
            .load_bound(source_name, xml, model)
            .map_err(AppError::Sxml)?;
        self.mount_bound(handle, view)
    }

    /// Mount an already constructed view and route its binding updates to the window.
    pub fn mount_bound(&mut self, handle: WindowHandle, view: BoundView) -> Result<(), AppError> {
        let sender = self.send_wake.clone();
        let window = self.resolve_mut(handle, AppWindow::is_operable)?;
        window.mount_bound(view, move |mount| {
            sender(BindingWake {
                window: handle,
                mount,
            })
        });
        Ok(())
    }

    fn binding_wake(&mut self, wake: BindingWake) {
        if let Ok(window) = self.resolve_mut(wake.window, AppWindow::is_operable) {
            window.binding_wake(&wake.mount);
        }
    }

    pub fn mount(
        &mut self,
        handle: WindowHandle,
        root: Box<dyn Component>,
    ) -> Result<(), AppError> {
        self.resolve_mut(handle, AppWindow::is_operable)?
            .mount(root);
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

    // Updates wake the loop through its proxy. A settled application waits for OS events.
    fn prepare_to_wait(&mut self) {}

    fn active_window_count(&self) -> usize {
        self.windows
            .iter()
            .filter(|window| window.is_active())
            .count()
    }

    fn handle_window_event(
        &mut self,
        window_id: WindowId,
        event: WindowEvent,
    ) -> Result<bool, Box<dyn Error>> {
        let Some(index) = self.find_window_index(window_id) else {
            return Ok(false);
        };
        match event {
            WindowEvent::Resized(size) if self.windows[index].is_operable() => {
                self.windows[index].resize(size.width, size.height)?;
                if size.width > 0 && size.height > 0 {
                    if let Some(mut callback) = self.resized.take() {
                        let handle = WindowHandle {
                            index,
                            generation: self.windows[index].generation,
                        };
                        callback(self, handle, size.width, size.height);
                        self.resized = Some(callback);
                    }
                }
            }
            WindowEvent::ScaleFactorChanged { scale_factor, .. }
                if self.windows[index].is_operable() =>
            {
                self.windows[index].scale_factor_changed(scale_factor as f32)?;
            }
            WindowEvent::CursorMoved { position, .. } if self.windows[index].is_live() => {
                self.windows[index].cursor_moved(position.x as f32, position.y as f32);
            }
            WindowEvent::Focused(false) => self.windows[index].cancel_pointer(),
            WindowEvent::CursorLeft { .. } => self.windows[index].cursor_left(),
            WindowEvent::MouseInput {
                state,
                button: winit::event::MouseButton::Left,
                ..
            } => {
                self.windows[index].primary_button(state == winit::event::ElementState::Pressed);
            }
            WindowEvent::RedrawRequested => {
                self.windows[index].draw_frame()?;
            }
            WindowEvent::CloseRequested => {
                self.windows[index].begin_close()?;
            }
            WindowEvent::Destroyed => return Ok(self.destroy_window(window_id)?),
            _ => {}
        }
        Ok(false)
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

    fn user_event(&mut self, _: &ActiveEventLoop, wake: BindingWake) {
        self.binding_wake(wake);
    }

    fn new_events(&mut self, _event_loop: &ActiveEventLoop, _cause: StartCause) {}

    fn window_event(
        &mut self,
        event_loop: &ActiveEventLoop,
        window_id: WindowId,
        event: WindowEvent,
    ) {
        match self.handle_window_event(window_id, event) {
            Ok(true) => event_loop.exit(),
            Ok(false) => {}
            Err(error) => self.fail(event_loop, error),
        }
    }

    fn about_to_wait(&mut self, _: &ActiveEventLoop) {
        self.prepare_to_wait();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::abstraction::Renderer;
    use crate::{Color, Component, Length, ScaleScope, Size};
    use std::cell::Cell;
    use std::fmt::{Display, Formatter};
    use std::rc::Rc;

    #[derive(Default)]
    struct Counts {
        draws: Cell<usize>,
        paint: std::cell::RefCell<Vec<String>>,
        current: Cell<Option<WindowId>>,
        closed: Cell<Option<WindowId>>,
        fail_start: Cell<bool>,
        fail_close: Cell<bool>,
        redraw_requests: Cell<usize>,
        presents: Cell<usize>,
        finished_frames: Cell<usize>,
        fail_present: Cell<bool>,
        fail_resize: Cell<bool>,
    }

    mod work_counts {
        include!("application/work_counts.rs");
    }

    mod replacement_tests {
        include!("application/replacement_tests.rs");
    }

    mod binding_tests {
        include!("application/binding_tests.rs");
    }

    struct FakeSurface {
        id: WindowId,
        counts: Rc<Counts>,
    }

    impl Renderer for FakeSurface {
        fn draw_rectangle(
            &mut self,
            _scale: ScaleScope,
            _x: Length<f32>,
            _y: Length<f32>,
            _width: Length<f32>,
            _height: Length<f32>,
            _fill: Color,
        ) {
            assert_eq!(self.counts.current.get(), Some(self.id));
            self.counts.paint.borrow_mut().push("rectangle".into());
            self.counts.draws.set(self.counts.draws.get() + 1);
        }

        fn draw_text(&mut self, _: ScaleScope, text: &str, _: f32, _: f32, _: Color) {
            self.counts.paint.borrow_mut().push(text.into());
        }
        fn translate(&mut self, _scale: ScaleScope, _x: Length<f32>, _y: Length<f32>) {}
    }

    impl RenderSurface for FakeSurface {
        fn create(_event_loop: &ActiveEventLoop) -> Result<Box<Self>, Box<dyn Error>> {
            unreachable!()
        }

        fn window_id(&self) -> WindowId {
            self.id
        }

        fn drawable_size(&self) -> (u32, u32) {
            (480, 320)
        }

        fn start_rendering(&mut self) -> Result<(), Box<dyn Error>> {
            if self.counts.fail_start.get() {
                return Err(std::io::Error::other("could not activate target").into());
            }
            self.counts.current.set(Some(self.id));
            Ok(())
        }

        fn close(&mut self) -> Result<(), Box<dyn Error>> {
            self.counts.closed.set(Some(self.id));
            self.counts.current.set(None);
            if self.counts.fail_close.get() {
                return Err(std::io::Error::other("could not activate target for close").into());
            }
            Ok(())
        }

        fn request_redraw(&self) {
            self.counts
                .redraw_requests
                .set(self.counts.redraw_requests.get() + 1);
        }

        fn resize(&mut self, _width: u32, _height: u32) -> Result<(), Box<dyn Error>> {
            if self.counts.fail_resize.get() {
                return Err(std::io::Error::other("could not re-wrap target").into());
            }
            Ok(())
        }

        fn renderer(&mut self) -> &mut dyn Renderer {
            self
        }

        fn finish_rendering(&mut self) -> Result<(), Box<dyn Error>> {
            assert_eq!(self.counts.current.get(), Some(self.id));
            self.counts.presents.set(self.counts.presents.get() + 1);
            if self.counts.fail_present.get() {
                return Err(std::io::Error::other("could not present target").into());
            }
            self.counts
                .finished_frames
                .set(self.counts.finished_frames.get() + 1);
            Ok(())
        }
    }

    fn test_app() -> App {
        App::new(|_| unreachable!())
    }

    struct FakeRoot;

    impl Component for FakeRoot {
        fn measure(&self, available: Size<f32>, _scale: ScaleScope) -> Size<f32> {
            available
        }

        fn arrange(&mut self, given: Size<f32>, _scale: ScaleScope) -> Size<f32> {
            given
        }

        fn render(&self, renderer: &mut dyn Renderer, scale: ScaleScope) {
            renderer.draw_rectangle(
                scale,
                Length::Units(0.0),
                Length::Units(0.0),
                Length::Units(1.0),
                Length::Units(1.0),
                Color::WHITE,
            );
        }
    }

    #[derive(Debug)]
    struct FakeBackendError;

    impl Display for FakeBackendError {
        fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
            write!(f, "injected create failure")
        }
    }

    impl Error for FakeBackendError {}

    #[test]
    fn stale_handle_cannot_reach_reused_slot() {
        let id = WindowId::dummy();
        let original_counts = Rc::new(Counts::default());
        let replacement_counts = Rc::new(Counts::default());
        let mut app = test_app();
        let original = app
            .insert_surface(Box::new(FakeSurface {
                id,
                counts: original_counts,
            }))
            .unwrap();
        app.close(original).unwrap();
        app.destroy_window(id).unwrap();
        let replacement = app
            .insert_surface(Box::new(FakeSurface {
                id,
                counts: replacement_counts.clone(),
            }))
            .unwrap();

        assert_eq!(replacement.index, original.index);
        assert_ne!(replacement.generation, original.generation);
        assert!(app.close(original).is_err());
        assert!(app.mount(original, Box::new(FakeRoot)).is_err());
        assert!(app.resize(original, 100, 100).is_err());
        assert!(app.redraw(original).is_err());
        assert_eq!(replacement_counts.draws.get(), 0);
        assert_eq!(replacement_counts.presents.get(), 0);
    }

    #[test]
    fn alternating_frames_and_close_target_their_own_surfaces() {
        let first = WindowId::from(1);
        let second = WindowId::from(2);
        let counts = Rc::new(Counts::default());
        let mut app = test_app();
        for id in [first, second] {
            let handle = app
                .insert_surface(Box::new(FakeSurface {
                    id,
                    counts: counts.clone(),
                }))
                .unwrap();
            app.mount(handle, Box::new(FakeRoot)).unwrap();
        }

        for id in [first, second, first] {
            app.handle_window_event(id, WindowEvent::RedrawRequested)
                .unwrap();
            assert_eq!(counts.current.get(), Some(id));
        }
        app.handle_window_event(second, WindowEvent::CloseRequested)
            .unwrap();
        assert_eq!(counts.closed.get(), Some(second));
        app.handle_window_event(first, WindowEvent::RedrawRequested)
            .unwrap();
        assert_eq!(counts.current.get(), Some(first));
        assert!(!app
            .handle_window_event(second, WindowEvent::Destroyed)
            .unwrap());
        assert!(app
            .handle_window_event(first, WindowEvent::Destroyed)
            .unwrap());
        assert_eq!(counts.closed.get(), Some(first));
        assert_eq!(counts.presents.get(), 4);
    }

    #[test]
    fn activation_failures_skip_drawing_and_release_the_surface_on_close() {
        let counts = Rc::new(Counts::default());
        let mut app = test_app();
        let id = WindowId::dummy();
        let handle = app
            .insert_surface(Box::new(FakeSurface {
                id,
                counts: counts.clone(),
            }))
            .unwrap();
        app.mount(handle, Box::new(FakeRoot)).unwrap();
        counts.fail_start.set(true);
        let error = app
            .handle_window_event(id, WindowEvent::RedrawRequested)
            .unwrap_err();
        let error = error.downcast_ref::<SurfaceError>().unwrap();
        assert_eq!(error.operation(), SurfaceOperation::PresentFrame);
        assert_eq!(
            error.source().unwrap().to_string(),
            "could not activate target"
        );
        counts.fail_start.set(false);
        app.handle_window_event(id, WindowEvent::RedrawRequested)
            .unwrap();
        assert_eq!(counts.draws.get(), 0);
        assert_eq!(counts.presents.get(), 0);

        counts.fail_close.set(true);
        let AppError::Surface(error) = app.close(handle).unwrap_err() else {
            panic!("expected surface error")
        };
        assert_eq!(error.operation(), SurfaceOperation::CloseSurface);
        assert_eq!(
            error.source().unwrap().to_string(),
            "could not activate target for close"
        );
        assert!(app.windows[handle.index].render_surface.is_none());
        assert!(app.handle_window_event(id, WindowEvent::Destroyed).unwrap());
    }

    #[test]
    fn public_redraw_schedules_without_producing_a_frame() {
        let id = WindowId::dummy();
        let counts = Rc::new(Counts::default());
        let mut app = test_app();
        let handle = app
            .insert_surface(Box::new(FakeSurface {
                id,
                counts: counts.clone(),
            }))
            .unwrap();
        app.mount(handle, Box::new(FakeRoot)).unwrap();
        app.redraw(handle).unwrap();
        assert_eq!(counts.redraw_requests.get(), 2);
        assert_eq!(counts.draws.get(), 0);
        assert_eq!(counts.presents.get(), 0);
        app.handle_window_event(id, WindowEvent::RedrawRequested)
            .unwrap();
        assert_eq!(counts.draws.get(), 1);
        assert_eq!(counts.presents.get(), 1);
    }

    #[test]
    fn exhausted_slot_never_reissues_its_last_handle() {
        let id = WindowId::dummy();
        let counts = Rc::new(Counts::default());
        let mut app = test_app();
        let surface = || {
            Box::new(FakeSurface {
                id,
                counts: counts.clone(),
            })
        };
        let mut last = app.insert_surface(surface()).unwrap();
        app.windows[last.index].generation = usize::MAX;
        last.generation = usize::MAX;
        app.close(last).unwrap();
        app.destroy_window(id).unwrap();

        let replacement = app.insert_surface(surface()).unwrap();
        assert_ne!(replacement.index, last.index);
        assert!(app.mount(last, Box::new(FakeRoot)).is_err());
        assert!(app.close(last).is_err());
        assert!(app.resize(last, 1, 1).is_err());
        assert!(app.redraw(last).is_err());
        app.mount(replacement, Box::new(FakeRoot)).unwrap();
        app.handle_window_event(id, WindowEvent::RedrawRequested)
            .unwrap();
        assert_eq!(counts.presents.get(), 1);
    }

    #[test]
    fn handled_frame_failure_can_close_on_native_request() {
        let id = WindowId::dummy();
        let counts = Rc::new(Counts::default());
        counts.fail_present.set(true);
        let mut app = test_app();
        let handle = app
            .insert_surface(Box::new(FakeSurface {
                id,
                counts: counts.clone(),
            }))
            .unwrap();
        app.mount(handle, Box::new(FakeRoot)).unwrap();
        let error = app
            .handle_window_event(id, WindowEvent::RedrawRequested)
            .unwrap_err();
        assert_eq!(
            error.downcast_ref::<SurfaceError>().unwrap().operation(),
            SurfaceOperation::PresentFrame
        );
        app.handle_window_event(id, WindowEvent::RedrawRequested)
            .unwrap();
        assert_eq!(counts.presents.get(), 1);
        app.handle_window_event(id, WindowEvent::CloseRequested)
            .unwrap();
        assert!(app.windows[handle.index].render_surface.is_none());
        assert!(app.handle_window_event(id, WindowEvent::Destroyed).unwrap());
    }

    #[test]
    fn handled_resize_failure_retains_source_and_allows_public_close() {
        let id = WindowId::dummy();
        let counts = Rc::new(Counts::default());
        counts.fail_resize.set(true);
        let mut app = test_app();
        let handle = app
            .insert_surface(Box::new(FakeSurface {
                id,
                counts: counts.clone(),
            }))
            .unwrap();
        app.mount(handle, Box::new(FakeRoot)).unwrap();
        let error = app.resize(handle, 320, 480).unwrap_err();
        let surface = error.downcast_ref::<SurfaceError>().unwrap();
        assert_eq!(surface.operation(), SurfaceOperation::ResizeSurface);
        assert_eq!(
            surface
                .source()
                .unwrap()
                .downcast_ref::<std::io::Error>()
                .unwrap()
                .to_string(),
            "could not re-wrap target"
        );
        assert!(app.mount(handle, Box::new(FakeRoot)).is_err());
        assert!(app.resize(handle, 480, 320).is_err());
        assert!(app.redraw(handle).is_err());
        app.handle_window_event(id, WindowEvent::RedrawRequested)
            .unwrap();
        assert_eq!(counts.draws.get(), 0);
        app.close(handle).unwrap();
        assert!(app.windows[handle.index].render_surface.is_none());
        assert!(app.handle_window_event(id, WindowEvent::Destroyed).unwrap());
    }

    #[test]
    fn late_window_events_are_harmless() {
        let first_id = WindowId::from(101);
        let second_id = WindowId::from(202);
        let unknown_id = WindowId::from(303);
        let first_counts = Rc::new(Counts::default());
        let second_counts = Rc::new(Counts::default());
        let mut app = test_app();
        let first = app
            .insert_surface(Box::new(FakeSurface {
                id: first_id,
                counts: first_counts.clone(),
            }))
            .unwrap();
        let second = app
            .insert_surface(Box::new(FakeSurface {
                id: second_id,
                counts: second_counts.clone(),
            }))
            .unwrap();
        app.mount(first, Box::new(FakeRoot)).unwrap();
        app.mount(second, Box::new(FakeRoot)).unwrap();

        assert!(!app
            .handle_window_event(unknown_id, WindowEvent::RedrawRequested)
            .unwrap());
        app.close(first).unwrap();
        assert!(!app
            .handle_window_event(
                first_id,
                WindowEvent::Resized(winit::dpi::PhysicalSize::new(320, 480)),
            )
            .unwrap());
        assert!(!app
            .handle_window_event(first_id, WindowEvent::RedrawRequested)
            .unwrap());
        assert!(!app
            .handle_window_event(first_id, WindowEvent::Destroyed)
            .unwrap());
        assert_eq!(first_counts.draws.get(), 0);
        assert_eq!(second_counts.draws.get(), 0);

        assert!(!app
            .handle_window_event(second_id, WindowEvent::RedrawRequested)
            .unwrap());
        assert_eq!(second_counts.draws.get(), 1);
        assert_eq!(second_counts.presents.get(), 1);
        assert!(app
            .handle_window_event(second_id, WindowEvent::Destroyed)
            .unwrap());
        assert!(app.last_error.is_none());
        assert_eq!(app.active_window_count(), 0);
    }

    #[test]
    fn surface_failures_are_terminal_and_diagnostic_creation() {
        let mut app = test_app();
        let error = app
            .insert_surface_result(Err(Box::new(FakeBackendError)))
            .unwrap_err();
        let AppError::Surface(surface_error) = error else {
            panic!("expected a surface error");
        };
        assert_eq!(surface_error.operation(), SurfaceOperation::CreateSurface);
        assert_eq!(
            std::error::Error::source(&surface_error)
                .unwrap()
                .to_string(),
            "injected create failure"
        );
        assert_eq!(
            surface_error.to_string(),
            "Couldn't create the drawing surface. injected create failure. Run the example again to retry."
        );
        assert!(app.windows.is_empty());
    }
}
