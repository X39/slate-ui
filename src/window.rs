use crate::abstraction::{Component, RenderSurface, SurfaceError, SurfaceOperation};
use crate::data::{Length, ScaleScope, Size};
use winit::window::WindowId;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum WindowState {
    Live,
    Closing,
    Vacant,
    Suspended,
    Failed,
}

use std::{cell::Cell, rc::Rc, sync::Arc};

struct MountObservers {
    identity: Arc<()>,
    dirty: Rc<Cell<bool>>,
    _subscriptions: Vec<crate::Subscription>,
}

struct Mount {
    observers: Option<MountObservers>,
    root: Box<dyn Component>,
}

pub struct AppWindow {
    pub(crate) id: Option<WindowId>,
    pub(crate) generation: usize,
    pub(crate) render_surface: Option<Box<dyn RenderSurface>>,
    mounted: Option<Mount>,
    cursor: Option<(f32, f32)>,
    state: WindowState,
    pub window_width_px: usize,
    pub window_height_px: usize,
    pub horizontal_pixels_per_cm: f32,
    pub vertical_pixels_per_cm: f32,
}

impl AppWindow {
    pub(crate) fn new(
        id: Option<WindowId>,
        render_surface: Option<Box<dyn RenderSurface>>,
        generation: usize,
    ) -> AppWindow {
        let (width, height, scale) = render_surface
            .as_ref()
            .map(|surface| {
                let (width, height) = surface.initial_drawable_size();
                (width as usize, height as usize, surface.scale_factor())
            })
            .unwrap_or((0, 0, 1.0));
        let state = if id.is_some() && render_surface.is_some() {
            if width == 0 || height == 0 {
                WindowState::Suspended
            } else {
                WindowState::Live
            }
        } else {
            WindowState::Vacant
        };
        AppWindow {
            id,
            render_surface,
            mounted: None,
            cursor: None,
            state,
            generation,
            window_height_px: height,
            window_width_px: width,
            horizontal_pixels_per_cm: scale,
            vertical_pixels_per_cm: scale,
        }
    }

    pub fn mount(&mut self, root: Box<dyn Component>) {
        self.mounted = Some(Mount {
            root,
            observers: None,
        });
        self.layout_root();
        self.request_redraw();
    }

    pub(crate) fn mount_bound(
        &mut self,
        view: crate::sxml::parser::BoundView,
        wake: impl Fn(Arc<()>) + 'static,
    ) {
        self.mounted = None;
        let identity = Arc::new(());
        let dirty = Rc::new(Cell::new(false));
        let invalidate: Rc<dyn Fn()> = {
            let identity = identity.clone();
            let dirty = dirty.clone();
            Rc::new(move || {
                if !dirty.replace(true) {
                    wake(identity.clone())
                }
            })
        };
        let subscriptions = view.subscribe(invalidate);
        let observers = Some(MountObservers {
            identity,
            dirty,
            _subscriptions: subscriptions,
        });
        self.mounted = Some(Mount {
            root: view.root,
            observers,
        });
        self.layout_root();
        self.request_redraw();
    }

    pub(crate) fn binding_wake(&self, identity: &Arc<()>) {
        if self
            .mounted
            .as_ref()
            .and_then(|m| m.observers.as_ref())
            .is_some_and(|o| Arc::ptr_eq(identity, &o.identity) && o.dirty.get())
        {
            self.request_redraw();
        }
    }

    fn pointer(&mut self, event: crate::PointerEvent) {
        if self.is_live() && self.mounted.as_mut().is_some_and(|m| m.root.pointer(event)) {
            self.request_redraw();
        }
    }

    pub(crate) fn cursor_moved(&mut self, x:f32, y:f32) {
        self.cursor=Some((x,y));
        let (x,y)=self.logical_cursor().unwrap();
        self.pointer(crate::PointerEvent::Move(x,y));
    }

    fn logical_cursor(&self) -> Option<(f32,f32)> {
        let scale=self.scale_scope();
        self.cursor.map(|(x,y)| (scale.to_units_horizontal(Length::Pixels(x)),scale.to_units_vertical(Length::Pixels(y))))
    }

    pub(crate) fn cursor_left(&mut self) {
        self.cursor=None;
        self.pointer(crate::PointerEvent::Leave);
    }

    pub(crate) fn primary_button(&mut self, down:bool) {
        match (down,self.logical_cursor()) {
            (true,Some((x,y))) => self.pointer(crate::PointerEvent::PrimaryDown(x,y)),
            (false,Some((x,y))) => self.pointer(crate::PointerEvent::PrimaryUp(x,y)),
            (_,None) => self.pointer(crate::PointerEvent::Cancel),
        }
    }

    fn request_redraw(&self) {
        if self.is_live() {
            if let Some(surface) = self.render_surface.as_ref() {
                surface.request_redraw();
            }
        }
    }

    pub(crate) fn is_live(&self) -> bool {
        self.state == WindowState::Live
    }

    pub(crate) fn is_operable(&self) -> bool {
        matches!(self.state, WindowState::Live | WindowState::Suspended)
    }

    pub(crate) fn is_active(&self) -> bool {
        matches!(
            self.state,
            WindowState::Live | WindowState::Suspended | WindowState::Closing | WindowState::Failed
        )
    }

    pub(crate) fn is_vacant(&self) -> bool {
        self.state == WindowState::Vacant
    }

    pub(crate) fn can_close(&self) -> bool {
        self.is_operable() || self.state == WindowState::Failed
    }

    fn detach_observers(&mut self) {
        if let Some(mount) = self.mounted.as_mut() {
            mount.observers = None;
        }
    }

    pub(crate) fn begin_close(&mut self) -> Result<(), SurfaceError> {
        if self.can_close() {
            self.detach_observers();
            self.state = WindowState::Closing;
            return self.release_surface();
        }
        Ok(())
    }

    pub(crate) fn destroy(&mut self) -> Result<(), SurfaceError> {
        self.state = WindowState::Vacant;
        self.id = None;
        self.mounted = None;
        self.release_surface()
    }

    fn release_surface(&mut self) -> Result<(), SurfaceError> {
        if let Some(mut surface) = self.render_surface.take() {
            surface
                .close()
                .map_err(|error| SurfaceError::new(SurfaceOperation::CloseSurface, error))?;
        }
        Ok(())
    }

    pub fn set_pixels_per_cm(&mut self, horizontal: f32, vertical: f32) {
        self.horizontal_pixels_per_cm = horizontal;
        self.vertical_pixels_per_cm = vertical;
    }

    pub fn set_window_pixels(&mut self, width: usize, height: usize) {
        self.window_width_px = width;
        self.window_height_px = height;
        self.layout_root();
    }

    pub(crate) fn scale_factor_changed(&mut self, scale: f32) -> Result<(), SurfaceError> {
        self.set_pixels_per_cm(scale, scale);
        if let Some(surface) = self.render_surface.as_ref() {
            let (width, height) = surface.drawable_size();
            self.resize(width, height)?;
        }
        Ok(())
    }

    pub fn resize(&mut self, width: u32, height: u32) -> Result<(), SurfaceError> {
        if !self.is_operable() {
            return Ok(());
        }
        self.window_width_px = width as usize;
        self.window_height_px = height as usize;
        if width == 0 || height == 0 {
            self.state = WindowState::Suspended;
            return Ok(());
        }
        if let Some(surface) = self.render_surface.as_mut() {
            if let Err(error) = surface.resize(width, height) {
                self.detach_observers();
                self.state = WindowState::Failed;
                return Err(SurfaceError::new(SurfaceOperation::ResizeSurface, error));
            }
        }
        self.state = WindowState::Live;
        self.layout_root();
        self.request_redraw();
        Ok(())
    }

    pub fn scale_scope(&self) -> ScaleScope {
        ScaleScope::new(
            self.window_width_px,
            self.window_height_px,
            self.horizontal_pixels_per_cm,
            self.vertical_pixels_per_cm,
        )
    }

    pub fn window_size_in_pixels(&self) -> Size<usize> {
        Size::new_pixels(self.window_width_px, self.window_height_px)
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

    fn layout_root(&mut self) {
        if self.window_width_px == 0 || self.window_height_px == 0 {
            return;
        }
        if let Some(o) = self.mounted.as_ref().and_then(|m| m.observers.as_ref()) {
            o.dirty.set(false);
        }
        let size = self.window_size_in_units();
        let scale = self.scale_scope();
        if let Some(Mount { root, .. }) = self.mounted.as_mut() {
            root.measure(size, scale);
            root.arrange(size, scale);
        }
    }

    pub fn redraw(&mut self) -> Result<(), SurfaceError> {
        self.request_redraw();
        Ok(())
    }

    pub(crate) fn draw_frame(&mut self) -> Result<(), SurfaceError> {
        if !self.is_live() {
            return Ok(());
        }
        if self.window_width_px == 0 || self.window_height_px == 0 {
            return Ok(());
        }
        let scale = self.scale_scope();
        if self
            .mounted
            .as_ref()
            .and_then(|m| m.observers.as_ref())
            .is_some_and(|o| o.dirty.get())
        {
            self.layout_root();
        }
        let (Some(Mount { root, .. }), Some(surface)) =
            (self.mounted.as_ref(), self.render_surface.as_mut())
        else {
            return Ok(());
        };
        if let Err(error) = surface.start_rendering() {
            self.detach_observers();
            self.state = WindowState::Failed;
            return Err(SurfaceError::new(SurfaceOperation::PresentFrame, error));
        }
        root.render(surface.renderer(), scale);
        if let Err(error) = surface.finish_rendering() {
            self.detach_observers();
            self.state = WindowState::Failed;
            return Err(SurfaceError::new(SurfaceOperation::PresentFrame, error));
        }
        Ok(())
    }

    pub fn render(&mut self) {
        self.request_redraw();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::abstraction::Renderer;
    use crate::color::Color;
    use std::cell::Cell;
    use std::fmt::{Display, Formatter};
    use std::rc::Rc;

    #[derive(Default)]
    struct Counts {
        arrange: Cell<usize>,
        arranged_size: Cell<Size<f32>>,
        drawable_size: Cell<Option<(u32, u32)>>,
        draw: Cell<usize>,
        present: Cell<usize>,
        redraw_requests: Cell<usize>,
        resize: Cell<usize>,
        resized_width: Cell<u32>,
        resized_height: Cell<u32>,
        drops: Cell<usize>,
        fail_present: Cell<bool>,
    }

    struct FakeRoot(Rc<Counts>);

    impl Drop for FakeRoot {
        fn drop(&mut self) {
            self.0.drops.set(self.0.drops.get() + 1);
        }
    }

    impl Component for FakeRoot {
        fn measure(&self, available: Size<f32>, _scale: ScaleScope) -> Size<f32> {
            available
        }

        fn arrange(&mut self, given: Size<f32>, _scale: ScaleScope) -> Size<f32> {
            self.0.arrange.set(self.0.arrange.get() + 1);
            self.0.arranged_size.set(given);
            given
        }

        fn render(&self, _renderer: &mut dyn Renderer, _scale: ScaleScope) {
            self.0.draw.set(self.0.draw.get() + 1);
        }
    }

    struct FakeSurface(Rc<Counts>);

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
        }

        fn translate(&mut self, _scale: ScaleScope, _x: Length<f32>, _y: Length<f32>) {}
    }

    impl RenderSurface for FakeSurface {
        fn create(
            _event_loop: &winit::event_loop::ActiveEventLoop,
        ) -> Result<Box<Self>, Box<dyn std::error::Error>> {
            unreachable!()
        }

        fn window_id(&self) -> WindowId {
            WindowId::dummy()
        }

        fn drawable_size(&self) -> (u32, u32) {
            self.0.drawable_size.get().unwrap_or((480, 320))
        }

        fn pointer(&mut self, event: crate::PointerEvent) {
        if self.is_live() && self.mounted.as_mut().is_some_and(|m| m.root.pointer(event)) {
            self.request_redraw();
        }
    }

    pub(crate) fn cursor_moved(&mut self, x:f32, y:f32) {
        self.cursor=Some((x,y));
        let (x,y)=self.logical_cursor().unwrap();
        self.pointer(crate::PointerEvent::Move(x,y));
    }

    fn logical_cursor(&self) -> Option<(f32,f32)> {
        let scale=self.scale_scope();
        self.cursor.map(|(x,y)| (scale.to_units_horizontal(Length::Pixels(x)),scale.to_units_vertical(Length::Pixels(y))))
    }

    pub(crate) fn cursor_left(&mut self) {
        self.cursor=None;
        self.pointer(crate::PointerEvent::Leave);
    }

    pub(crate) fn primary_button(&mut self, down:bool) {
        match (down,self.logical_cursor()) {
            (true,Some((x,y))) => self.pointer(crate::PointerEvent::PrimaryDown(x,y)),
            (false,Some((x,y))) => self.pointer(crate::PointerEvent::PrimaryUp(x,y)),
            (_,None) => self.pointer(crate::PointerEvent::Cancel),
        }
    }

    fn request_redraw(&self) {
            self.0.redraw_requests.set(self.0.redraw_requests.get() + 1);
        }

        fn resize(&mut self, width: u32, height: u32) -> Result<(), Box<dyn std::error::Error>> {
            self.0.resize.set(self.0.resize.get() + 1);
            self.0.resized_width.set(width);
            self.0.resized_height.set(height);
            Ok(())
        }

        fn start_rendering(&mut self) -> Result<(), Box<dyn std::error::Error>> {
            Ok(())
        }

        fn renderer(&mut self) -> &mut dyn Renderer {
            self
        }

        fn finish_rendering(&mut self) -> Result<(), Box<dyn std::error::Error>> {
            self.0.present.set(self.0.present.get() + 1);
            if self.0.fail_present.get() {
                return Err(Box::new(FakeBackendError));
            }
            Ok(())
        }
    }

    #[derive(Debug)]
    struct FakeBackendError;

    impl Display for FakeBackendError {
        fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
            write!(f, "injected backend failure")
        }
    }

    impl std::error::Error for FakeBackendError {}

    #[test]
    fn retained_root_survives_redraw() {
        let counts = Rc::new(Counts::default());
        let surface = Box::new(FakeSurface(counts.clone()));
        let mut window = AppWindow::new(Some(surface.window_id()), Some(surface), 1);
        window.mount(Box::new(FakeRoot(counts.clone())));
        window.draw_frame().unwrap();
        window.draw_frame().unwrap();

        assert_eq!(counts.redraw_requests.get(), 1);
        assert_eq!(counts.arrange.get(), 1);
        assert_eq!(counts.draw.get(), 2);
        assert_eq!(counts.present.get(), 2);
        assert_eq!(counts.drops.get(), 0);
    }

    #[test]
    fn scale_change_relayouts_and_invalidates_at_the_new_drawable_size() {
        let counts = Rc::new(Counts::default());
        let surface = Box::new(FakeSurface(counts.clone()));
        let mut window = AppWindow::new(Some(surface.window_id()), Some(surface), 1);
        window.mount(Box::new(FakeRoot(counts.clone())));
        assert_eq!(counts.arranged_size.get(), Size::new_units(480.0, 320.0));

        counts.drawable_size.set(Some((800, 600)));
        window.scale_factor_changed(2.0).unwrap();
        assert_eq!(counts.arranged_size.get(), Size::new_units(400.0, 300.0));
        assert_eq!(window.window_size_in_pixels(), Size::new_pixels(800, 600));
        assert_eq!(counts.redraw_requests.get(), 2);
        assert_eq!(counts.draw.get(), 0);

        window.resize(960, 640).unwrap();
        assert_eq!(counts.arranged_size.get(), Size::new_units(480.0, 320.0));
        assert_eq!(counts.drops.get(), 0);
    }

    #[test]
    fn non_square_resize_reuses_root() {
        let counts = Rc::new(Counts::default());
        let surface = Box::new(FakeSurface(counts.clone()));
        let mut window = AppWindow::new(Some(surface.window_id()), Some(surface), 1);
        window.mount(Box::new(FakeRoot(counts.clone())));
        window.resize(320, 480).unwrap();
        window.draw_frame().unwrap();

        assert_eq!(counts.resize.get(), 1);
        assert_eq!(counts.resized_width.get(), 320);
        assert_eq!(counts.resized_height.get(), 480);
        assert_eq!(counts.arrange.get(), 2);
        assert_eq!(counts.redraw_requests.get(), 2);
        assert_eq!(counts.draw.get(), 1);
        assert_eq!(counts.present.get(), 1);
        assert_eq!(counts.drops.get(), 0);
        assert_eq!(window.window_size_in_pixels(), Size::new_pixels(320, 480));
    }

    #[test]
    fn surface_failures_are_terminal_and_diagnostic() {
        let counts = Rc::new(Counts::default());
        counts.fail_present.set(true);
        let surface = Box::new(FakeSurface(counts.clone()));
        let mut window = AppWindow::new(Some(surface.window_id()), Some(surface), 1);
        window.mount(Box::new(FakeRoot(counts.clone())));

        let error = window.draw_frame().unwrap_err();
        assert_eq!(error.operation(), SurfaceOperation::PresentFrame);
        assert_eq!(
            std::error::Error::source(&error).unwrap().to_string(),
            "injected backend failure"
        );
        assert_eq!(
            error.to_string(),
            "Couldn't present the frame. injected backend failure. Run the example again to retry."
        );
        assert_eq!(counts.drops.get(), 0);

        counts.fail_present.set(false);
        window.draw_frame().unwrap();
        assert_eq!(counts.present.get(), 1);
    }

    #[test]
    fn initially_zero_sized_surface_retains_mount_until_first_positive_resize() {
        let counts = Rc::new(Counts::default());
        counts.drawable_size.set(Some((0, 320)));
        let surface = Box::new(FakeSurface(counts.clone()));
        let mut window = AppWindow::new(Some(surface.window_id()), Some(surface), 1);
        window.mount(Box::new(FakeRoot(counts.clone())));
        window.draw_frame().unwrap();
        assert_eq!(window.state, WindowState::Suspended);
        assert_eq!(counts.arrange.get(), 0);
        assert_eq!(counts.redraw_requests.get(), 0);
        assert_eq!(counts.present.get(), 0);

        window.resize(320, 480).unwrap();
        window.draw_frame().unwrap();
        assert_eq!(counts.arrange.get(), 1);
        assert_eq!(counts.redraw_requests.get(), 1);
        assert_eq!(counts.present.get(), 1);
        assert_eq!(counts.drops.get(), 0);
    }

    #[test]
    fn zero_size_suspend_restore_reuses_root() {
        let counts = Rc::new(Counts::default());
        let surface = Box::new(FakeSurface(counts.clone()));
        let mut window = AppWindow::new(Some(surface.window_id()), Some(surface), 1);
        window.mount(Box::new(FakeRoot(counts.clone())));

        window.resize(0, 320).unwrap();
        window.draw_frame().unwrap();
        assert_eq!(window.state, WindowState::Suspended);
        assert_eq!(counts.resize.get(), 0);
        assert_eq!(counts.arrange.get(), 1);
        assert_eq!(counts.redraw_requests.get(), 1);
        assert_eq!(counts.draw.get(), 0);
        assert_eq!(counts.present.get(), 0);

        window.resize(320, 480).unwrap();
        assert_eq!(window.state, WindowState::Live);
        window.draw_frame().unwrap();
        assert_eq!(counts.resize.get(), 1);
        assert_eq!(counts.resized_width.get(), 320);
        assert_eq!(counts.resized_height.get(), 480);
        assert_eq!(counts.arrange.get(), 2);
        assert_eq!(counts.redraw_requests.get(), 2);
        assert_eq!(counts.draw.get(), 1);
        assert_eq!(counts.present.get(), 1);
        assert_eq!(counts.drops.get(), 0);
    }
}
