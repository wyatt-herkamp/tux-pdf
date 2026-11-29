use indexmap::IndexMap;
/// Typed headers for stream dictionaries.
pub mod stream_header;
/// Typed trailer dictionaries (PDF 1.7 §7.5.5).
pub mod trailer;
use crate::LowTuxPdfError;

use super::{NameRef, Object, PdfObjectType, string::Name};
/// The token that opens a dictionary.
pub static START_DICTIONARY: &[u8] = b"<<";
/// The token that closes a dictionary.
pub static END_DICTIONARY: &[u8] = b">>";

/// Builds a [`Dictionary`](crate::types::Dictionary) from `key => value` pairs.
///
/// ```
/// use tux_pdf_low::dictionary;
///
/// let dict = dictionary! {
///     "Type" => tux_pdf_low::types::Name::from("Page"),
///     "Rotate" => 90
/// };
/// assert!(dict.get("Rotate").is_some());
/// ```
#[macro_export]
macro_rules! dictionary {
    () => {
        $crate::types::Dictionary::new()
    };
    (
        $($key:expr => $value:expr),*
    ) => {
        {
            let mut dict = $crate::types::Dictionary::new();
            $(
                dict.set($key, $value);
            )*
            dict
        }
    };
}
/// A PDF dictionary (`<< /Key value ... >>`). Keys keep their insertion order when written.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Dictionary(IndexMap<Name, Object>);

impl Dictionary {
    /// Creates an empty dictionary.
    pub fn new() -> Self {
        Self::default()
    }
    /// Sets the `/Type` entry.
    pub fn set_type(&mut self, value: impl Into<Name>) {
        self.set("Type", value.into());
    }
    /// The number of entries.
    pub fn len(&self) -> usize {
        self.0.len()
    }
    /// Returns `true` if the dictionary has no entries.
    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }
    /// Inserts or replaces an entry.
    pub fn set(&mut self, key: impl Into<Name>, value: impl Into<Object>) {
        self.0.insert(key.into(), value.into());
    }
    /// Returns the value for `key`.
    pub fn get(&self, key: impl AsRef<NameRef>) -> Option<&Object> {
        self.0.get(key.as_ref())
    }
    /// Returns the value for `key`.
    ///
    /// # Errors
    /// Returns [`LowTuxPdfError::MissingDictionaryKey`] if the key is absent.
    pub fn get_or_err(&self, key: &str) -> Result<&Object, LowTuxPdfError> {
        self.get(key)
            .ok_or_else(|| LowTuxPdfError::MissingDictionaryKey(key.to_string()))
    }
    /// Returns the `/Type` entry, or `None` if it is absent.
    ///
    /// # Errors
    /// Returns an error if the `/Type` entry is not a name.
    pub fn dictionary_type(&self) -> Result<Option<Name>, LowTuxPdfError> {
        let Some(value) = self.get("Type") else {
            return Ok(None);
        };
        match value {
            Object::Name(name) => Ok(Some(name.clone())),
            _ => Err(LowTuxPdfError::InvalidDictionaryType {
                expected: "Name",
                actual: value.type_name(),
            }),
        }
    }
    /// Returns a [`WritableDictionary`] that inserts entries into this dictionary.
    pub fn writer(&mut self) -> DictionaryWriterToDictionary<'_> {
        DictionaryWriterToDictionary { dict: self }
    }
}
impl IntoIterator for Dictionary {
    type Item = (Name, Object);
    type IntoIter = indexmap::map::IntoIter<Name, Object>;

    fn into_iter(self) -> Self::IntoIter {
        self.0.into_iter()
    }
}
impl FromIterator<(Name, Object)> for Dictionary {
    fn from_iter<I>(iter: I) -> Self
    where
        I: IntoIterator<Item = (Name, Object)>,
    {
        let mut dict = Dictionary::default();
        for (key, value) in iter {
            dict.0.insert(key, value);
        }
        dict
    }
}

impl PdfObjectType for Dictionary {
    fn encode<W>(self, writer: &mut W) -> Result<(), crate::LowTuxPdfError>
    where
        W: std::io::Write,
        Self: Sized,
    {
        writer.write_all(START_DICTIONARY)?;
        for (key, value) in self.0 {
            key.encode(writer)?;
            if value.requires_separator() {
                writer.write_all(b" ")?;
            }
            value.encode(writer)?;
        }
        writer.write_all(END_DICTIONARY)?;
        Ok(())
    }

    fn encode_borrowed<W>(&self, writer: &mut W) -> Result<(), crate::LowTuxPdfError>
    where
        W: std::io::Write,
    {
        writer.write_all(START_DICTIONARY)?;
        for (key, value) in &self.0 {
            key.encode_borrowed(writer)?;
            if value.requires_separator() {
                writer.write_all(b" ")?;
            }
            value.encode_borrowed(writer)?;
        }
        writer.write_all(END_DICTIONARY)?;
        Ok(())
    }
    fn requires_end_separator(&self) -> bool {
        false
    }
    fn requires_separator(&self) -> bool {
        false
    }
}
/// A destination for dictionary entries: an in-memory [`Dictionary`] or a direct byte stream.
///
/// Call [`start_dictionary`](Self::start_dictionary) first and
/// [`end_dictionary`](Self::end_dictionary) last.
pub trait WritableDictionary {
    /// Writes one entry.
    ///
    /// # Errors
    /// Returns an error if writing the entry fails.
    fn write_value(
        &mut self,
        key: impl Into<Name>,
        value: impl Into<Object>,
    ) -> Result<(), crate::LowTuxPdfError>;

    /// Writes the opening `<<`, if this destination needs one.
    ///
    /// # Errors
    /// Returns an error if writing fails.
    fn start_dictionary(&mut self) -> Result<(), crate::LowTuxPdfError> {
        Ok(())
    }

    /// Writes the closing `>>`, if this destination needs one.
    ///
    /// # Errors
    /// Returns an error if writing fails.
    fn end_dictionary(self) -> Result<(), crate::LowTuxPdfError>
    where
        Self: Sized,
    {
        Ok(())
    }
}
/// A typed view of a dictionary, such as a trailer or stream header.
pub trait DictionaryType {
    /// The `/Type` name this dictionary writes, if it has one.
    fn get_type(&self) -> Option<&NameRef>;

    /// Reads this type out of `dict`, removing the entries it consumes.
    ///
    /// # Errors
    /// Returns an error if a required key is missing or has the wrong type.
    fn from_dictionary(dict: &mut Dictionary) -> Result<Self, crate::LowTuxPdfError>
    where
        Self: Sized;
    /// Writes this value's entries to `dict`.
    ///
    /// Call `start_dictionary` before this and `end_dictionary` after it.
    ///
    /// # Errors
    /// Returns an error if writing an entry fails.
    fn write_to_dictionary<WD>(self, dict: &mut WD) -> Result<(), crate::LowTuxPdfError>
    where
        WD: WritableDictionary;
    /// Writes this value's entries to `dict` without consuming it.
    ///
    /// # Errors
    /// Returns an error if writing an entry fails.
    fn write_to_dictionary_borrowed<WD>(&self, dict: &mut WD) -> Result<(), crate::LowTuxPdfError>
    where
        WD: WritableDictionary;

    /// Converts this value into an in-memory [`Dictionary`].
    ///
    /// # Panics
    /// Panics if [`write_to_dictionary`](Self::write_to_dictionary) returns an error. Writing
    /// into a [`Dictionary`] cannot fail, so this only happens if an implementation returns
    /// errors of its own.
    fn into_dictionary(self) -> Dictionary
    where
        Self: Sized,
    {
        let mut dict = Dictionary::default();
        self.write_to_dictionary(&mut dict.writer()).unwrap();
        dict
    }
}

/// A [`WritableDictionary`] that inserts into a [`Dictionary`]. Created by [`Dictionary::writer`].
pub struct DictionaryWriterToDictionary<'dict> {
    dict: &'dict mut Dictionary,
}
impl WritableDictionary for DictionaryWriterToDictionary<'_> {
    fn write_value(
        &mut self,
        key: impl Into<Name>,
        value: impl Into<Object>,
    ) -> Result<(), crate::LowTuxPdfError> {
        self.dict.set(key, value);
        Ok(())
    }
}

/// A [`WritableDictionary`] that encodes entries straight to an [`std::io::Write`], without
/// building a [`Dictionary`] first.
#[derive(Debug, PartialEq)]
pub struct DictionaryIoWriter<'writer, W>
where
    W: std::io::Write,
{
    /// The output the entries are written to.
    pub writer: &'writer mut W,
}
impl<'writer, W> From<&'writer mut W> for DictionaryIoWriter<'writer, W>
where
    W: std::io::Write,
{
    fn from(writer: &'writer mut W) -> Self {
        Self { writer }
    }
}

impl<W> WritableDictionary for DictionaryIoWriter<'_, W>
where
    W: std::io::Write,
{
    fn write_value(
        &mut self,
        key: impl Into<Name>,
        value: impl Into<Object>,
    ) -> Result<(), crate::LowTuxPdfError> {
        let value = value.into();
        key.into().encode(self.writer)?;
        if value.requires_separator() {
            self.writer.write_all(b" ")?;
        }
        value.encode(self.writer)?;
        Ok(())
    }

    fn start_dictionary(&mut self) -> Result<(), crate::LowTuxPdfError> {
        self.writer.write_all(START_DICTIONARY)?;
        Ok(())
    }

    fn end_dictionary(self) -> Result<(), crate::LowTuxPdfError> {
        self.writer.write_all(END_DICTIONARY)?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use crate::types::Object;

    #[test]
    fn test_macro() {
        let dict = dictionary! {
            "Type" => Object::name("Catalog"),
            "Pages" => dictionary!{
                "Type" => Object::name("Pages"),
                "Kids" => vec![
                    dictionary!{
                        "Type" =>Object::name("Page"),
                        "MediaBox" => [0, 0, 612, 792],
                        "Contents" => vec![
                            dictionary!{
                                "Type" => Object::name("Page"),
                                "Length" => 0
                            }
                        ]
                    }
                ]
            }
        };

        println!("{:#?}", dict);
    }
}
