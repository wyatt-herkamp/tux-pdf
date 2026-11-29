macro_rules! operation_keys {
    (
        $(
            $(#[$docs:meta])*
            $variant:ident => $value:literal
        ),*
    ) => {
        operation_keys! {
            OperationKeys => { $(
                $(#[$docs])*
                $variant => $value
            ),*
            }
        }
    };

    (
       $key_group_name:ident => {
        $(
            $(#[$docs:meta])*
            $variant:ident => $value:literal
        ),*
    }
    ) => {
        /// PDF content-stream operators. Each variant writes the operator shown in its docs.
        pub enum $key_group_name {
            $(
                $(#[$docs])*
                $variant
            ),*
        }
        impl crate::graphics::ops::OperationKeyType for $key_group_name {
            fn key(&self) -> &str {
                match self {
                    $(
                        $key_group_name::$variant => $value,
                    )*
                }
            }
        }
        impl AsRef<str> for $key_group_name {
            fn as_ref(&self) -> &str {
                match self {
                    $(
                        $key_group_name::$variant => $value,
                    )*
                }
            }
        }
    };
}
pub(crate) use operation_keys;
use tux_pdf_low::{content::Operation, types::Object};
/// A PDF content-stream operator such as `q`, `cm`, or `Tj`.
pub trait OperationKeyType {
    /// The operator as written in the content stream.
    fn key(&self) -> &str;
    /// Builds an operation with this operator and the given operands.
    #[inline(always)]
    fn to_operation(&self, operands: Vec<Object>) -> Operation {
        Operation::new(self.key(), operands)
    }
    /// Builds an operation with this operator and no operands.
    #[inline(always)]
    fn no_operand(&self) -> Operation {
        Operation::new(self.key(), vec![])
    }
}
operation_keys!(
    /// Save Graphics State
    SaveGraphicsState => "q",
    /// Restore Graphics State
    RestoreGraphicsState => "Q",
    /// Set Line Width
    SetLineWidth => "w",
    /// Set Line Dash Pattern
    SetLineDash => "d",
    /// Current Transformation Matrix
    CurrentTransformationMatrix => "cm",
    /// Render a xobject
    PaintXObject => "Do",
    /// Set Graphics State Parameters from an `ExtGState` resource
    SetGraphicsState => "gs",
    /// Begin a marked-content sequence with a property list (used for optional-content layers)
    BeginLayer => "BDC",
    /// Begin a marked-content sequence
    BeginMarkedContent => "BMC",
    /// End a marked-content sequence started by `BDC` or `BMC`
    EndSection => "EMC"
);
