use crate::data::Length;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Size<T> {
    pub width: Length<T>,
    pub height: Length<T>,
}

impl<T> Default for Size<T>
where
    T: Default,
{
    fn default() -> Self {
        Size {
            width: Length::Pixels(T::default()),
            height: Length::Pixels(T::default()),
        }
    }
}

impl<T> Size<T> {
    pub fn new_pixels(width: T, height: T) -> Self {
        Size {
            width: Length::Pixels(width),
            height: Length::Pixels(height),
        }
    }
    pub fn new_units(width: T, height: T) -> Self {
        Size {
            width: Length::Units(width),
            height: Length::Units(height),
        }
    }
    pub fn new_percentage(width: T, height: T) -> Self {
        Size {
            width: Length::Percentage(width),
            height: Length::Percentage(height),
        }
    }
}
