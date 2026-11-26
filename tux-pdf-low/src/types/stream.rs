use crate::LowTuxPdfError;
use crate::types::Object;

use super::{
    DictionaryIoWriter, DictionaryType, PdfObjectType, PdfType, WritableDictionary,
    dictionary::Dictionary,
};

/// A PDF stream object: a dictionary followed by `stream ... endstream` data (PDF 1.7 §7.3.8).
///
/// `D` is the stream dictionary, either a plain [`Dictionary`] or a typed [`DictionaryType`].
/// `/Length` is filled in when the stream is encoded.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Stream<D = Dictionary, Content: PdfType = Vec<u8>> {
    /// The dictionary of the stream
    pub dictionary: D,
    /// The content of the stream
    pub content: Content,
    /// Whether the stream allows compression
    pub allows_compression: bool,
    /// The start position of the stream
    pub start_position: Option<usize>,
}
impl<D, Content: PdfType> Stream<D, Content> {
    /// Serializes the content into bytes, so the stream's length is known.
    ///
    /// # Errors
    /// Returns an error if writing the content fails.
    pub fn encode_content_to_vec(self) -> Result<Stream<D, Vec<u8>>, LowTuxPdfError> {
        let new_content = self.content.write_to_vec()?;
        Ok(Stream {
            dictionary: self.dictionary,
            content: new_content,
            allows_compression: self.allows_compression,
            start_position: self.start_position,
        })
    }
    /// Sets [`allows_compression`](Self::allows_compression).
    pub fn with_compression(self, value: bool) -> Self {
        Stream {
            allows_compression: value,
            ..self
        }
    }
}
impl<D: DictionaryType, Content: PdfType> From<Stream<D, Content>> for Stream<Dictionary, Content> {
    fn from(stream: Stream<D, Content>) -> Self {
        Stream {
            dictionary: stream.dictionary.into_dictionary(),
            content: stream.content,
            allows_compression: stream.allows_compression,
            start_position: stream.start_position,
        }
    }
}
impl<D, Content: PdfType> Default for Stream<D, Content>
where
    D: Default,
    Content: Default,
{
    fn default() -> Self {
        Stream {
            dictionary: D::default(),
            content: Content::default(),
            allows_compression: true,
            start_position: None,
        }
    }
}
impl<Content: PdfType, D> Stream<D, Content> {
    /// Creates a stream with compression allowed.
    pub fn new(dict: D, content: Content) -> Stream<D, Content> {
        Stream {
            dictionary: dict,
            content,
            allows_compression: true,
            start_position: None,
        }
    }
}
/// Streams smaller than this gain nothing from compression once the filter entry is added.
const MIN_COMPRESSION_SIZE: usize = 64;

/// Flate-compresses `raw`, returning `None` when the `flate2` feature is disabled or the data is too small.
fn compress_bytes(raw: &[u8]) -> Result<Option<Vec<u8>>, LowTuxPdfError> {
    if raw.len() < MIN_COMPRESSION_SIZE {
        return Ok(None);
    }
    #[cfg(feature = "flate2")]
    {
        use std::io::Write;
        let mut encoder = flate2::write::ZlibEncoder::new(
            Vec::with_capacity(raw.len() / 2),
            flate2::Compression::default(),
        );
        encoder.write_all(raw)?;
        Ok(Some(encoder.finish()?))
    }
    #[cfg(not(feature = "flate2"))]
    {
        Ok(None)
    }
}
fn write_stream_body<W: std::io::Write>(writer: &mut W, body: &[u8]) -> Result<(), LowTuxPdfError> {
    writer.write_all(b"\n")?;
    writer.write_all(b"stream\n")?;
    writer.write_all(body)?;
    writer.write_all(b"\nendstream")?;
    Ok(())
}
impl<Content: PdfType> Stream<Dictionary, Content> {
    fn compressed_body(&self) -> Result<Option<Vec<u8>>, LowTuxPdfError> {
        if !self.allows_compression || self.dictionary.get("Filter").is_some() {
            return Ok(None);
        }
        let mut raw = Vec::with_capacity(self.content.size_hint());
        self.content.write_borrowed(&mut raw)?;
        compress_bytes(&raw)
    }
}
impl<Content: PdfType> PdfObjectType for Stream<Dictionary, Content> {
    fn encode<W>(mut self, writer: &mut W) -> Result<(), crate::LowTuxPdfError>
    where
        W: std::io::Write,
        Self: Sized,
    {
        if let Some(compressed) = self.compressed_body()? {
            self.dictionary.set("Filter", Object::name("FlateDecode"));
            self.dictionary.set("Length", compressed.len() as i64);
            self.dictionary.encode(writer)?;
            return write_stream_body(writer, &compressed);
        }
        self.dictionary
            .set("Length", self.content.size_hint() as i64);
        self.dictionary.encode(writer)?;
        writer.write_all(b"\n")?;
        writer.write_all(b"stream\n")?;
        self.content.write(writer)?;
        writer.write_all(b"\nendstream")?;
        Ok(())
    }

    fn encode_borrowed<W>(&self, writer: &mut W) -> Result<(), crate::LowTuxPdfError>
    where
        W: std::io::Write,
    {
        if let Some(compressed) = self.compressed_body()? {
            let mut dictionary = self.dictionary.clone();
            dictionary.set("Filter", Object::name("FlateDecode"));
            dictionary.set("Length", compressed.len() as i64);
            dictionary.encode(writer)?;
            return write_stream_body(writer, &compressed);
        }
        self.dictionary.encode_borrowed(writer)?;
        writer.write_all(b"\n")?;
        writer.write_all(b"stream\n")?;
        self.content.write_borrowed(writer)?;
        writer.write_all(b"\nendstream")?;
        Ok(())
    }
    fn requires_end_separator(&self) -> bool {
        true
    }
    fn requires_separator(&self) -> bool {
        false
    }
}
impl<Content: PdfType, D> PdfObjectType for Stream<D, Content>
where
    D: DictionaryType,
{
    fn encode<W>(self, writer: &mut W) -> Result<(), crate::LowTuxPdfError>
    where
        W: std::io::Write,
        Self: Sized,
    {
        {
            let mut dictionary_writer = DictionaryIoWriter { writer };
            dictionary_writer.start_dictionary()?;

            dictionary_writer.write_value("Length", self.content.size_hint() as i64)?;

            self.dictionary
                .write_to_dictionary(&mut dictionary_writer)?;

            dictionary_writer.end_dictionary()?;
        }
        writer.write_all(b"\n")?;
        writer.write_all(b"stream\n")?;
        self.content.write(writer)?;
        writer.write_all(b"\nendstream")?;
        Ok(())
    }

    fn encode_borrowed<W>(&self, writer: &mut W) -> Result<(), crate::LowTuxPdfError>
    where
        W: std::io::Write,
    {
        {
            let mut dictionary_writer = DictionaryIoWriter { writer };
            dictionary_writer.start_dictionary()?;

            dictionary_writer.write_value("Length", self.content.size_hint() as i64)?;

            self.dictionary
                .write_to_dictionary_borrowed(&mut dictionary_writer)?;

            dictionary_writer.end_dictionary()?;
        }
        writer.write_all(b"\n")?;
        writer.write_all(b"stream\n")?;
        self.content.write_borrowed(writer)?;
        writer.write_all(b"\nendstream")?;
        Ok(())
    }
    fn requires_end_separator(&self) -> bool {
        true
    }
    fn requires_separator(&self) -> bool {
        false
    }
}
