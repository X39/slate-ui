use crate::sxml::parser::BoundView;
use crate::{Component, PointerEvent, Renderer, ScaleScope, Size};
use std::{cell::Cell, rc::Rc, sync::Arc};

struct MountObservers {
    #[cfg_attr(not(feature = "skia-gl"), allow(dead_code))]
    identity: Arc<()>,
    dirty: Rc<Cell<bool>>,
    _subscriptions: Vec<crate::Subscription>,
}

struct Mount {
    observers: Option<MountObservers>,
    root: Box<dyn Component>,
}

/// Graphics-neutral ownership and lifecycle for one retained component tree.
pub(crate) struct ViewHost {
    mounted: Option<Mount>,
}

impl ViewHost {
    pub(crate) fn new() -> Self {
        Self { mounted: None }
    }

    #[cfg(feature = "skia-gl")]
    pub(crate) fn mount(&mut self, root: Box<dyn Component>) {
        self.mounted = Some(Mount {
            observers: None,
            root,
        });
    }

    pub(crate) fn mount_bound(
        &mut self,
        view: BoundView,
        initially_dirty: bool,
        wake: impl Fn(Arc<()>) + 'static,
    ) {
        self.mounted = None;
        let identity = Arc::new(());
        let dirty = Rc::new(Cell::new(initially_dirty));
        let invalidate: Rc<dyn Fn()> = {
            let identity = identity.clone();
            let dirty = dirty.clone();
            Rc::new(move || {
                if !dirty.replace(true) {
                    wake(identity.clone());
                }
            })
        };
        let subscriptions = view.subscribe(invalidate);
        self.mounted = Some(Mount {
            root: view.root,
            observers: Some(MountObservers {
                identity,
                dirty,
                _subscriptions: subscriptions,
            }),
        });
    }

    #[cfg(feature = "skia-gl")]
    pub(crate) fn binding_wake(&self, identity: &Arc<()>) -> bool {
        self.mounted
            .as_ref()
            .and_then(|mount| mount.observers.as_ref())
            .is_some_and(|observers| {
                Arc::ptr_eq(identity, &observers.identity) && observers.dirty.get()
            })
    }

    pub(crate) fn pointer(&mut self, event: PointerEvent) -> bool {
        self.mounted
            .as_mut()
            .is_some_and(|mount| mount.root.pointer(event))
    }

    #[cfg(feature = "skia-gl")]
    pub(crate) fn cancel_pointer(&mut self) {
        if let Some(mount) = self.mounted.as_mut() {
            mount.root.pointer(PointerEvent::Cancel);
        }
    }

    #[cfg(feature = "skia-gl")]
    pub(crate) fn detach_observers(&mut self) {
        if let Some(mount) = self.mounted.as_mut() {
            mount.observers = None;
        }
    }

    #[cfg(feature = "skia-gl")]
    pub(crate) fn clear(&mut self) {
        self.mounted = None;
    }

    #[cfg(feature = "skia-gl")]
    pub(crate) fn mark_dirty(&self) {
        if let Some(observers) = self
            .mounted
            .as_ref()
            .and_then(|mount| mount.observers.as_ref())
        {
            observers.dirty.set(true);
        }
    }

    pub(crate) fn needs_layout(&self) -> bool {
        self.mounted
            .as_ref()
            .and_then(|mount| mount.observers.as_ref())
            .is_some_and(|observers| observers.dirty.get())
    }

    pub(crate) fn layout(&mut self, size: Size<f32>, scale: ScaleScope) {
        if let Some(observers) = self
            .mounted
            .as_ref()
            .and_then(|mount| mount.observers.as_ref())
        {
            observers.dirty.set(false);
        }
        if let Some(mount) = self.mounted.as_mut() {
            mount.root.measure(size, scale);
            mount.root.arrange(size, scale);
        }
    }

    pub(crate) fn render(&self, renderer: &mut dyn Renderer, scale: ScaleScope) -> bool {
        let Some(mount) = self.mounted.as_ref() else {
            return false;
        };
        mount.root.render(renderer, scale);
        true
    }

    #[cfg(feature = "skia-gl")]
    pub(crate) fn has_root(&self) -> bool {
        self.mounted.is_some()
    }
}

#[cfg(feature = "headless-test")]
mod headless {
    use super::ViewHost;
    use crate::sxml::parser::{SlateContext, SxmlError};
    use crate::{Color, Length, PointerEvent, Renderer, ScaleScope, Size, ViewModel};
    use std::cell::Cell;
    use std::fmt::{Display, Formatter};
    use std::rc::Rc;

    #[derive(Clone, Debug, PartialEq)]
    pub struct RecordedRectangle {
        pub x: f32,
        pub y: f32,
        pub width: f32,
        pub height: f32,
        pub fill: Color,
    }

    #[derive(Clone, Debug, PartialEq)]
    pub struct RecordedText {
        pub text: String,
        pub x: f32,
        pub baseline: f32,
        pub color: Color,
    }

    #[derive(Clone, Debug, PartialEq)]
    pub enum DrawRecord {
        Rectangle(RecordedRectangle),
        Text(RecordedText),
    }

    #[derive(Clone, Copy, Debug, PartialEq)]
    pub struct LogicalRect {
        pub x: f32,
        pub y: f32,
        pub width: f32,
        pub height: f32,
    }

    #[derive(Clone, Debug, Default, PartialEq)]
    pub struct RecordedFrame {
        records: Vec<DrawRecord>,
    }

    impl RecordedFrame {
        pub fn records(&self) -> &[DrawRecord] {
            &self.records
        }

        pub fn texts(&self) -> impl Iterator<Item = &RecordedText> {
            self.records.iter().filter_map(|record| match record {
                DrawRecord::Text(text) => Some(text),
                DrawRecord::Rectangle(_) => None,
            })
        }

        pub fn rectangles(&self) -> impl Iterator<Item = &RecordedRectangle> {
            self.records.iter().filter_map(|record| match record {
                DrawRecord::Rectangle(rectangle) => Some(rectangle),
                DrawRecord::Text(_) => None,
            })
        }

        pub fn named_bounds(&self, name: &str) -> Result<LogicalRect, HeadlessError> {
            Err(HeadlessError::interaction(format!(
                "named control '{name}' was not found; available names: []"
            )))
        }

        pub fn assert_text(&self, expected: &str) -> Result<(), HeadlessError> {
            if self.texts().any(|text| text.text == expected) {
                Ok(())
            } else {
                Err(HeadlessError::interaction(format!(
                    "expected rendered text '{expected}'; {}",
                    self.summary()
                )))
            }
        }

        pub fn summary(&self) -> String {
            let texts = self
                .texts()
                .map(|text| text.text.as_str())
                .collect::<Vec<_>>();
            format!(
                "frame(records={}, texts={texts:?}, names=[])",
                self.records.len()
            )
        }
    }

    #[derive(Debug)]
    pub enum HeadlessError {
        Sxml(SxmlError),
        InvalidViewport { reason: String },
        Interaction { message: String },
    }

    impl Display for HeadlessError {
        fn fmt(&self, formatter: &mut Formatter<'_>) -> std::fmt::Result {
            match self {
                Self::Sxml(error) => Display::fmt(error, formatter),
                Self::InvalidViewport { reason } => {
                    write!(formatter, "invalid headless viewport: {reason}")
                }
                Self::Interaction { message } => formatter.write_str(message),
            }
        }
    }

    impl std::error::Error for HeadlessError {
        fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
            match self {
                Self::Sxml(error) => Some(error),
                Self::InvalidViewport { .. } | Self::Interaction { .. } => None,
            }
        }
    }

    impl HeadlessError {
        pub fn sxml_error(&self) -> Option<&SxmlError> {
            match self {
                Self::Sxml(error) => Some(error),
                Self::InvalidViewport { .. } | Self::Interaction { .. } => None,
            }
        }

        fn interaction(message: String) -> Self {
            Self::Interaction { message }
        }
    }

    /// Renderer that records logical draw primitives without a graphics backend.
    #[derive(Default)]
    pub struct RecordingRenderer {
        records: Vec<DrawRecord>,
        offset_x: f32,
        offset_y: f32,
    }

    impl RecordingRenderer {
        /// Completes this recording and returns its ordered, inspectable frame.
        pub fn finish(self) -> RecordedFrame {
            RecordedFrame {
                records: self.records,
            }
        }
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
            let x: f32 = scale.to_units_horizontal(x);
            let y: f32 = scale.to_units_vertical(y);
            let width: f32 = scale.to_units_horizontal(width);
            let height: f32 = scale.to_units_vertical(height);
            self.records.push(DrawRecord::Rectangle(RecordedRectangle {
                x: self.offset_x + x,
                y: self.offset_y + y,
                width,
                height,
                fill,
            }));
        }

        fn draw_text(
            &mut self,
            _scale: ScaleScope,
            text: &str,
            x: f32,
            baseline: f32,
            color: Color,
        ) {
            self.records.push(DrawRecord::Text(RecordedText {
                text: text.to_owned(),
                x: self.offset_x + x,
                baseline: self.offset_y + baseline,
                color,
            }));
        }

        fn translate(&mut self, scale: ScaleScope, x: Length<f32>, y: Length<f32>) {
            let x: f32 = scale.to_units_horizontal(x);
            let y: f32 = scale.to_units_vertical(y);
            self.offset_x += x;
            self.offset_y += y;
        }
    }

    pub struct HeadlessFixture {
        host: ViewHost,
        latest_frame: Option<RecordedFrame>,
        pending_redraw: Rc<Cell<bool>>,
        scale: ScaleScope,
        viewport: Size<f32>,
        frame_count: usize,
    }

    impl HeadlessFixture {
        pub fn mount(
            registry: &SlateContext,
            source_name: &str,
            document: &str,
            model: &dyn ViewModel,
            viewport: Size<f32>,
            scale_factor: f32,
        ) -> Result<Self, HeadlessError> {
            let (viewport, scale) = normalize_viewport(viewport, scale_factor)?;
            let view = registry
                .load_bound(source_name, document, model)
                .map_err(HeadlessError::Sxml)?;
            let pending_redraw = Rc::new(Cell::new(true));
            let wake_pending = pending_redraw.clone();
            let mut host = ViewHost::new();
            host.mount_bound(view, false, move |_| wake_pending.set(true));
            host.layout(viewport, scale);
            Ok(Self {
                host,
                latest_frame: None,
                pending_redraw,
                scale,
                viewport,
                frame_count: 0,
            })
        }

        pub fn pointer(&mut self, event: PointerEvent) {
            if self.host.pointer(event) {
                self.pending_redraw.set(true);
            }
        }

        pub fn advance(&mut self) -> Result<usize, HeadlessError> {
            if !self.pending_redraw.replace(false) {
                return Ok(0);
            }
            if self.host.needs_layout() {
                self.host.layout(self.viewport, self.scale);
            }
            let mut renderer = RecordingRenderer::default();
            if self.host.render(&mut renderer, self.scale) {
                self.latest_frame = Some(renderer.finish());
                self.frame_count += 1;
                Ok(1)
            } else {
                Ok(0)
            }
        }

        pub fn latest_frame(&self) -> Option<&RecordedFrame> {
            self.latest_frame.as_ref()
        }

        pub fn frame_count(&self) -> usize {
            self.frame_count
        }

        pub fn click(&mut self, name: &str) -> Result<(), HeadlessError> {
            let frame = self.latest_frame.as_ref().ok_or_else(|| {
                HeadlessError::interaction(
                    "named click requires a recorded frame; call advance first".into(),
                )
            })?;
            frame.named_bounds(name)?;
            Ok(())
        }

        pub fn replace_bound(
            &mut self,
            registry: &SlateContext,
            source_name: &str,
            document: &str,
            model: &dyn ViewModel,
        ) -> Result<(), SxmlError> {
            registry
                .load_bound(source_name, document, model)
                .map(|_| ())
        }
    }

    fn normalize_viewport(
        viewport: Size<f32>,
        scale_factor: f32,
    ) -> Result<(Size<f32>, ScaleScope), HeadlessError> {
        if !scale_factor.is_finite() || scale_factor <= 0.0 {
            return Err(invalid_viewport(format!(
                "scale must be finite and positive, got {scale_factor}"
            )));
        }
        let logical_width = logical_viewport_axis(viewport.width, scale_factor, "width")?;
        let logical_height = logical_viewport_axis(viewport.height, scale_factor, "height")?;
        let pixel_width = checked_pixels(logical_width, scale_factor, "width")?;
        let pixel_height = checked_pixels(logical_height, scale_factor, "height")?;
        Ok((
            Size::new_units(logical_width, logical_height),
            ScaleScope::new(pixel_width, pixel_height, scale_factor, scale_factor),
        ))
    }

    fn logical_viewport_axis(
        length: Length<f32>,
        scale_factor: f32,
        axis: &str,
    ) -> Result<f32, HeadlessError> {
        let logical = match length {
            Length::Pixels(value) => value / scale_factor,
            Length::Units(value) => value,
            Length::Percentage(value) => {
                return Err(invalid_viewport(format!(
                    "{axis} cannot use percentage length {value}; use logical units or pixels"
                )))
            }
        };
        if !logical.is_finite() || logical <= 0.0 {
            return Err(invalid_viewport(format!(
                "{axis} must resolve to a finite positive logical length, got {logical}"
            )));
        }
        Ok(logical)
    }

    fn checked_pixels(logical: f32, scale_factor: f32, axis: &str) -> Result<usize, HeadlessError> {
        let pixels = (logical * scale_factor).round();
        if !pixels.is_finite() || pixels < 1.0 || pixels >= usize::MAX as f32 {
            return Err(invalid_viewport(format!(
                "{axis} resolves to an unsupported drawable size of {pixels} pixels"
            )));
        }
        Ok(pixels as usize)
    }

    fn invalid_viewport(reason: String) -> HeadlessError {
        HeadlessError::InvalidViewport { reason }
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn rounded_usize_limit_is_not_a_supported_drawable_size() {
            let error = checked_pixels(usize::MAX as f32, 1.0, "width").unwrap_err();
            assert!(error.to_string().contains("unsupported drawable size"));
        }
    }
}

#[cfg(feature = "headless-test")]
pub use headless::*;
