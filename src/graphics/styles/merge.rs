/// Layers one style over another.
///
/// Values set on `other` replace the values on `self`; values `other` leaves unset keep
/// whatever `self` had.
pub trait Merge<Rhs = Self> {
    /// Layers `other` on top of `self`.
    fn merge(&mut self, other: Rhs);

    /// Layers `other` on top of `self` if it is `Some`.
    fn merge_with_option(&mut self, other: Option<Rhs>) {
        if let Some(other) = other {
            self.merge(other);
        }
    }
    /// Returns a copy of `self` with `other` layered on top, if it is `Some`.
    fn merge_with_option_into_new(&self, other: Option<Rhs>) -> Self
    where
        Self: Clone,
    {
        let mut new = self.clone();
        new.merge_with_option(other);
        new
    }
    /// Returns a copy of `self` with `other` layered on top.
    fn merge_into_new(&self, other: Rhs) -> Self
    where
        Self: Clone,
    {
        let mut new = self.clone();
        new.merge(other);
        new
    }
}

impl<'a, T> Merge<&'a T> for T
where
    T: Merge + Clone,
{
    fn merge(&mut self, other: &'a T) {
        self.merge(other.clone());
    }
}

/// Implements [`Merge`] for a struct whose fields are all `Option`s.
macro_rules! impl_option_merge {
    ($ty:ty { $($field:ident),+ $(,)? }) => {
        impl $crate::graphics::styles::Merge for $ty {
            fn merge(&mut self, other: Self) {
                $(
                    if other.$field.is_some() {
                        self.$field = other.$field;
                    }
                )+
            }
        }
    };
}
pub(crate) use impl_option_merge;
