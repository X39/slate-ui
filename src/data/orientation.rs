#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Orientation {
    /// # Description
    /// Something is oriented horizontally
    ///
    /// # Example
    /// ```text
    /// --------
    /// ```
    Horizontal,

    /// # Description
    /// Something is oriented vertically
    ///
    /// # Example
    /// ```text
    /// |
    /// |
    /// |
    /// |
    /// ```
    Vertical,
}
