#[cfg(feature = "headless-test")]
mod headless {
    use crate::sxml::parser::{SlateContext, SxmlError};
    use crate::{Color, PointerEvent, Size, ViewModel};
    use std::fmt::{Display, Formatter};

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
    }

    #[derive(Clone, Debug, PartialEq, Eq)]
    pub struct HeadlessError {
        message: String,
    }

    impl Display for HeadlessError {
        fn fmt(&self, formatter: &mut Formatter<'_>) -> std::fmt::Result {
            formatter.write_str(&self.message)
        }
    }

    impl std::error::Error for HeadlessError {}

    pub struct HeadlessFixture {
        _root: Box<dyn crate::Component>,
        latest_frame: Option<RecordedFrame>,
    }

    impl HeadlessFixture {
        pub fn mount(
            registry: &SlateContext,
            source_name: &str,
            document: &str,
            model: &dyn ViewModel,
            _viewport: Size<f32>,
            _scale: f32,
        ) -> Result<Self, SxmlError> {
            let view = registry.load_bound(source_name, document, model)?;
            Ok(Self {
                _root: view.root,
                latest_frame: None,
            })
        }

        pub fn pointer(&mut self, _event: PointerEvent) {}

        pub fn advance(&mut self) -> Result<usize, HeadlessError> {
            Ok(0)
        }

        pub fn latest_frame(&self) -> Option<&RecordedFrame> {
            self.latest_frame.as_ref()
        }
    }
}

#[cfg(feature = "headless-test")]
pub use headless::*;
