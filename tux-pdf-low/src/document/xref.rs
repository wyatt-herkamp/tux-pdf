//! Cross-reference data (PDF 1.7 §7.5.4 and §7.5.8).
//!
//! The cross-reference section maps each object number to its byte offset, so a reader can
//! find objects without parsing the whole file. It can be written as a classic `xref` table
//! or as a cross-reference stream.
use std::{collections::BTreeMap, io::Write};

use crate::{
    LowTuxPdfError,
    types::{
        Name, ObjectId, Stream,
        trailer::{PdfTrailer, XRefPdfTrailer},
    },
    utils::write::write_object_type,
};

/// The cross-reference entries for every indirect object in a document.
#[derive(Debug, Clone)]
pub struct Xref {
    /// Type of Cross-Reference used in the last incremental version.
    /// This method of cross-referencing will also be used when saving the file.
    /// PDFs with Incremental Updates should alway use the same cross-reference type.
    pub cross_reference_type: XrefType,

    /// Entries for indirect object.
    pub entries: BTreeMap<u32, XrefEntry>,

    /// Total number of entries (including free entries), equal to the highest object number plus 1.
    pub size: u32,
}
impl Xref {
    /// Writes these entries as a cross-reference stream object.
    ///
    /// The stream gets object number `max_id + 1`. It also acts as the trailer, so `trailer`
    /// is merged into its dictionary. `xref_start` is the byte offset where the stream begins.
    ///
    /// # Errors
    /// Returns an error if writing to `writer` fails.
    pub fn write_as_stream<W>(
        mut self,
        trailer: PdfTrailer,
        xref_start: usize,
        max_id: u32,
        writer: &mut W,
    ) -> Result<(), LowTuxPdfError>
    where
        W: Write,
    {
        // Increment max_id to account for CRS.
        let max_id = max_id + 1;
        let new_obj_id_for_crs = max_id;
        self.insert(
            new_obj_id_for_crs,
            XrefEntry::Normal {
                offset: xref_start as u32,
                generation: 0,
            },
        );
        let trailer_size = max_id + 1;

        let filter = XRefStreamFilter::None;
        let (stream, indexes) = create_xref_stream(&self, filter)?;
        let filter = filter.into_name();

        let trailer = XRefPdfTrailer {
            trailer,
            size: trailer_size,
            w: vec![1, 4, 2],
            index: indexes,
            filter,
        };
        let cross_reference_stream = Stream {
            dictionary: trailer,
            allows_compression: true,
            content: stream,
            start_position: None,
        };

        write_object_type(
            ObjectId::from(new_obj_id_for_crs),
            cross_reference_stream,
            writer,
        )?;

        Ok(())
    }
}
impl Xref {
    /// Creates an empty cross-reference with the given size (highest object number + 1).
    pub fn new(size: u32, xref_type: XrefType) -> Xref {
        Xref {
            cross_reference_type: xref_type,
            entries: BTreeMap::new(),
            size,
        }
    }

    /// Returns the entry for an object number.
    pub fn get(&self, id: u32) -> Option<&XrefEntry> {
        self.entries.get(&id)
    }

    /// Sets the entry for an object number, replacing any existing one.
    pub fn insert(&mut self, id: u32, entry: XrefEntry) {
        self.entries.insert(id, entry);
    }

    /// Combine Xref entries. Only add them if they do not exists already.
    /// Do not replace existing entries.
    pub fn merge(&mut self, xref: Xref) {
        for (id, entry) in xref.entries {
            self.entries.entry(id).or_insert(entry);
        }
    }

    /// Removes all entries. `size` is left unchanged.
    pub fn clear(&mut self) {
        self.entries.clear()
    }

    /// The highest object number with an entry, or 0 if there are none.
    pub fn max_id(&self) -> u32 {
        match self.entries.keys().max() {
            Some(&id) => id,
            None => 0,
        }
    }
}
/// How the cross-reference section is written.
#[derive(Debug, Clone, Copy)]
pub enum XrefType {
    /// A cross-reference stream object (PDF 1.5+), which also holds the trailer.
    CrossReferenceStream,
    /// A classic plain-text `xref` table followed by a `trailer` dictionary.
    CrossReferenceTable,
}
/// One entry in a cross-reference section.
#[derive(Debug, Clone)]
pub enum XrefEntry {
    /// A free (deleted or unused) object number.
    Free, // TODO add generation number
    /// A free entry with generation 65535, which can never be reused. Object 0 is always this.
    UnusableFree,
    /// An object stored directly in the file body.
    Normal {
        /// Byte offset of the object from the start of the file.
        offset: u32,
        /// The object's generation number.
        generation: u16,
    },
    /// An object stored inside an object stream (PDF 1.5+).
    Compressed {
        /// Object number of the containing object stream.
        container: u32,
        /// Index of the object within that stream.
        index: u16,
    },
}
impl XrefEntry {
    /// Returns true for [`XrefEntry::Normal`].
    pub fn is_normal(&self) -> bool {
        matches!(*self, XrefEntry::Normal { .. })
    }

    /// Returns true for [`XrefEntry::Compressed`].
    pub fn is_compressed(&self) -> bool {
        matches!(*self, XrefEntry::Compressed { .. })
    }

    /// Writes this entry as a 20-byte line of an `xref` table.
    ///
    /// Tables cannot represent compressed entries, so those are written as unusable free entries.
    ///
    /// # Errors
    /// Returns an error if writing to `file` fails.
    pub fn write_xref_entry<W>(&self, file: &mut W) -> Result<(), LowTuxPdfError>
    where
        W: std::io::Write,
    {
        match self {
            XrefEntry::Normal { offset, generation } => {
                writeln!(file, "{:>010} {:>05} n ", offset, generation)?;
            }
            XrefEntry::Compressed {
                container: _,
                index: _,
            } => {
                writeln!(file, "{:>010} {:>05} f ", 0, 65535)?;
            }
            XrefEntry::Free => {
                writeln!(file, "{:>010} {:>05} f ", 0, 0)?;
            }
            XrefEntry::UnusableFree => {
                writeln!(file, "{:>010} {:>05} f ", 0, 65535)?;
            }
        }
        Ok(())
    }
}

/// A subsection of consecutive object numbers in a cross-reference table.
#[derive(Debug, Clone)]
pub(crate) struct XrefSection {
    /// Object number of the first entry.
    pub starting_id: u32,
    /// Entries for `starting_id`, `starting_id + 1`, and so on.
    pub entries: Vec<XrefEntry>,
}
impl XrefSection {
    /// Creates an empty subsection that starts at `starting_id`.
    pub fn new(starting_id: u32) -> Self {
        XrefSection {
            starting_id,
            entries: Vec::new(),
        }
    }

    /// Appends an entry for the next object number.
    pub fn add_entry(&mut self, entry: XrefEntry) {
        self.entries.push(entry);
    }

    /// Appends an [`XrefEntry::UnusableFree`] entry.
    pub fn add_unusable_free_entry(&mut self) {
        self.add_entry(XrefEntry::UnusableFree);
    }

    /// Returns true if the subsection has no entries.
    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    /// Writes the `start count` header line followed by each entry. Writes nothing if empty.
    ///
    /// # Errors
    /// Returns an error if writing to `file` fails.
    pub fn write_xref_section<W>(&self, file: &mut W) -> Result<(), LowTuxPdfError>
    where
        W: std::io::Write,
    {
        if !self.is_empty() {
            // Write section range
            writeln!(file, "{} {}", self.starting_id, self.entries.len())?;
            // Write entries
            for entry in &self.entries {
                entry.write_xref_entry(file)?;
            }
        }
        Ok(())
    }
}
/// The filter applied to a cross-reference stream's data.
#[derive(Debug, PartialEq, Eq, Clone, Copy)]
pub enum XRefStreamFilter {
    /// Hex-encode the binary entries.
    ASCIIHexDecode,
    /// Store the binary entries unfiltered.
    None,
}
impl XRefStreamFilter {
    /// The `/Filter` name for this filter, or `None` when unfiltered.
    pub fn into_name(&self) -> Option<Name> {
        match self {
            XRefStreamFilter::ASCIIHexDecode => Some(Name(b"ASCIIHexDecode".to_vec())),
            XRefStreamFilter::None => None,
        }
    }
}
/// Encodes `xref` as cross-reference stream data.
///
/// Each entry uses field widths `[1, 4, 2]`. Returns the stream bytes and the `/Index` array
/// (`start count` pairs for each run of consecutive object numbers).
///
/// # Errors
/// Does not currently fail. The `Result` leaves room for filters that can fail.
pub(crate) fn create_xref_stream(
    xref: &Xref,
    filter: XRefStreamFilter,
) -> Result<(Vec<u8>, Vec<i64>), LowTuxPdfError> {
    let mut xref_sections = Vec::new();
    let mut xref_section = XrefSection::new(0);

    for obj_id in 1..xref.size + 1 {
        // If section is empty change number of starting id.
        if xref_section.is_empty() {
            xref_section = XrefSection::new(obj_id);
        }
        if let Some(entry) = xref.get(obj_id) {
            xref_section.add_entry(entry.clone());
        } else {
            // Skip over but finish section if not empty
            if !xref_section.is_empty() {
                xref_sections.push(xref_section);
                xref_section = XrefSection::new(obj_id);
            }
        }
    }
    // Print last section
    if !xref_section.is_empty() {
        xref_sections.push(xref_section);
    }

    let mut xref_stream = Vec::new();
    let mut xref_index = Vec::new();

    for section in xref_sections {
        // Add indexes to list
        xref_index.push(section.starting_id as i64);
        xref_index.push(section.entries.len() as i64);
        // Add entries to stream
        for (obj_id, entry) in (section.starting_id..).zip(section.entries) {
            match entry {
                XrefEntry::Free => {
                    // Type 0
                    xref_stream.push(0);
                    xref_stream.extend(obj_id.to_be_bytes());
                    xref_stream.extend(vec![0, 0]);
                }
                XrefEntry::UnusableFree => {
                    // Type 0
                    xref_stream.push(0);
                    xref_stream.extend(obj_id.to_be_bytes());
                    xref_stream.extend(65535_u16.to_be_bytes());
                }
                XrefEntry::Normal { offset, generation } => {
                    // Type 1
                    xref_stream.push(1);
                    xref_stream.extend(offset.to_be_bytes());
                    xref_stream.extend(generation.to_be_bytes());
                }
                XrefEntry::Compressed { container, index } => {
                    // Type 2
                    xref_stream.push(2);
                    xref_stream.extend(container.to_be_bytes());
                    xref_stream.extend(index.to_be_bytes());
                }
            }
        }
    }

    // The end of line character should not be counted, added later.
    //let stream_length: usize = xref_stream.len();

    if filter == XRefStreamFilter::ASCIIHexDecode {
        xref_stream = xref_stream
            .iter()
            .flat_map(|c| format!("{:02X}", c).into_bytes())
            .collect::<Vec<u8>>();
    }

    Ok((xref_stream, xref_index))
}

/// Writes `xref` as a classic `xref` table, starting with the mandatory free entry for object 0.
///
/// # Errors
/// Returns an error if writing to `file` fails.
pub fn write_xref_section<W>(file: &mut W, xref: &Xref) -> Result<(), LowTuxPdfError>
where
    W: std::io::Write,
{
    writeln!(file, "xref")?;

    let mut xref_section = XrefSection::new(0);
    // Add first (0) entry
    xref_section.add_unusable_free_entry();

    for obj_id in 1..xref.size {
        // If section is empty change number of starting id.
        if xref_section.is_empty() {
            xref_section = XrefSection::new(obj_id);
        }
        if let Some(entry) = xref.get(obj_id) {
            match *entry {
                XrefEntry::Normal { offset, generation } => {
                    // Add entry
                    xref_section.add_entry(XrefEntry::Normal { offset, generation });
                }
                XrefEntry::Compressed {
                    container: _,
                    index: _,
                } => {
                    xref_section.add_unusable_free_entry();
                }
                XrefEntry::Free => {
                    xref_section.add_entry(XrefEntry::Free);
                }
                XrefEntry::UnusableFree => {
                    xref_section.add_unusable_free_entry();
                }
            }
        } else {
            // Skip over `obj_id`, but finish section if not empty.
            if !xref_section.is_empty() {
                xref_section.write_xref_section(file)?;
                xref_section = XrefSection::new(obj_id);
            }
        }
    }
    // Print last section
    if !xref_section.is_empty() {
        xref_section.write_xref_section(file)?;
    }
    Ok(())
}
