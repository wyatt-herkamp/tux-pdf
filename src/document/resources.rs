mod ext_graphics_state;
mod font;
mod icc_profile;
mod layers;
mod spot_color;
mod xobject;
use std::fmt::Debug;

pub use crate::utils::random::IdRng;

pub use ext_graphics_state::*;
pub use font::*;
pub use icc_profile::*;
pub use layers::*;
pub use spot_color::*;
use thiserror::Error;
pub use xobject::*;

/// Content referenced a resource that is not registered on the document.
#[derive(Debug, PartialEq, Clone, Error)]
pub enum ResourceNotRegistered {
    /// An external font.
    #[error("Font not registered: {0:?}")]
    FontId(FontId),
    /// A built-in font that was never passed to
    /// [`PdfFontMap::register_builtin_font`].
    #[error("Builtin font not registered: {0:?}")]
    BuiltinFontNotRegistered(BuiltinFont),
    /// An `XObject` such as an image.
    #[error("XObject not registered: {0:?}")]
    XObjectId(XObjectId),
    /// A layer.
    #[error("Layer not registered: {0:?}")]
    LayerId(LayerId),
    /// A spot color.
    #[error("Spot color not registered: {0:?}")]
    SpotColorId(SpotColorId),
    /// A graphics state.
    #[error("Graphics state not registered: {0:?}")]
    ExtGraphicsStateId(ExtGraphicsStateId),
}
impl From<FontRef> for ResourceNotRegistered {
    fn from(font_ref: FontRef) -> Self {
        match font_ref {
            FontRef::External(font_id) => ResourceNotRegistered::FontId(font_id),
            FontRef::Builtin(builtin_font) => {
                ResourceNotRegistered::BuiltinFontNotRegistered(builtin_font)
            }
        }
    }
}

/// Resources shared by every page of a document.
#[derive(Debug, Default, Clone, PartialEq)]
pub struct PdfResources {
    /// Fonts used by the document
    pub fonts: PdfFontMap,
    /// `XObjects` (forms, images, embedded PDF contents, etc.)
    pub xobjects: XObjectMap,
    /// Graphics states such as opacity, applied with `gs`
    pub graphics_states: ExtGraphicsStateMap,
    /// Map of optional content groups
    pub layers: PdfLayerMap,
    /// Spot colors, written as `Separation` color spaces
    pub spot_colors: SpotColorMap,
    /// Controls how color emoji fonts are rendered
    pub emoji_render_mode: EmojiRenderMode,
    /// Cache of rasterized emoji glyphs
    pub(crate) emoji_cache: EmojiGlyphCache,
}
impl PdfResources {
    /// Looks up a registered font. Returns `None` if `font_id` is not registered.
    pub fn get_font_type(&self, font_id: &FontRef) -> Option<InternalFontTypes<'_>> {
        self.fonts.internal_font_type(font_id)
    }
}
/// A string identifier for a resource, used as its name in the PDF resource dictionary.
pub trait IdType: Debug + Send + Sync {
    /// Creates a new random ID.
    fn new_random(rng: &IdRng) -> Self
    where
        Self: Sized;

    /// Appends a random suffix, used to make a requested ID unique.
    fn add_random_suffix(self, rng: &IdRng) -> Self
    where
        Self: Sized;

    /// Returns the ID as a string slice.
    fn as_str(&self) -> &str;
    /// Converts the ID into a `String`.
    fn into_string(self) -> String
    where
        Self: Sized;
    /// Returns the ID's bytes.
    #[inline]
    fn bytes(&self) -> &[u8] {
        self.as_str().as_bytes()
    }
    /// Converts the ID into its bytes.
    #[inline]
    fn into_bytes(self) -> Vec<u8>
    where
        Self: Sized,
    {
        self.into_string().into_bytes()
    }
    /// Used for Error messages
    fn resource_category(&self) -> &'static str;
}
pub(crate) trait ObjectMapType {
    type IdType: IdType;
    /// Checks if the object map has the given id
    fn has_id(&self, id: &Self::IdType) -> bool;
    fn id_rng(&self) -> &IdRng;
    /// Generates a new unique id for the object map
    fn new_id(&self) -> Self::IdType {
        let mut loop_count = 0;
        loop {
            let id = Self::IdType::new_random(self.id_rng());
            if !self.has_id(&id) {
                break id;
            }
            // Just in case something goes wrong
            loop_count += 1;
            if loop_count > 100 {
                panic!(
                    "Failed to generate a unique font id. This should never happen. Like what the heck?"
                );
            }
        }
    }
    fn new_id_with_prefix(&self, id: Self::IdType) -> Self::IdType
    where
        Self::IdType: Clone,
    {
        let mut loop_count = 0;
        loop {
            if !self.has_id(&id) {
                break id;
            }
            let id = id.clone().add_random_suffix(self.id_rng());
            if !self.has_id(&id) {
                break id;
            }
            // Just in case something goes wrong
            loop_count += 1;
            if loop_count > 100 {
                panic!(
                    "Failed to generate a unique font id. This should never happen. Like what the heck?"
                );
            }
        }
    }
}

macro_rules! object_id_type {
    (
        $type:ident
    ) => {
        impl std::fmt::Display for $type {
            fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                write!(f, "{}", self.0)
            }
        }
        impl From<$type> for tux_pdf_low::types::Object {
            fn from(id: $type) -> Self {
                tux_pdf_low::types::Object::name(id.0)
            }
        }
        impl From<&$type> for tux_pdf_low::types::Object {
            fn from(id: &$type) -> Self {
                tux_pdf_low::types::Object::name(id.0.as_bytes())
            }
        }
        impl From<$type> for String {
            fn from(id: $type) -> Self {
                id.0
            }
        }
        impl super::types::PdfType for $type {
            fn into_object(self) -> tux_pdf_low::types::Object {
                tux_pdf_low::types::Object::name(self.0.into_bytes())
            }
        }
        impl From<$type> for ResourceNotRegistered {
            fn from(id: $type) -> Self {
                ResourceNotRegistered::$type(id)
            }
        }
    };
}

object_id_type!(FontId);
object_id_type!(XObjectId);
object_id_type!(LayerId);
