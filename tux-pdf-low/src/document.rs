//! Assembles indirect objects into a PDF file.
use std::{collections::BTreeMap, io::Write};
pub mod xref;

use tracing::trace;
use xref::{Xref, XrefEntry, XrefType};

use crate::{
    types::{
        Dictionary, DictionaryIoWriter, DictionaryType, Object, ObjectId, PdfType, PdfVersion,
        WritableDictionary,
        trailer::{PdfTrailer, StandardTrailer},
    },
    utils::write::write_object,
};
/// Collects a document's indirect objects and serializes them as a complete PDF file.
#[derive(Debug)]
pub struct PdfDocumentWriter {
    /// The version written in the `%PDF-x.y` header.
    pub version: PdfVersion,
    /// Trailer entries such as `/Root` and `/Info`. `/Size` is filled in when saving.
    pub trailer: PdfTrailer,
    objects: BTreeMap<ObjectId, Object>,
    /// How the cross-reference section is written.
    pub cross_reference_type: XrefType,
    max_id: u32,
}
impl Default for PdfDocumentWriter {
    fn default() -> Self {
        Self {
            version: PdfVersion::default(),
            trailer: PdfTrailer::default(),
            objects: BTreeMap::new(),
            cross_reference_type: XrefType::CrossReferenceTable,
            max_id: 0,
        }
    }
}

impl PdfDocumentWriter {
    /// Creates an empty writer for the given PDF version.
    pub fn new(version: impl Into<PdfVersion>) -> PdfDocumentWriter {
        PdfDocumentWriter {
            version: version.into(),
            ..Default::default()
        }
    }
    /// Writes the header, every object, the cross-reference section, the trailer, and `%%EOF`.
    ///
    /// Existing `ObjStm`, `XRef`, and `Linearized` dictionaries are skipped, because the
    /// writer produces its own cross-reference data.
    ///
    /// # Errors
    /// Returns an error if encoding an object or writing to `writer` fails.
    pub fn save<W: Write>(self, writer: &mut W) -> Result<(), crate::LowTuxPdfError> {
        let mut xref = Xref::new(self.max_id + 1, self.cross_reference_type);

        let mut writer = crate::utils::CountingWriter::new(writer);
        self.version.write(&mut writer)?;
        for (object_id, object) in self.objects {
            if object
                .as_dictionary_or_stream_dictionary()
                .map(should_skip_dictionary)
                .unwrap_or_default()
            {
                trace!(?object_id, ?object, "Skipping item");
                continue;
            }
            trace!(?object_id, ?object, "Writing object");
            let offset = writer.count() as u32;
            xref.insert(
                object_id.object_number(),
                XrefEntry::Normal {
                    offset,
                    generation: object_id.generation_number,
                },
            );
            write_object(object, object_id, &mut writer)?;
        }
        let xref_start = writer.count();

        match self.cross_reference_type {
            xref::XrefType::CrossReferenceStream => {
                xref.write_as_stream(self.trailer, xref_start, self.max_id, &mut writer)?;
            }
            xref::XrefType::CrossReferenceTable => {
                xref::write_xref_section(&mut writer, &xref)?;
                let trailer = StandardTrailer {
                    trailer: self.trailer,
                    size: self.max_id + 1,
                };
                writer.write_all(b"trailer\n")?;
                let mut dictionary_writer = DictionaryIoWriter::from(&mut writer);
                dictionary_writer.start_dictionary()?;
                trailer.write_to_dictionary(&mut dictionary_writer)?;
                dictionary_writer.end_dictionary()?;
            }
        }
        write!(writer, "\nstartxref\n{}\n%%EOF", xref_start)?;

        Ok(())
    }
    /// Reserves and returns the next unused object ID without inserting an object.
    pub fn next_object_id(&mut self) -> ObjectId {
        self.max_id += 1;
        ObjectId::from(self.max_id)
    }
    /// Add an object to the document. Returning its object id.
    pub fn add_object(&mut self, object: impl Into<Object>) -> ObjectId {
        let id = self.next_object_id();
        self.objects.insert(id, object.into());
        id
    }
    /// Add an object to the document with a specific object id.
    pub fn set_object(&mut self, id: ObjectId, object: impl Into<Object>) {
        self.objects.insert(id, object.into());
    }

    /// Returns the object with the given ID.
    pub fn get_object(&self, id: &ObjectId) -> Option<&Object> {
        self.objects.get(id)
    }

    /// Removes and returns the object with the given ID.
    pub fn remove_object(&mut self, id: &ObjectId) -> Option<Object> {
        self.objects.remove(id)
    }
    /// Find all objects with the given object number.
    pub fn find_object_by_object_number(&self, object_number: u32) -> Vec<&Object> {
        self.objects
            .iter()
            .filter_map(|(id, object)| {
                if id.object_number() == object_number {
                    Some(object)
                } else {
                    None
                }
            })
            .collect()
    }
}

fn should_skip_dictionary(dict: &Dictionary) -> bool {
    match dict.dictionary_type() {
        Ok(Some(name)) => matches!(name.as_slice(), b"ObjStm" | b"XRef" | b"Linearized"),
        Ok(None) => false,
        Err(_) => false,
    }
}
#[cfg(test)]
mod tests {
    use super::*;

    fn save_with(xref_type: XrefType) -> String {
        let mut doc = PdfDocumentWriter {
            cross_reference_type: xref_type,
            ..Default::default()
        };
        doc.add_object(Object::Integer(1));
        let mut out = Vec::new();
        doc.save(&mut out).unwrap();
        String::from_utf8_lossy(&out).into_owned()
    }

    #[test]
    fn table_writes_classic_xref() {
        let out = save_with(XrefType::CrossReferenceTable);
        assert!(out.contains("xref\n0 "));
        assert!(out.contains("trailer\n"));
        assert!(!out.contains("/XRef"));
    }

    #[test]
    fn stream_writes_xref_stream() {
        let out = save_with(XrefType::CrossReferenceStream);
        assert!(out.contains("/XRef"));
        assert!(!out.contains("trailer\n"));
    }
}
