use crate::data::Length;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Rectangle<T> {
    pub x: Length<T>,
    pub y: Length<T>,
    pub width: Length<T>,
    pub height: Length<T>,
}

impl<T> Default for Rectangle<T>
where
    T: Default,
{
    fn default() -> Self {
        Rectangle {
            x: Length::Pixels(T::default()),
            y: Length::Pixels(T::default()),
            width: Length::Pixels(T::default()),
            height: Length::Pixels(T::default()),
        }
    }
}

impl<T> Rectangle<T> {
    pub fn new_pixels(x: T, y: T, width: T, height: T) -> Self {
        Rectangle {
            x: Length::Pixels(x),
            y: Length::Pixels(y),
            width: Length::Pixels(width),
            height: Length::Pixels(height),
        }
    }
    pub fn new_units(x: T, y: T, width: T, height: T) -> Self {
        Rectangle {
            x: Length::Units(x),
            y: Length::Units(y),
            width: Length::Units(width),
            height: Length::Units(height),
        }
    }
    pub fn new_percentage(x: T, y: T, width: T, height: T) -> Self {
        Rectangle {
            x: Length::Percentage(x),
            y: Length::Percentage(y),
            width: Length::Percentage(width),
            height: Length::Percentage(height),
        }
    }
}
