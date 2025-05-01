use crate::data::{Length, Orientation, Size};

#[derive(Debug, Clone, Copy, Default)]
pub struct ScaleScope {
    px_width: usize,
    px_height: usize,
    ppc_width: f32,
    ppc_height: f32,
}


impl ScaleScope {
    pub fn new(px_width: usize, px_height: usize, ppc_width: f32, ppc_height: f32) -> Self {
        Self {
            px_width,
            px_height,
            ppc_width,
            ppc_height,
        }
    }

    pub fn derive(self, px_width: usize, px_height: usize) -> Self {
        Self {
            px_width,
            px_height,
            ppc_width: self.ppc_width,
            ppc_height: self.ppc_height,
        }
    }

    pub fn to_pixels<TValue, TResult>(self, value: TValue, orientation: Orientation) -> TResult
    where
        TValue: Scalable<TResult>,
    {
        match orientation {
            Orientation::Horizontal => value.to_pixels(self.px_width, self.ppc_width),
            Orientation::Vertical => value.to_pixels(self.px_height, self.ppc_height),
        }
    }

    pub fn to_pixels_horizontal<TValue, TResult>(self, value: TValue) -> TResult
    where
        TValue: Scalable<TResult>,
    {
        self.to_pixels(value, Orientation::Horizontal)
    }

    pub fn to_pixels_vertical<TValue, TResult>(self, value: TValue) -> TResult
    where
        TValue: Scalable<TResult>,
    {
        self.to_pixels(value, Orientation::Vertical)
    }


    pub(crate) fn to_units<TValue, TResult>(&self, value: TValue, orientation: Orientation) -> TResult
    where
        TValue: Scalable<TResult>,{
        match orientation {
            Orientation::Horizontal => value.to_units(self.px_width, self.ppc_width),
            Orientation::Vertical => value.to_units(self.px_height, self.ppc_height),
        }
    }

    pub fn to_units_horizontal<TValue, TResult>(self, value: TValue) -> TResult
    where
        TValue: Scalable<TResult>,
    {
        self.to_units(value, Orientation::Horizontal)
    }

    pub fn to_units_vertical<TValue, TResult>(self, value: TValue) -> TResult
    where
        TValue: Scalable<TResult>,
    {
        self.to_units(value, Orientation::Vertical)
    }


    pub(crate) fn to_percentage<TValue, TResult>(&self, value: TValue, orientation: Orientation) -> TResult
    where
        TValue: Scalable<TResult>,{
        match orientation {
            Orientation::Horizontal => value.to_percentage(self.px_width, self.ppc_width),
            Orientation::Vertical => value.to_percentage(self.px_height, self.ppc_height),
        }
    }

    pub fn to_percentage_horizontal<TValue, TResult>(self, value: TValue) -> TResult
    where
        TValue: Scalable<TResult>,
    {
        self.to_percentage(value, Orientation::Horizontal)
    }

    pub fn to_percentage_vertical<TValue, TResult>(self, value: TValue) -> TResult
    where
        TValue: Scalable<TResult>,
    {
        self.to_percentage(value, Orientation::Vertical)
    }
}

pub trait Scalable<T> {
    fn to_pixels(self, px: usize, ppc: f32) -> T;
    fn to_units(self, px: usize, ppc: f32) -> T;
    fn to_percentage(self, px: usize, ppc: f32) -> T;
}

impl<T> Scalable<T> for Length<f32>
where
    T: From<f32>,
{
    fn to_pixels(self, px: usize, ppc: f32) -> T {
        match self {
            Length::Pixels(v) => v.round().into(),
            Length::Units(v) => (v * ppc).round().into(),
            Length::Percentage(v) => (v * px as f32).round().into(),
        }
    }

    fn to_units(self, px: usize, ppc: f32) -> T {
        match self {
            Length::Pixels(v) => (v / ppc).round().into(),
            Length::Units(v) => v.into(),
            Length::Percentage(v) => (v * px as f32 / ppc).into(),
        }
    }
    fn to_percentage(self, px: usize, ppc: f32) -> T {
        match self {
            Length::Pixels(p) => (p / px as f32).into(),
            Length::Units(u) => ((u * ppc) / px as f32).into(),
            Length::Percentage(p) => p.into(),
        }
    }
}


impl<T> Scalable<T> for Length<usize>
where
    T: From<usize>,
{
    fn to_pixels(self, px: usize, ppc: f32) -> T {
        match self {
            Length::Pixels(v) => v.into(),
            Length::Units(v) => ((v as f32 * ppc) as usize).into(),
            Length::Percentage(v) => ((v as f32 * px as f32) as usize).into(),
        }
    }

    fn to_units(self, px: usize, ppc: f32) -> T {
        match self {
            Length::Pixels(v) => ((v as f32 / ppc) as usize).into(),
            Length::Units(v) => v.into(),
            Length::Percentage(v) => ((v as f32 * px as f32 / ppc) as usize).into(),
        }
    }
    fn to_percentage(self, px: usize, ppc: f32) -> T {
        match self {
            Length::Pixels(p) => ((p as f32 / px as f32) as usize).into(),
            Length::Units(u) => (((u as f32 * ppc) / px as f32) as usize).into(),
            Length::Percentage(p) => p.into(),
        }
    }
}
