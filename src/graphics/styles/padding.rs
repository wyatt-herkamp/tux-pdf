use std::ops::Add;

use crate::units::Pt;
/// Space between an item's border and its content, per side. A side that is `None` has no padding.
#[derive(Debug, Default, PartialEq, Clone, Copy)]
pub struct Padding<U = Pt> {
    /// Left padding.
    pub left: Option<U>,
    /// Right padding.
    pub right: Option<U>,
    /// Top padding.
    pub top: Option<U>,
    /// Bottom padding.
    pub bottom: Option<U>,
}
impl<U> Padding<U> {
    /// Sets all four sides.
    pub fn new(left: U, right: U, top: U, bottom: U) -> Self {
        Self {
            left: Some(left),
            right: Some(right),
            top: Some(top),
            bottom: Some(bottom),
        }
    }
    /// Uses the same padding on every side.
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
    /// Sets the left and right padding to the same value.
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
    /// Sets the left and right padding.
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
    /// Sets the top and bottom padding to the same value.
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
    /// Returns `top + bottom`, treating a missing side as zero, or `None` if both are missing.
    pub fn vertical_value(&self) -> Option<U>
    where
        U: Copy + Add<Output = U>,
    {
        super::add_two_optional(self.top, self.bottom)
    }
}
