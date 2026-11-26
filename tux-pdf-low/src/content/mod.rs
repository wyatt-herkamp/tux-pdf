//! Content stream operations.
use crate::types::{Object, PdfObjectType, PdfType};
/// A single content stream operation: its operands followed by the operator, such as
/// `/F1 12 Tf`.
#[derive(Debug, Clone, PartialEq)]
pub struct Operation<Obj: PdfObjectType = Object, Op: AsRef<[u8]> = String> {
    /// The operator, such as `Tf` or `re`.
    pub operation: Op,
    /// The operands, written before the operator.
    pub arguments: Vec<Obj>,
}
impl Operation {
    /// Creates an operation with the given operator and operands.
    pub fn new(operation: impl Into<String>, arguments: Vec<Object>) -> Self {
        Self {
            operation: operation.into(),
            arguments,
        }
    }

    /// Creates an operation that takes no operands, such as `BT` or `q`.
    pub fn new_empty(operation: impl Into<String>) -> Self {
        Self {
            operation: operation.into(),
            arguments: Vec::new(),
        }
    }
}
impl PdfType for Operation {
    fn write<W>(self, writer: &mut W) -> Result<(), crate::LowTuxPdfError>
    where
        W: std::io::Write,
    {
        let Self {
            operation,
            arguments,
        } = self;
        for operand in arguments {
            operand.encode(writer)?;
            writer.write_all(b" ")?;
        }
        writer.write_all(operation.as_ref())?;
        Ok(())
    }
    fn write_borrowed<W>(&self, writer: &mut W) -> Result<(), crate::LowTuxPdfError>
    where
        W: std::io::Write,
    {
        let Self {
            operation,
            arguments,
        } = self;
        for operand in arguments {
            operand.encode_borrowed(writer)?;
            writer.write_all(b" ")?;
        }
        writer.write_all(operation.as_ref())?;
        Ok(())
    }
}

impl PdfType for Vec<Operation> {
    fn write<W>(self, writer: &mut W) -> Result<(), crate::LowTuxPdfError>
    where
        W: std::io::Write,
    {
        let mut first_operation = true;
        for operation in self {
            if first_operation {
                first_operation = false;
            } else {
                writer.write_all(b"\n")?;
            }
            operation.write(writer)?;
        }
        Ok(())
    }

    fn write_borrowed<W>(&self, writer: &mut W) -> Result<(), crate::LowTuxPdfError>
    where
        W: std::io::Write,
    {
        let mut first_operation = true;
        for operation in self.iter() {
            if first_operation {
                first_operation = false;
            } else {
                writer.write_all(b"\n")?;
            }
            operation.write_borrowed(writer)?;
        }
        Ok(())
    }
}
