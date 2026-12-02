use crate::color::Color;
use crate::data::{Length, Scalable, ScaleScope, Size};
use crate::sxml::parser::SlateContext;
use std::error::Error;
use std::fmt::{Display, Formatter};
#[cfg(feature = "skia-gl")]
use winit::event_loop::ActiveEventLoop;
#[cfg(feature = "skia-gl")]
use winit::window::WindowId;

#[cfg(feature = "skia-gl")]
pub trait RenderSurface: Renderer {
    fn create(event_loop: &ActiveEventLoop) -> Result<Box<Self>, Box<dyn Error>>
    where
        Self: Sized;

    fn window_id(&self) -> WindowId;
    fn drawable_size(&self) -> (u32, u32) {
        (0, 0)
    }
    /// Dimensions used during creation, including a deferred zero-sized drawable.
    fn initial_drawable_size(&self) -> (u32, u32) {
        self.drawable_size()
    }
    fn scale_factor(&self) -> f32 {
        1.0
    }
    fn request_redraw(&self) {}
    fn resize(&mut self, _width: u32, _height: u32) -> Result<(), Box<dyn Error>> {
        Ok(())
    }
    fn start_rendering(&mut self) -> Result<(), Box<dyn Error>>;
    fn renderer(&mut self) -> &mut dyn Renderer;
    fn finish_rendering(&mut self) -> Result<(), Box<dyn Error>>;
    /// Release graphics resources before dropping the native window.
    fn close(&mut self) -> Result<(), Box<dyn Error>> {
        Ok(())
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SurfaceOperation {
    CreateSurface,
    ResizeSurface,
    PresentFrame,
    CloseSurface,
}

#[derive(Debug)]
pub struct SurfaceError {
    operation: SurfaceOperation,
    cause: Box<dyn Error>,
}

impl SurfaceError {
    pub fn new(operation: SurfaceOperation, cause: Box<dyn Error>) -> Self {
        Self { operation, cause }
    }

    pub fn operation(&self) -> SurfaceOperation {
        self.operation
    }
}

impl Display for SurfaceError {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        match self.operation {
            SurfaceOperation::CreateSurface => write!(
                f,
                "Couldn't create the drawing surface. {}. Run the example again to retry.",
                self.cause
            ),
            SurfaceOperation::ResizeSurface => {
                write!(f, "Couldn't resize the drawing surface. {}.", self.cause)
            }
            SurfaceOperation::PresentFrame => write!(
                f,
                "Couldn't present the frame. {}. Run the example again to retry.",
                self.cause
            ),
            SurfaceOperation::CloseSurface => {
                write!(f, "Couldn't close the drawing surface. {}.", self.cause)
            }
        }
    }
}

impl Error for SurfaceError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        Some(self.cause.as_ref())
    }
}

pub trait Renderer {
    // fn draw_rectangle<TX, TY, TWidth, THeight>(
    //     &mut self,
    //     scale: ScaleScope,
    //     x: TX,
    //     y: TY,
    //     width: TWidth,
    //     height: THeight,
    //     fill: Color,
    // ) where
    //     TX: ToPixels<f32>,
    //     TY: ToPixels<f32>,
    //     TWidth: ToPixels<f32>,
    //     THeight: ToPixels<f32>;
    // fn translate<TX, TY>(&mut self, scale: ScaleScope, x: TX, y: TY)
    // where
    //     TX: ToPixels<f32>,
    //     TY: ToPixels<f32>;

    fn draw_rectangle(
        &mut self,
        scale: ScaleScope,
        x: Length<f32>,
        y: Length<f32>,
        width: Length<f32>,
        height: Length<f32>,
        fill: Color,
    );
    /// Optional single-line text primitive. Rectangle-only renderers can omit it.
    /// The origin is a left edge and baseline in logical units.
    fn draw_text(
        &mut self,
        _scale: ScaleScope,
        _text: &str,
        _x: f32,
        _baseline: f32,
        _color: Color,
    ) {
    }

    /// Records a component's arranged logical bounds for opt-in headless inspection.
    #[cfg(feature = "headless-test")]
    fn record_named_bounds(&mut self, _name: &str, _x: f32, _y: f32, _width: f32, _height: f32) {}

    fn translate(&mut self, scale: ScaleScope, x: Length<f32>, y: Length<f32>);
}

pub trait Visual {
    fn draw(&self, renderer: &mut dyn Renderer, scale_scope: ScaleScope);
}

pub trait ContextRegisterable {
    fn register(context: &mut SlateContext);
}

/// Pointer coordinates are logical units relative to the receiving component.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum PointerEvent {
    Move(f32, f32),
    PrimaryDown(f32, f32),
    PrimaryUp(f32, f32),
    Leave,
    Cancel,
}

impl PointerEvent {
    pub fn relative_to(self, x: f32, y: f32) -> Self {
        match self {
            Self::Move(px, py) => Self::Move(px - x, py - y),
            Self::PrimaryDown(px, py) => Self::PrimaryDown(px - x, py - y),
            Self::PrimaryUp(px, py) => Self::PrimaryUp(px - x, py - y),
            other => other,
        }
    }
}

pub trait Component {
    /// Returns true when input changed this component's visible appearance.
    fn pointer(&mut self, _event: PointerEvent) -> bool {
        false
    }

    /// # Description
    /// Measures the size in layout required to render this.
    ///
    /// # Parameters
    /// - **available**: The available size that this element can give to child elements. Infinity may
    ///                  be passed so that the element can size to whatever content is available.
    ///
    /// # Returns
    /// The size in layout this element needs, including its child elements.
    ///
    /// # Remarks
    /// This method is called first in the chain of methods to determine which size a component
    /// actually does require for rendering.
    /// To implement this behavior, you have to:
    /// 1. Iterate the elements, taking part in the layout process, and call measure on all of them
    /// 2. Compute the components desired size, based upon the measurements of the child components
    ///    and the components own needs.
    ///
    /// The return value of this method should always be the full, desired size of this component,
    /// which then becomes the measure input for a parent component of this component. This process
    /// will bubble up until the root element is reached.
    ///
    /// If a child component return a larger size than passed in as *available*, it indicates that
    /// the child component needs more space. This may be handled by your implementation (eg.
    /// by introducing a scroll bar).
    ///
    /// # Note to implementors
    /// Make sure to always call every *measure* of every child!
    fn measure(&self, available: Size<f32>, scale: ScaleScope) -> Size<f32>;

    /// # Description
    /// Positions child elements and determines a final size for this element.
    ///
    /// # Parameters
    /// - **given**: The final size this control is given to arrange itself and its children.
    ///              Infinity may be passed to indicate eg. a scroll area.
    ///
    /// # Returns
    /// The actual size used.
    /// This value may be less than *given* in which case the calling component has to arrange this
    /// as it desires.
    ///
    /// # Remarks
    /// This method may never exceed the *given* size in any way.
    /// A renderer may clip to the available size and, from layout perspective, the control has
    /// been assigned the size passed in *given*.
    ///
    /// # Note to implementors
    /// Make sure to always call every *arrange* of every child!
    fn arrange(&mut self, given: Size<f32>, scale: ScaleScope) -> Size<f32>;

    /// # Description
    /// Handles the rendering of the components visuals.
    ///
    /// # Parameters
    /// - **dispatch**: Callback for rendering a visual.
    ///
    /// # Remarks
    /// This is the final method called by the renderer. It may be called multiple times
    /// and independent of any other methods. Everything in here must be final and should be
    /// rendered from cached values, completing as fast as possible.
    /// No logic is to be put in here. Make sure to calculate everything in eg. *arrange*.
    ///
    /// # Note to implementors
    /// With this must be fast, i, the doc author, do mean that this must be fast.
    /// This is the "rendering loop".
    fn render(&self, renderer: &mut dyn Renderer, scale: ScaleScope);
}

/// Optional construction and mutation hooks for declarative loaders.
pub trait DeclarativeComponent: Component {
    fn create_new_boxed() -> Box<dyn DeclarativeComponent>
    where
        Self: Sized;
    fn can_set_text(&self) -> bool;
    fn set_text(&mut self, text: String) -> Result<(), Box<dyn Error>>;
    fn can_add_child(&self) -> bool;
    fn add_child(&mut self, child: Box<dyn DeclarativeComponent>) -> Result<(), Box<dyn Error>>;
}
