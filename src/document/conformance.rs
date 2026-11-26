//! Module regulating the comparison and feature sets / allowed plugins of a PDF document
//!
//!
//! [PDF/X Versions](https://en.wikipedia.org/wiki/PDF/X)
//!
//! [PDF/A Versions](https://en.wikipedia.org/wiki/PDF/A)

use std::borrow::Cow;
/// Features allowed by [`PdfConformance::A1B_2005_PDF_1_4`]. Currently empty.
pub static A1B_2005_PDF_1_4_FEATURES: &[PdfConformanceFeatures] = &[];

/// The PDF standard a document claims to conform to, which decides which features it may use.
#[derive(Debug, PartialEq, Eq, Clone)]
#[allow(non_camel_case_types)]
pub enum PdfConformance {
    /// PDF/A-1b:2005, based on PDF 1.4.
    A1B_2005_PDF_1_4,
    /// A user-defined feature set.
    Custom(CustomPdfConformance),
}

// default: save on file size
impl Default for PdfConformance {
    fn default() -> Self {
        Self::Custom(CustomPdfConformance::default())
    }
}

/// A custom conformance level. The default allows JPEG content and layers.
#[derive(Debug, PartialEq, Eq, Clone)]
pub struct CustomPdfConformance {
    /// Identifier for this conformance
    pub identifier: Option<Cow<'static, str>>,

    /// Features the document is allowed to use.
    pub features: Vec<PdfConformanceFeatures>,
}

impl Default for CustomPdfConformance {
    fn default() -> Self {
        CustomPdfConformance {
            identifier: None,
            features: vec![
                PdfConformanceFeatures::ContentJpeg,
                PdfConformanceFeatures::AllowsPDFLayers,
            ],
        }
    }
}

impl PdfConformance {
    /// Get the identifier string for PDF
    pub fn get_identifier_string(&self) -> &str {
        match self {
            PdfConformance::A1B_2005_PDF_1_4 => "PDF/A-1b:2005",
            PdfConformance::Custom(c) => c.identifier.as_deref().unwrap_or(""),
        }
    }
    /// Check if a feature is allowed in this conformance
    pub fn has_feature(&self, feature: PdfConformanceFeatures) -> bool {
        match self {
            PdfConformance::Custom(c) => c.features.contains(&feature),
            PdfConformance::A1B_2005_PDF_1_4 => A1B_2005_PDF_1_4_FEATURES.contains(&feature),
        }
    }
}

/// A feature that a [`PdfConformance`] can allow or require.
#[derive(Debug, PartialEq, Eq, Clone, Copy)]
pub enum PdfConformanceFeatures {
    /// Embedded 3D content.
    Content3D,
    /// Embedded video.
    ContentVideo,
    /// Embedded audio.
    ContentAudio,
    /// JavaScript actions.
    ContentJavascript,
    /// JPEG-compressed images.
    ContentJpeg,
    /// XMP metadata must be present.
    RequiresXMPMetadata,
    /// The 14 standard (non-embedded) fonts may be used.
    AllowsDefaultFonts,
    /// An ICC color profile must be embedded.
    RequiresICCProfile,
    /// Optional content groups (layers) may be used.
    AllowsPDFLayers,
}
