#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Orientation {
    /// # Description
    /// Something is oriented horizontally
    ///
    /// # Example
    /// ```
    /// --------
    /// ```
    Horizontal,

    /// # Description
    /// Something is oriented vertically
    ///
    /// # Example
    /// ```
    /// |
    /// |
    /// |
    /// |
    /// ```
    Vertical,
}
