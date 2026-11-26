use std::ops::Add;

use crate::units::Pt;
/// Space outside an item's border, per side. A side that is `None` has no margin.
#[derive(Debug, Default, PartialEq, Clone, Copy)]
pub struct Margin<U = Pt> {
    /// Left margin.
    pub left: Option<U>,
    /// Right margin.
    pub right: Option<U>,
    /// Top margin.
    pub top: Option<U>,
    /// Bottom margin.
    pub bottom: Option<U>,
}
impl<U> From<Margin<U>> for (Option<U>, Option<U>, Option<U>, Option<U>) {
    fn from(margin: Margin<U>) -> (Option<U>, Option<U>, Option<U>, Option<U>) {
        (margin.left, margin.right, margin.top, margin.bottom)
    }
}
impl<U> From<Margin<U>> for (U, U, U, U)
where
    U: Default,
{
    fn from(margin: Margin<U>) -> (U, U, U, U) {
        (
            margin.left.unwrap_or_default(),
            margin.right.unwrap_or_default(),
            margin.top.unwrap_or_default(),
            margin.bottom.unwrap_or_default(),
        )
    }
}
impl<U> Margin<U> {
    /// Sets all four sides.
    pub fn new(left: U, right: U, top: U, bottom: U) -> Self {
        Self {
            left: Some(left),
            right: Some(right),
            top: Some(top),
            bottom: Some(bottom),
        }
    }
    /// Uses the same margin on every side.
    pub fn all(padding: U) -> Self
    where
        U: Copy,
    {
        Self {
            left: Some(padding),
            right: Some(padding),
            top: Some(padding),
            bottom: Some(padding),
        }
    }
    /// Sets the left and right margins to the same value.
    pub fn horizontal(horizontal: U) -> Self
    where
        U: Copy + Default,
    {
        Self {
            left: Some(horizontal),
            right: Some(horizontal),
            ..Default::default()
        }
    }
    /// Sets the left and right margins.
    pub fn left_and_right(left: U, right: U) -> Self
    where
        U: Default,
    {
        Self {
            left: Some(left),
            right: Some(right),
            ..Default::default()
        }
    }
    /// Sets the top and bottom margins to the same value.
    pub fn vertical(vertical: U) -> Self
    where
        U: Copy + Default,
    {
        Self {
            top: Some(vertical),
            bottom: Some(vertical),
            ..Default::default()
        }
    }
    /// Returns `left + right`, treating a missing side as zero, or `None` if both are missing.
    pub fn horizontal_value(&self) -> Option<U>
    where
        U: Copy + Add<Output = U>,
    {
        super::add_two_optional(self.left, self.right)
    }
    /// Returns [`horizontal_value`](Self::horizontal_value), or `default` if both sides are missing.
    pub fn horizontal_or_default(&self, default: U) -> U
    where
        U: Copy + Add<Output = U> + Default,
    {
        self.horizontal_value().unwrap_or(default)
    }
    /// Returns `top + bottom`, treating a missing side as zero, or `None` if both are missing.
    pub fn vertical_value(&self) -> Option<U>
    where
        U: Copy + Add<Output = U>,
    {
        super::add_two_optional(self.top, self.bottom)
    }
    /// Returns [`vertical_value`](Self::vertical_value), or `default` if both sides are missing.
    pub fn vertical_or_default(&self, default: U) -> U
    where
        U: Copy + Add<Output = U> + Default,
    {
        self.vertical_value().unwrap_or(default)
    }
}
