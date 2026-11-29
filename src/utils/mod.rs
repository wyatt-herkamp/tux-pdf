pub mod random;
/// Implements From<&T> for Y where T: Into<Y> and T: Copy
macro_rules! copy_into {
    (
        $type:ty => $target:ty
    ) => {
        impl std::convert::From<&$type> for $target {
            fn from(value: &$type) -> Self {
                (*value).into()
            }
        }
    };
}

pub(crate) use copy_into;

pub(crate) use crate::graphics::styles::Merge;
pub trait IsEmpty {
    fn is_empty(&self) -> bool;
}

impl<T> IsEmpty for Option<T> {
    fn is_empty(&self) -> bool {
        self.is_none()
    }
}
impl<T> IsEmpty for Vec<T> {
    fn is_empty(&self) -> bool {
        self.is_empty()
    }
}
impl IsEmpty for String {
    fn is_empty(&self) -> bool {
        String::is_empty(self)
    }
}
impl IsEmpty for &str {
    fn is_empty(&self) -> bool {
        str::is_empty(self)
    }
}

macro_rules! strum_into_name {
    (
        $enum_ty:ty
    ) => {
        impl From<$enum_ty> for tux_pdf_low::types::Object {
            fn from(value: $enum_ty) -> Self {
                tux_pdf_low::types::Object::name(value.to_string())
            }
        }
    };
}
pub(crate) use strum_into_name;
