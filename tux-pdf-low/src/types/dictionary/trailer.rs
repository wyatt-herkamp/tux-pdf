use crate::types::{Name, NameRef, ObjectId};

use super::{Dictionary, DictionaryType, WritableDictionary};
/// The trailer entries set by the caller. The writer computes the rest, such as `/Size`.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct PdfTrailer {
    /// `/Root`: the document catalog.
    pub root: Option<ObjectId>,
    /// `/Info`: the document information dictionary.
    pub info: Option<ObjectId>,
}
/// The trailer dictionary that follows a classic `xref` table.
#[derive(Debug, Clone, PartialEq)]
pub struct StandardTrailer {
    /// The caller-provided entries.
    pub trailer: PdfTrailer,
    /// `/Size`: the highest object number + 1.
    pub size: u32,
}
impl DictionaryType for StandardTrailer {
    fn get_type(&self) -> Option<&NameRef> {
        None
    }
    fn from_dictionary(_dict: &mut Dictionary) -> Result<Self, crate::LowTuxPdfError>
    where
        Self: Sized,
    {
        todo!()
    }

    fn write_to_dictionary<WD>(self, dict: &mut WD) -> Result<(), crate::LowTuxPdfError>
    where
        WD: WritableDictionary,
    {
        if let Some(root) = self.trailer.root {
            dict.write_value(Name::from("Root"), root)?;
        }

        if let Some(info) = self.trailer.info {
            dict.write_value(Name::from("Info"), info)?;
        }
        dict.write_value(Name::from("Size"), self.size)
    }
    fn write_to_dictionary_borrowed<WD>(&self, dict: &mut WD) -> Result<(), crate::LowTuxPdfError>
    where
        WD: WritableDictionary,
    {
        self.clone().write_to_dictionary(dict)
    }
}
/// A trailer with the values that are only known once writing finishes, such as `/Size`.
pub struct FinalizedPdfTrailer {
    /// The caller-provided entries.
    pub trailer: PdfTrailer,
    /// `/Size`: the highest object number + 1.
    pub size: Option<u32>,
}

/// The dictionary of a cross-reference stream, which also serves as the trailer (PDF 1.7 §7.5.8.2).
#[derive(Debug, Clone, PartialEq)]
pub struct XRefPdfTrailer {
    /// The caller-provided entries.
    pub trailer: PdfTrailer,
    /// `/Size`: the highest object number + 1.
    pub size: u32,
    /// `/W`: the byte width of each field in an entry.
    pub w: Vec<i64>,
    /// `/Index`: `start count` pairs for each run of object numbers in the stream.
    pub index: Vec<i64>,
    /// `/Filter` applied to the stream data.
    pub filter: Option<Name>,
}

impl DictionaryType for XRefPdfTrailer {
    fn get_type(&self) -> Option<&NameRef> {
        Some("XRef".as_ref())
    }
    fn from_dictionary(_dict: &mut Dictionary) -> Result<Self, crate::LowTuxPdfError>
    where
        Self: Sized,
    {
        todo!()
    }

    fn write_to_dictionary<WD>(self, dict: &mut WD) -> Result<(), crate::LowTuxPdfError>
    where
        WD: WritableDictionary,
    {
        dict.write_value("Type", Name::from("XRef"))?;
        if let Some(root) = self.trailer.root {
            dict.write_value("Root", root)?;
        }

        if let Some(info) = self.trailer.info {
            dict.write_value("Info", info)?;
        }
        dict.write_value("Size", self.size as i64)?;

        dict.write_value("W", self.w)?;
        // TODO: Prevent the conversion to an Object::Array(Vec<Object>)
        dict.write_value("Index", self.index)?;

        if let Some(filter) = self.filter {
            dict.write_value("Filter", filter)?;
        }
        Ok(())
    }
    fn write_to_dictionary_borrowed<WD>(&self, dict: &mut WD) -> Result<(), crate::LowTuxPdfError>
    where
        WD: WritableDictionary,
    {
        self.clone().write_to_dictionary(dict)
    }
}
