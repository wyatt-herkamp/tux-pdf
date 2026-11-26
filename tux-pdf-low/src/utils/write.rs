//! Functions that write indirect objects (`N G obj ... endobj`).
use crate::{
    LowTuxPdfError,
    types::{Object, ObjectId, PdfObjectType},
};

/// Writes `object` as an indirect object with the given ID.
///
/// # Errors
/// Returns an error if encoding the object or writing to `writer` fails.
pub fn write_object<W>(
    object: Object,
    object_id: ObjectId,
    writer: &mut W,
) -> Result<(), LowTuxPdfError>
where
    W: std::io::Write,
{
    write_object_type(object_id, object, writer)
}
/// Writes any [`PdfObjectType`] as an indirect object with the given ID.
///
/// # Errors
/// Returns an error if encoding the object or writing to `writer` fails.
pub fn write_object_type<W, O>(
    object_id: ObjectId,
    object: O,

    writer: &mut W,
) -> Result<(), LowTuxPdfError>
where
    W: std::io::Write,
    O: PdfObjectType,
{
    let needs_end_separator = object.requires_end_separator();
    start_object(object_id, object.requires_separator(), writer)?;
    object.encode(writer)?;
    end_object(needs_end_separator, writer)?;
    Ok(())
}
/// Writes the `N G obj` header. When `seperator` is true, a space follows it.
///
/// # Errors
/// Returns an error if writing to `writer` fails.
pub fn start_object<W>(
    object_id: ObjectId,
    seperator: bool,
    writer: &mut W,
) -> Result<(), LowTuxPdfError>
where
    W: std::io::Write,
{
    writeln!(
        writer,
        "{} {} obj",
        object_id.object_number, object_id.generation_number
    )?;
    if seperator {
        writer.write_all(b" ")?;
    }
    Ok(())
}

/// Writes the `endobj` footer. When `seperator` is true, a space precedes it.
///
/// # Errors
/// Returns an error if writing to `writer` fails.
pub fn end_object<W>(seperator: bool, writer: &mut W) -> Result<(), LowTuxPdfError>
where
    W: std::io::Write,
{
    let end_separator = if seperator { " " } else { "" };
    writeln!(writer, "{}\nendobj", end_separator)?;
    Ok(())
}
