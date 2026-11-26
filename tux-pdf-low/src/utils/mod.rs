//! Writing helpers used when serializing a document.
use std::io::Write;
pub mod write;
/// A [`Write`] wrapper that counts the bytes written through it.
///
/// The byte count gives each object's offset for the cross-reference section.
pub struct CountingWriter<W> {
    writer: W,
    count: usize,
}

impl<W> CountingWriter<W> {
    /// Wraps `writer` with a count starting at zero.
    pub fn new(writer: W) -> Self {
        CountingWriter { writer, count: 0 }
    }

    /// Returns the wrapped writer.
    pub fn into_inner(self) -> W {
        self.writer
    }

    /// The number of bytes written so far.
    pub fn count(&self) -> usize {
        self.count
    }
}

impl<W> Write for CountingWriter<W>
where
    W: Write,
{
    fn write(&mut self, buf: &[u8]) -> std::io::Result<usize> {
        let count = self.writer.write(buf)?;
        self.count += count;
        Ok(count)
    }

    fn flush(&mut self) -> std::io::Result<()> {
        self.writer.flush()
    }
}
