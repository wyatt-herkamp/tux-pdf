use jiff::ZonedDateTime;
use strum::{Display, EnumString};
use tux_pdf_low::types::{Dictionary, Object, ObjectId};

use crate::{
    time_impl::PdfDateTimeType,
    utils::{IsEmpty, strum_into_name},
};

use super::{
    conformance::PdfConformance,
    types::{CatalogObject, PdfAction},
};

/// Document-level metadata: the info dictionary, XMP metadata, and catalog settings.
#[derive(Debug, PartialEq, Clone, Default)]
pub struct PdfMetadata {
    /// Document information
    pub info: PdfDocumentInfo,
    /// XMP Metadata. Is ignored on save if the PDF conformance does not allow XMP
    pub xmp: Option<XmpMetadata>,

    /// Viewer settings written to the document catalog (layout, page mode, open action).
    pub catalog_info: CatalogInfo,
}
impl PdfMetadata {
    /// Sets the action run when the document is opened, replacing any existing one.
    pub fn set_open_action(&mut self, action: impl Into<PdfAction>) {
        self.catalog_info.open_action = Some(action.into());
    }

    /// Chains an action to run after the existing open action, or sets it if there is none.
    pub fn add_open_action(&mut self, action: impl Into<PdfAction>) {
        if let Some(open_action) = &mut self.catalog_info.open_action {
            open_action.next.push(action.into());
        } else {
            self.set_open_action(action);
        }
    }
}
/// The document information dictionary (title, author, dates, and so on).
///
/// `version`, `modification_date`, `metadata_date`, and `keywords` are not written to the
/// output yet.
#[derive(Debug, PartialEq, Clone)]
pub struct PdfDocumentInfo {
    /// Is the document trapped?
    pub trapped: Option<bool>,
    /// PDF document version
    pub version: Option<i32>,
    /// Creation date of the document
    pub creation_date: Option<ZonedDateTime>,
    /// Modification date of the document
    pub modification_date: Option<ZonedDateTime>,
    /// Creation date of the metadata
    pub metadata_date: Option<ZonedDateTime>,
    /// PDF Standard
    pub conformance: PdfConformance,
    /// PDF document title
    pub document_title: String,
    /// PDF document author
    pub author: Option<String>,
    /// The creator of the document
    pub creator: Option<String>,
    /// The producer of the document
    pub producer: Option<String>,
    /// Keywords associated with the document
    pub keywords: Vec<String>,
    /// The subject of the document
    pub subject: Option<String>,
}
impl IsEmpty for PdfDocumentInfo {
    fn is_empty(&self) -> bool {
        self.document_title.is_empty()
            && self.author.is_empty()
            && self.creator.is_empty()
            && self.producer.is_empty()
            && self.keywords.is_empty()
            && self.subject.is_empty()
    }
}
impl From<PdfDocumentInfo> for Dictionary {
    fn from(value: PdfDocumentInfo) -> Self {
        let mut dict = Dictionary::new();
        dict.set("Title", Object::string_literal_owned(value.document_title));
        if let Some(author) = value.author {
            dict.set("Author", Object::string_literal_owned(author));
        }
        if let Some(creator) = value.creator {
            dict.set("Creator", Object::string_literal_owned(creator));
        }
        if let Some(subject) = value.subject {
            dict.set("Subject", Object::string_literal_owned(subject));
        }
        //TODO: Add keywords
        if let Some(producer) = value.producer {
            dict.set("Producer", Object::string_literal_owned(producer));
        }
        if let Some(creation_date) = value.creation_date {
            dict.set("CreationDate", creation_date.format_into_object());
        }
        // TODO Modification date
        if let Some(trapped) = value.trapped {
            dict.set("Trapped", trapped);
        }
        dict
    }
}
impl Default for PdfDocumentInfo {
    fn default() -> Self {
        Self {
            trapped: None,
            version: None,
            conformance: PdfConformance::default(),
            document_title: String::new(),
            author: None,
            creator: None,
            producer: Some("tux-pdf".to_string()),
            keywords: Vec::new(),
            subject: None,
            creation_date: None,
            modification_date: None,
            metadata_date: None,
        }
    }
}

/// XMP metadata settings.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct XmpMetadata {
    /// Web-viewable or "default" or to be left empty. Usually "default".
    pub rendition_class: Option<String>,
}
/// How a viewer lays out pages when the document is opened (the catalog `/PageLayout`).
#[derive(Debug, Clone, PartialEq, Eq, EnumString, Display, Default)]
pub enum PageLayout {
    /// Display one page at a time
    #[default]
    SinglePage,
    /// Display pages in one continuous column.
    OneColumn,
    /// Display pages in two columns, with odd-numbered pages on the left.
    TwoColumnLeft,
    /// Display pages in two columns, with odd-numbered pages on the right.
    TwoColumnRight,
    /// Display two pages at a time, with odd-numbered pages on the left.
    TwoPageLeft,
    /// Display two pages at a time, with odd-numbered pages on the right.
    TwoPageRight,
}
strum_into_name!(PageLayout);

/// Which viewer panel is shown when the document is opened (the catalog `/PageMode`).
#[derive(Debug, Clone, PartialEq, Eq, EnumString, Display, Default)]
pub enum PageMode {
    /// Neither Document outline nor thumbnail images visible
    #[default]
    UseNone,
    /// Show the document outline (bookmarks).
    UseOutlines,
    /// Show page thumbnails.
    UseThumbs,
    /// Open in full-screen mode with no menu bar or window controls.
    FullScreen,
    /// Show the optional content (layers) panel.
    UseOC,
    /// Show the attachments panel.
    UseAttachments,
}
strum_into_name!(PageMode);
/// Viewer settings stored in the document catalog.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct CatalogInfo {
    /// Initial page layout.
    pub page_layout: PageLayout,
    /// Natural language of the document, such as `en-US`.
    pub language: Option<String>,
    /// Initial viewer panel.
    pub page_mode: PageMode,
    /// Action run when the document is opened.
    pub open_action: Option<PdfAction>,
}
impl CatalogInfo {
    /// Builds the catalog object, pointing it at the page tree root `pages`.
    pub fn create_catalog_object(self, pages: ObjectId) -> CatalogObject {
        let Self {
            page_layout,
            language,
            page_mode,
            open_action,
        } = self;
        CatalogObject {
            pages,
            page_layout,
            language,
            page_mode,
            open_action,
            ..Default::default()
        }
    }
}
