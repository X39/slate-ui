use std::ops::Add;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Length<T> {
    Pixels(T),
    Units(T),
    Percentage(T),
}
