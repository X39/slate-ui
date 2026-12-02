#[cfg(any(test, feature = "derive"))]
extern crate self as slate_ui;

pub mod abstraction;
pub mod color;
pub mod components;
pub mod data;
pub mod mvvm;
pub mod sxml;
pub use mvvm::{Command, DisplayProperty, Member, Observable, Subscription, ViewModel};
#[cfg(feature = "derive")]
pub use slate_ui_derive::ViewModel;
pub mod visuals;
#[cfg(any(feature = "skia-gl", feature = "headless-test"))]
mod view_host;

#[cfg(feature = "headless-test")]
pub use view_host::{
    DrawRecord, HeadlessError, HeadlessFixture, LogicalRect, RecordedFrame, RecordedRectangle,
    RecordedText, RecordingRenderer,
};

#[cfg(feature = "skia-gl")]
pub mod application;
#[cfg(feature = "skia-gl")]
pub mod renderers;
#[cfg(feature = "skia-gl")]
pub mod window;

pub use abstraction::{Component, DeclarativeComponent, Renderer, SurfaceError, SurfaceOperation};
pub use color::Color;
pub use abstraction::PointerEvent;
pub use data::{Length, Rectangle, ScaleScope, Size};
