//! PDF Document Types.
//!
//! Structures that represent different Dictionary objects in a PDF document.
mod font;
pub use font::*;
mod actions;
pub use actions::*;
use tux_pdf_low::{
    dictionary,
    types::{Dictionary, Object, ObjectId, ReferenceOrObject},
};

use super::{PageLayout, PageMode};
/// A value that can be written as a PDF object.
pub trait PdfType {
    /// Converts the value into a PDF object.
    fn into_object(self) -> Object;
}
/// A value that is written as a PDF dictionary.
pub trait PdfDirectoryType {
    /// The dictionary's `/Type` value, such as `Page` or `Catalog`.
    fn dictionary_type_key() -> &'static str;
    /// Converts the value into a dictionary.
    fn into_dictionary(self) -> Dictionary;

    /// Merges this value's entries into `dict`, overwriting keys that already exist.
    fn write_to_directory(self, dict: &mut Dictionary)
    where
        Self: Sized,
    {
        let dictionary = self.into_dictionary();
        for (key, value) in dictionary.into_iter() {
            dict.set(key, value.clone());
        }
    }
    /// Converts the value into a dictionary object.
    #[inline(always)]
    fn into_object(self) -> Object
    where
        Self: Sized,
    {
        self.into_dictionary().into()
    }
}
impl<T> PdfType for T
where
    T: PdfDirectoryType,
{
    fn into_object(self) -> Object {
        self.into_dictionary().into()
    }
}
/// Pages object
///
/// 7.7.3.2
#[derive(Debug, Clone, PartialEq)]
pub struct PagesObject {
    /// An an array of direct references to the page objects in the document
    ///
    /// Includes Count key that indicates the number of pages in the document
    pub kids: Vec<ObjectId>,
    /// Resource dictionary inherited by every page.
    pub resources: Option<ObjectId>,
}
impl PdfDirectoryType for PagesObject {
    fn dictionary_type_key() -> &'static str {
        "Pages"
    }
    fn into_dictionary(self) -> Dictionary {
        let PagesObject { kids, resources } = self;
        let number_of_pages = kids.len() as i64;
        let kids: Vec<_> = kids.into_iter().map(Object::from).collect();
        let mut dict = Dictionary::new();
        dict.set("Type", Object::name(Self::dictionary_type_key()));
        dict.set("Kids", kids);
        dict.set("Count", number_of_pages);
        if let Some(resources) = resources {
            dict.set("Resources", resources);
        }
        dict
    }
}
/// The document catalog, the root of the object tree.
///
/// Table 28 – Entries in the catalog dictionary
#[derive(Debug, Clone, PartialEq, Default)]
pub struct CatalogObject {
    /// /Pages dictionary object id
    pub pages: ObjectId,
    /// `/PageLayout`
    pub page_layout: PageLayout,
    /// `/PageMode`
    pub page_mode: PageMode,
    /// `/Lang`
    pub language: Option<String>,

    /// `/OCProperties`: the document's layers. Required when any layer is used.
    pub oc_properties: Option<OptionalContentProperties>,

    /// `/OpenAction`: action run when the document is opened.
    pub open_action: Option<PdfAction>,

    /// `/AcroForm`: the document's interactive form. Required when any form field is used.
    pub acro_form: Option<AcroFormDictionary>,
}
impl PdfDirectoryType for CatalogObject {
    fn dictionary_type_key() -> &'static str {
        "Catalog"
    }
    fn into_dictionary(self) -> Dictionary {
        let CatalogObject {
            pages,
            page_layout: layout,
            language,
            page_mode,
            oc_properties,
            open_action,
            acro_form,
        } = self;
        let mut catalog: Dictionary = dictionary! {
            "Type" => Object::name(Self::dictionary_type_key()),
            "Pages" => pages,
            "PageLayout" => layout,
            "PageMode" => page_mode
        };
        if let Some(oc_properties) = oc_properties {
            catalog.set("OCProperties", oc_properties.into_dictionary());
        }
        if let Some(language) = language {
            catalog.set("Lang", Object::string_literal_owned(language));
        }
        if let Some(open_action) = open_action {
            catalog.set("OpenAction", open_action);
        }
        if let Some(acro_form) = acro_form {
            catalog.set("AcroForm", acro_form.into_dictionary());
        }

        catalog
    }
}

/// The catalog's `/AcroForm` dictionary.
///
/// Table 218 – Entries in the interactive form dictionary
#[derive(Debug, Clone, PartialEq)]
pub struct AcroFormDictionary {
    /// `/Fields`: the top-level fields.
    pub fields: Vec<ObjectId>,
    /// The font dictionary listed under `/DR /Font`, the fonts fields may use.
    pub fonts: ObjectId,
    /// `/DA`: default appearance for fields that do not set their own.
    pub default_appearance: String,
}
impl PdfDirectoryType for AcroFormDictionary {
    fn dictionary_type_key() -> &'static str {
        "AcroForm"
    }
    fn into_dictionary(self) -> Dictionary {
        let AcroFormDictionary {
            fields,
            fonts,
            default_appearance,
        } = self;
        dictionary! {
            "Fields" => Object::Array(fields.into_iter().map(Object::from).collect()),
            "DR" => dictionary! { "Font" => fonts },
            "DA" => Object::string_literal_owned(default_appearance)
        }
    }
}

/// A resource dictionary: the named fonts, `XObjects`, and properties content can use.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Resources {
    /// `/Font`
    pub font: Option<ReferenceOrObject<Dictionary>>,
    /// `/XObject`
    pub xobject: Option<ReferenceOrObject<Dictionary>>,
    /// `/Properties`, which maps names to optional content groups.
    pub properties: Option<Dictionary>,
    /// `/ColorSpace`
    pub color_space: Option<ReferenceOrObject<Dictionary>>,
    /// `/ExtGState`
    pub ext_g_state: Option<ReferenceOrObject<Dictionary>>,
}
impl PdfDirectoryType for Resources {
    fn dictionary_type_key() -> &'static str {
        "Resources"
    }
    fn into_dictionary(self) -> Dictionary {
        let Resources {
            font,
            xobject,
            properties,
            color_space,
            ext_g_state,
        } = self;
        let mut dict = Dictionary::new();
        if let Some(font) = font {
            dict.set("Font", font);
        }
        if let Some(xobject) = xobject {
            dict.set("XObject", xobject);
        }
        if let Some(properties) = properties {
            dict.set("Properties", properties);
        }
        if let Some(color_space) = color_space {
            dict.set("ColorSpace", color_space);
        }
        if let Some(ext_g_state) = ext_g_state {
            dict.set("ExtGState", ext_g_state);
        }
        dict
    }
}

/// Page object
///
/// 7.7.3.3 Page Tree
pub struct Page {
    /// An array of content stream object ids
    ///
    /// If the array is only 1 it will be written as a single object
    pub contents_id: Vec<ObjectId>,
    /// The parent `/Pages` node.
    pub parent_id: ObjectId,
    /// Resource dictionary. When `None`, resources are inherited from the parent.
    pub resources_id: Option<ObjectId>,
    /// `/MediaBox`: the page's full size.
    pub media_box: Vec<Object>,
    /// `/CropBox`: the visible region.
    pub crop_box: Option<Vec<Object>>,
    /// `/ArtBox`: the meaningful content region.
    pub art_box: Option<Vec<Object>>,
    /// `/BleedBox`: the clipping region for production output.
    pub bleed_box: Option<Vec<Object>>,
    /// `/TrimBox`: the finished page size after trimming.
    pub trim_box: Option<Vec<Object>>,
    /// `/Rotate`: clockwise rotation in multiples of 90 degrees.
    pub rotation: Option<Object>,
    /// `/Annots`: annotations on the page, such as form field widgets.
    pub annots: Vec<ObjectId>,
}
impl PdfDirectoryType for Page {
    fn dictionary_type_key() -> &'static str {
        "Page"
    }

    fn into_dictionary(self) -> Dictionary {
        let Page {
            contents_id,
            parent_id,
            resources_id,
            media_box,
            crop_box,
            art_box,
            bleed_box,
            trim_box,
            rotation,
            annots,
        } = self;
        let mut dictionary = dictionary! {
            "Type" => Object::name("Page"),
            "Parent" => parent_id,
            "MediaBox" => media_box,
            "Contents" => Object::maybe_array(contents_id)
        };

        if let Some(resources_id) = resources_id {
            dictionary.set("Resources", resources_id);
        }
        if let Some(crop_box) = crop_box {
            dictionary.set("CropBox", crop_box);
        }
        if let Some(art_box) = art_box {
            dictionary.set("ArtBox", art_box);
        }
        if let Some(bleed_box) = bleed_box {
            dictionary.set("BleedBox", bleed_box);
        }
        if let Some(trim_box) = trim_box {
            dictionary.set("TrimBox", trim_box);
        }
        if let Some(rotation) = rotation {
            dictionary.set("Rotate", rotation);
        }
        if !annots.is_empty() {
            dictionary.set(
                "Annots",
                Object::Array(annots.into_iter().map(Object::from).collect()),
            );
        }
        dictionary
    }
}
/// An optional content group (layer) dictionary.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct OptionalContentGroup {
    //    pub intent: Option<Vec<String>>,
    // TODO Intent and Usage
    /// Name shown in the viewer's layer panel.
    pub name: String,
}
impl PdfDirectoryType for OptionalContentGroup {
    fn dictionary_type_key() -> &'static str {
        "OCG"
    }
    fn into_dictionary(self) -> Dictionary {
        let OptionalContentGroup { name } = self;
        let mut dict = Dictionary::new();
        dict.set("Type", Object::name(Self::dictionary_type_key()));
        dict.set("Name", Object::string_literal_owned(name));
        dict
    }
}
/// The catalog's `/OCProperties` dictionary, which lists every layer in the document.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct OptionalContentProperties {
    /// `/OCGs`: every optional content group.
    pub ocgs: Vec<ObjectId>,
    /// `/D`: the default configuration.
    pub d: OptionalContentConfiguration,
}
impl PdfDirectoryType for OptionalContentProperties {
    fn dictionary_type_key() -> &'static str {
        "OCProperties"
    }
    fn into_dictionary(self) -> Dictionary {
        let OptionalContentProperties { ocgs, d } = self;
        let ocgs_array = Object::Array(ocgs.into_iter().map(Object::from).collect());
        let main_config: Dictionary = d.into();
        let mut dict = Dictionary::new();
        dict.set("OCGs", ocgs_array);
        dict.set("D", main_config);
        dict
    }
}
/// An optional content configuration: which layers are initially visible.
///
/// Its fields are not written yet. It is always written as an empty dictionary, so viewers use
/// their defaults (all layers on).
#[derive(Debug, Clone, PartialEq, Default)]

pub struct OptionalContentConfiguration {
    /// Groups this configuration covers.
    pub ocgs: Vec<ObjectId>,
    /// `/BaseState`: the initial state of groups not listed in `on` or `off`.
    pub base_state: Dictionary,
    /// `/ON`: groups that start visible.
    pub on: Vec<ObjectId>,
    /// `/OFF`: groups that start hidden.
    pub off: Vec<ObjectId>,
}

impl From<OptionalContentConfiguration> for Dictionary {
    fn from(_: OptionalContentConfiguration) -> Self {
        Dictionary::new()
    }
}
