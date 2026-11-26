//! PDF object types (PDF 1.7 §7.3) and the traits that encode them.
//!
//! [`Object`] is the dynamic representation of any PDF value. [`PdfObjectType`] is the
//! trait that encodes a value in PDF syntax.
use crate::LowTuxPdfError;
mod dictionary;
mod generic_object;
mod object_id;
mod stream;
mod string;
pub use dictionary::*;
pub use generic_object::*;
pub use object_id::*;
pub use stream::*;
pub use string::*;

/// A value that writes raw bytes into the file. Unlike [`PdfObjectType`], it is not
/// necessarily a PDF object, so headers and content operations implement it too.
pub trait PdfType {
    /// Writes the value, consuming it.
    ///
    /// # Errors
    /// Returns an error if writing to `writer` fails.
    fn write<W>(self, writer: &mut W) -> Result<(), LowTuxPdfError>
    where
        W: std::io::Write;

    /// Writes the value without consuming it.
    ///
    /// # Errors
    /// Returns an error if writing to `writer` fails.
    fn write_borrowed<W>(&self, writer: &mut W) -> Result<(), LowTuxPdfError>
    where
        W: std::io::Write;

    /// An estimate of the written size in bytes, used to preallocate buffers.
    fn size_hint(&self) -> usize {
        0
    }
    /// The exact written size in bytes, if it can be known without writing.
    fn exact_size(&mut self) -> Option<usize> {
        None
    }
    /// Writes the value into a new `Vec<u8>`.
    ///
    /// # Errors
    /// Returns an error if writing the value fails.
    fn write_to_vec(self) -> Result<Vec<u8>, LowTuxPdfError>
    where
        Self: Sized,
    {
        let mut buffer: Vec<u8> = Vec::with_capacity(self.size_hint());
        self.write(&mut buffer)?;
        Ok(buffer)
    }
}
impl PdfType for Vec<u8> {
    fn write<W>(self, writer: &mut W) -> Result<(), LowTuxPdfError>
    where
        W: std::io::Write,
    {
        writer.write_all(&self)?;
        Ok(())
    }
    fn size_hint(&self) -> usize {
        self.len()
    }
    fn exact_size(&mut self) -> Option<usize> {
        Some(self.len())
    }
    fn write_borrowed<W>(&self, writer: &mut W) -> Result<(), LowTuxPdfError>
    where
        W: std::io::Write,
    {
        writer.write_all(self)?;
        Ok(())
    }
}
/// A PDF version as `(major, minor)`, written as the `%PDF-major.minor` header. Defaults to 1.7.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PdfVersion(pub u8, pub u8);
impl From<(u8, u8)> for PdfVersion {
    fn from((major, minor): (u8, u8)) -> Self {
        Self(major, minor)
    }
}
impl Default for PdfVersion {
    fn default() -> Self {
        Self(1, 7)
    }
}
impl PdfType for PdfVersion {
    fn write<W>(self, writer: &mut W) -> Result<(), LowTuxPdfError>
    where
        W: std::io::Write,
    {
        writeln!(writer, "%PDF-{}.{}", self.0, self.1)?;
        Ok(())
    }
    fn write_borrowed<W>(&self, writer: &mut W) -> Result<(), LowTuxPdfError>
    where
        W: std::io::Write,
    {
        (*self).write(writer)
    }
    fn size_hint(&self) -> usize {
        10
    }
}
macro_rules! copy_encode {
    () => {
        fn encode_borrowed<W>(&self, writer: &mut W) -> Result<(), crate::LowTuxPdfError>
        where
            W: std::io::Write,
        {
            (*self).encode(writer)
        }
    };
}
pub(crate) use copy_encode;
/// A trait for the PDF Object Types such as Numbers, Booleans, Arrays, Dictionaries, etc.
pub trait PdfObjectType {
    /// Encodes the object in PDF syntax, consuming it.
    ///
    /// # Errors
    /// Returns an error if writing to `writer` fails.
    fn encode<W>(self, writer: &mut W) -> Result<(), LowTuxPdfError>
    where
        W: std::io::Write,
        Self: Sized;

    /// Encodes the object in PDF syntax without consuming it.
    ///
    /// # Errors
    /// Returns an error if writing to `writer` fails.
    fn encode_borrowed<W>(&self, writer: &mut W) -> Result<(), LowTuxPdfError>
    where
        W: std::io::Write;
    /// Whether whitespace is needed before this object to separate it from the previous token.
    ///
    /// Self-delimiting objects such as names, arrays, and dictionaries return false.
    fn requires_separator(&self) -> bool {
        true
    }

    /// Whether whitespace is needed after this object before the next token.
    fn requires_end_separator(&self) -> bool {
        true
    }

    /// A human-readable name of the object type, used in error messages.
    fn type_name(&self) -> &'static str {
        std::any::type_name::<Self>()
    }
}

/// The PDF `null` object.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Null;
impl PdfObjectType for Null {
    fn encode<W>(self, writer: &mut W) -> Result<(), LowTuxPdfError>
    where
        W: std::io::Write,
        Self: Sized,
    {
        writer.write_all(b"null")?;
        Ok(())
    }

    copy_encode!();
    fn requires_end_separator(&self) -> bool {
        true
    }
    fn requires_separator(&self) -> bool {
        true
    }
}
impl PdfObjectType for bool {
    fn encode<W>(self, writer: &mut W) -> Result<(), LowTuxPdfError>
    where
        W: std::io::Write,
        Self: Sized,
    {
        writer.write_all(if self { b"true" } else { b"false" })?;
        Ok(())
    }

    copy_encode!();

    fn requires_end_separator(&self) -> bool {
        true
    }
    fn requires_separator(&self) -> bool {
        true
    }
}

macro_rules! num_object_type {
    (
        $buffer:ty => $name:literal => [
            $( $i:ty), *
        ]
    ) => {
        $(
            impl PdfObjectType for $i {
                fn encode<W>(self, writer: &mut W) -> Result<(), LowTuxPdfError>
                where
                    W: std::io::Write,
                    Self: Sized,
                {
                    let mut buffer = <$buffer>::new();
                    let s = buffer.format(self);
                    writer.write_all(s.as_bytes())?;
                    Ok(())
                }
                copy_encode!();

                fn requires_end_separator(&self) -> bool {
                    true
                }
                fn requires_separator(&self) -> bool {
                    true
                }

                fn type_name(&self) -> &'static str {
                    concat!($name,"<", stringify!($i), ">")
                }
            }
        )*
    };
}
num_object_type! {
    itoa::Buffer => "Number" => [
        i8, i16, i32, i64,
        u8, u16, u32, u64
    ]
}
num_object_type! {
    ryu::Buffer => "Real" => [
        f64, f32
    ]
}
impl<T> PdfObjectType for Vec<T>
where
    T: PdfObjectType,
{
    fn encode<W>(self, writer: &mut W) -> Result<(), LowTuxPdfError>
    where
        W: std::io::Write,
        Self: Sized,
    {
        writer.write_all(b"[")?;
        let mut first = true;
        for item in self {
            if first {
                first = false;
            } else if item.requires_separator() {
                writer.write_all(b" ")?;
            }
            item.encode(writer)?;
        }
        writer.write_all(b"]")?;
        Ok(())
    }
    fn requires_end_separator(&self) -> bool {
        false
    }
    fn requires_separator(&self) -> bool {
        false
    }

    fn encode_borrowed<W>(&self, writer: &mut W) -> Result<(), LowTuxPdfError>
    where
        W: std::io::Write,
    {
        writer.write_all(b"[")?;
        let mut first = true;
        for item in self {
            if first {
                first = false;
            } else if item.requires_separator() {
                writer.write_all(b" ")?;
            }
            item.encode_borrowed(writer)?;
        }
        writer.write_all(b"]")?;
        Ok(())
    }
}
