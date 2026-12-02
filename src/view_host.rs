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
    use crate::sxml::parser::{BoundView, SlateContext, SxmlError};
    use crate::{Color, Length, PointerEvent, Renderer, ScaleScope, Size, ViewModel};
    use std::cell::Cell;
    use std::collections::BTreeMap;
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
        named_bounds: BTreeMap<String, Option<LogicalRect>>,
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
            if name.trim().is_empty() {
                return Err(HeadlessError::interaction(format!(
                    "named control lookup requires a non-empty name; {}",
                    self.summary()
                )));
            }
            match self.named_bounds.get(name) {
                Some(Some(bounds)) => Ok(*bounds),
                Some(None) => Err(HeadlessError::interaction(format!(
                    "named control '{name}' is ambiguous because the frame contains duplicates; available names: {:?}; {}",
                    self.available_names().collect::<Vec<_>>(),
                    self.summary()
                ))),
                None => Err(HeadlessError::interaction(format!(
                    "named control '{name}' was not found; available names: {:?}; {}",
                    self.available_names().collect::<Vec<_>>(),
                    self.summary()
                ))),
            }
        }

        pub fn available_names(&self) -> impl Iterator<Item = &str> {
            self.named_bounds.keys().map(String::as_str)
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
                "frame(records={}, texts={texts:?}, names={:?}, duplicate_names={:?})",
                self.records.len(),
                self.available_names().collect::<Vec<_>>(),
                self.named_bounds
                    .iter()
                    .filter_map(|(name, bounds)| bounds.is_none().then_some(name.as_str()))
                    .collect::<Vec<_>>()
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
        named_bounds: BTreeMap<String, Option<LogicalRect>>,
        records: Vec<DrawRecord>,
        offset_x: f32,
        offset_y: f32,
    }

    impl RecordingRenderer {
        /// Completes this recording and returns its ordered, inspectable frame.
        pub fn finish(self) -> RecordedFrame {
            RecordedFrame {
                named_bounds: self.named_bounds,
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

        fn record_named_bounds(&mut self, name: &str, x: f32, y: f32, width: f32, height: f32) {
            let bounds = LogicalRect {
                x: self.offset_x + x,
                y: self.offset_y + y,
                width,
                height,
            };
            self.named_bounds
                .entry(name.to_owned())
                .and_modify(|existing| *existing = None)
                .or_insert(Some(bounds));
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
            Ok(Self::mount_view(view, viewport, scale))
        }

        /// Mount a prepared view, such as a view built from generated SXML.
        pub fn mount_bound(
            view: BoundView,
            viewport: Size<f32>,
            scale_factor: f32,
        ) -> Result<Self, HeadlessError> {
            let (viewport, scale) = normalize_viewport(viewport, scale_factor)?;
            Ok(Self::mount_view(view, viewport, scale))
        }

        fn mount_view(view: BoundView, viewport: Size<f32>, scale: ScaleScope) -> Self {
            let pending_redraw = Rc::new(Cell::new(true));
            let wake_pending = pending_redraw.clone();
            let mut host = ViewHost::new();
            host.mount_bound(view, false, move |_| wake_pending.set(true));
            host.layout(viewport, scale);
            Self {
                host,
                latest_frame: None,
                pending_redraw,
                scale,
                viewport,
                frame_count: 0,
            }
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
            let bounds = frame.named_bounds(name)?;
            validate_click_bounds(name, bounds, self.viewport)?;
            let x = bounds.x + bounds.width / 2.0;
            let y = bounds.y + bounds.height / 2.0;
            self.pointer(PointerEvent::Move(x, y));
            self.pointer(PointerEvent::PrimaryDown(x, y));
            self.pointer(PointerEvent::PrimaryUp(x, y));
            Ok(())
        }

        pub fn replace_bound(
            &mut self,
            registry: &SlateContext,
            source_name: &str,
            document: &str,
            model: &dyn ViewModel,
        ) -> Result<(), SxmlError> {
            self.pointer(PointerEvent::Cancel);
            let candidate = registry.load_bound(source_name, document, model)?;
            let wake_pending = self.pending_redraw.clone();
            self.host
                .mount_bound(candidate, false, move |_| wake_pending.set(true));
            self.host.layout(self.viewport, self.scale);
            self.latest_frame = None;
            self.pending_redraw.set(true);
            Ok(())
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

    fn validate_click_bounds(
        name: &str,
        bounds: LogicalRect,
        viewport: Size<f32>,
    ) -> Result<(), HeadlessError> {
        let Length::Units(viewport_width) = viewport.width else {
            unreachable!("headless viewport is normalized to logical units")
        };
        let Length::Units(viewport_height) = viewport.height else {
            unreachable!("headless viewport is normalized to logical units")
        };
        if ![
            bounds.x,
            bounds.y,
            bounds.width,
            bounds.height,
            viewport_width,
            viewport_height,
        ]
        .iter()
        .all(|value| value.is_finite())
            || bounds.width <= 0.0
            || bounds.height <= 0.0
            || bounds.x < 0.0
            || bounds.y < 0.0
            || bounds.x + bounds.width > viewport_width
            || bounds.y + bounds.height > viewport_height
        {
            return Err(HeadlessError::interaction(format!(
                "named control '{name}' has unusable logical bounds {bounds:?} for viewport {viewport_width}x{viewport_height}"
            )));
        }
        Ok(())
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
        use crate::sxml::parser::SlateContext;
        use crate::{Component, Member, Observable, ViewModel};
        use std::cell::Cell;

        #[test]
        fn rounded_usize_limit_is_not_a_supported_drawable_size() {
            let error = checked_pixels(usize::MAX as f32, 1.0, "width").unwrap_err();
            assert!(error.to_string().contains("unsupported drawable size"));
        }

        #[test]
        fn invalid_viewport_inputs_are_rejected_before_mount() {
            for (viewport, scale) in [
                (Size::new_units(0.0, 10.0), 1.0),
                (Size::new_units(f32::NAN, 10.0), 1.0),
                (Size::new_units(10.0, f32::INFINITY), 1.0),
                (Size::new_units(10.0, 10.0), 0.0),
                (Size::new_units(10.0, 10.0), f32::NAN),
                (Size::new_percentage(1.0, 1.0), 1.0),
                (Size::new_units(usize::MAX as f32, 10.0), 1.0),
            ] {
                assert!(normalize_viewport(viewport, scale).is_err());
            }
        }

        #[test]
        fn recorder_preserves_draw_order_and_applies_logical_translation_to_names() {
            let scale = ScaleScope::new(200, 100, 2.0, 2.0);
            let mut recorder = RecordingRenderer::default();
            recorder.translate(scale, Length::Units(10.0), Length::Units(20.0));
            recorder.record_named_bounds("control", 1.0, 2.0, 3.0, 4.0);
            recorder.draw_rectangle(
                scale,
                Length::Pixels(4.0),
                Length::Pixels(6.0),
                Length::Pixels(8.0),
                Length::Pixels(10.0),
                Color::WHITE,
            );
            recorder.draw_text(scale, "label", 5.0, 6.0, Color::BLACK);
            let frame = recorder.finish();

            assert_eq!(
                frame.named_bounds("control").unwrap(),
                LogicalRect {
                    x: 11.0,
                    y: 22.0,
                    width: 3.0,
                    height: 4.0,
                }
            );
            assert_eq!(
                frame.records(),
                [
                    DrawRecord::Rectangle(RecordedRectangle {
                        x: 12.0,
                        y: 23.0,
                        width: 4.0,
                        height: 5.0,
                        fill: Color::WHITE,
                    }),
                    DrawRecord::Text(RecordedText {
                        text: "label".into(),
                        x: 15.0,
                        baseline: 26.0,
                        color: Color::BLACK,
                    }),
                ]
            );
        }

        #[test]
        fn missing_and_duplicate_names_are_actionable_and_never_ambiguous() {
            let mut recorder = RecordingRenderer::default();
            recorder.record_named_bounds("duplicate", 0.0, 0.0, 1.0, 1.0);
            recorder.record_named_bounds("other", 1.0, 1.0, 1.0, 1.0);
            recorder.record_named_bounds("duplicate", 2.0, 2.0, 1.0, 1.0);
            let frame = recorder.finish();

            let duplicate = frame.named_bounds("duplicate").unwrap_err().to_string();
            assert!(duplicate.contains("ambiguous"));
            assert!(duplicate.contains("duplicate"));
            assert!(duplicate.contains("other"));
            let missing = frame.named_bounds("missing").unwrap_err().to_string();
            assert!(missing.contains("not found"));
            assert!(missing.contains("duplicate"));
            assert!(missing.contains("other"));
            assert!(frame
                .named_bounds("")
                .unwrap_err()
                .to_string()
                .contains("non-empty"));
        }

        #[test]
        fn click_geometry_must_be_finite_positive_and_inside_the_viewport() {
            let viewport = Size::new_units(10.0, 10.0);
            for bounds in [
                LogicalRect {
                    x: f32::NAN,
                    y: 0.0,
                    width: 1.0,
                    height: 1.0,
                },
                LogicalRect {
                    x: -1.0,
                    y: 0.0,
                    width: 1.0,
                    height: 1.0,
                },
                LogicalRect {
                    x: 0.0,
                    y: 0.0,
                    width: 0.0,
                    height: 1.0,
                },
                LogicalRect {
                    x: 9.5,
                    y: 0.0,
                    width: 1.0,
                    height: 1.0,
                },
            ] {
                let error = validate_click_bounds("target", bounds, viewport).unwrap_err();
                assert!(error.to_string().contains("unusable logical bounds"));
            }
        }

        struct RenderDirtyModel {
            value: Observable<i32>,
        }

        impl ViewModel for RenderDirtyModel {
            fn resolve(&self, name: &str) -> Option<Member> {
                (name == "value").then(|| Member::Property(Rc::new(self.value.clone())))
            }
        }

        struct RenderDirty {
            value: Observable<i32>,
            changed: Cell<bool>,
        }

        impl Component for RenderDirty {
            fn measure(&self, available: Size<f32>, _: ScaleScope) -> Size<f32> {
                available
            }

            fn arrange(&mut self, given: Size<f32>, _: ScaleScope) -> Size<f32> {
                given
            }

            fn render(&self, _: &mut dyn Renderer, _: ScaleScope) {
                if !self.changed.replace(true) {
                    self.value.set(1);
                }
            }
        }

        #[test]
        fn render_time_invalidation_is_carried_to_the_next_explicit_advance() {
            let model = RenderDirtyModel {
                value: Observable::new(0),
            };
            let rendered_value = model.value.clone();
            let mut registry = SlateContext::new();
            registry.register_bound_factory("urn:test", "Probe", move |element, bindings| {
                let property = element
                    .take_property("", "Value")
                    .ok_or_else(|| element.token.error("Probe requires Value"))?;
                bindings.property(&property, "Probe.Value")?;
                Ok(Box::new(RenderDirty {
                    value: rendered_value.clone(),
                    changed: Cell::new(false),
                }))
            });
            let mut fixture = HeadlessFixture::mount(
                &registry,
                "probe.sxml",
                "<Probe xmlns=\"urn:test\" Value=\"{Binding value}\"/>",
                &model,
                Size::new_units(10.0, 10.0),
                1.0,
            )
            .unwrap();

            assert_eq!(fixture.advance().unwrap(), 1);
            assert_eq!(model.value.get(), 1);
            assert_eq!(fixture.advance().unwrap(), 1);
            assert_eq!(fixture.advance().unwrap(), 0);
        }
    }
}

#[cfg(feature = "headless-test")]
pub use headless::*;
