mod pdf_image;
pub use pdf_image::*;

mod form;
pub use form::*;
use std::collections::BTreeMap;
use tux_pdf_low::types::{Dictionary, Object, ReferenceOrObject, Stream};

use crate::{
    TuxPdfError,
    document::{
        DocumentWriter, PdfResources,
        types::{PdfDirectoryType, Resources},
    },
};

use super::{IdRng, IdType, ObjectMapType};
/// Identifies an [`XObject`] registered in an [`XObjectMap`].
#[derive(Debug, PartialEq, Clone, Eq, PartialOrd, Ord)]
pub struct XObjectId(pub(crate) String);
impl IdType for XObjectId {
    fn new_random(rng: &IdRng) -> Self {
        Self(rng.random_string(32))
    }
    fn add_random_suffix(self, rng: &IdRng) -> Self {
        Self(format!("{}{}", self.0, rng.random_string(8)))
    }
    fn as_str(&self) -> &str {
        &self.0
    }

    fn into_string(self) -> String {
        self.0
    }

    fn resource_category(&self) -> &'static str {
        "XObject"
    }
}
/// The `XObjects` (images and forms) registered on a document.
#[derive(Debug, PartialEq, Default, Clone)]
pub struct XObjectMap {
    /// `XObjects` keyed by ID.
    pub map: BTreeMap<XObjectId, XObject>,
    pub(crate) id_rng: IdRng,
}
impl XObjectMap {
    /// Adds an `XObject` to the map and returns the id
    pub fn add_xobject(&mut self, xobject: XObject) -> XObjectId {
        let id = self.new_id();
        self.map.insert(id.clone(), xobject);
        id
    }
    /// Returns `true` if no `XObjects` are registered.
    pub fn is_empty(&self) -> bool {
        self.map.is_empty()
    }

    /// Returns the `XObject` with this ID, if any.
    pub fn get_xobject<'resources>(
        &'resources self,
        id: &XObjectId,
    ) -> Option<XObjectRef<'resources>> {
        self.map.get(id).map(|xobject| xobject.as_ref())
    }
    /// Builds the content stream of every form.
    ///
    /// Forms are rendered while `resources` is still intact, because their content looks up
    /// fonts, images, and spot colors the same way page content does. All forms share one
    /// `/Resources` dictionary that points at the document-wide resource objects.
    pub(crate) fn render_forms(
        &self,
        resources: &PdfResources,
        writer: &mut DocumentWriter,
    ) -> Result<BTreeMap<XObjectId, Stream>, TuxPdfError> {
        let mut forms = self
            .map
            .iter()
            .filter_map(|(id, xobject)| match xobject {
                XObject::Form(form) => Some((id, form)),
                XObject::Image(_) => None,
            })
            .peekable();
        if forms.peek().is_none() {
            return Ok(BTreeMap::new());
        }
        let form_resources = Resources {
            font: Some(ReferenceOrObject::Reference(writer.font_id())),
            xobject: Some(ReferenceOrObject::Reference(writer.xobjects_id())),
            color_space: (!resources.spot_colors.is_empty())
                .then(|| ReferenceOrObject::Reference(writer.color_spaces_id())),
            ext_g_state: (!resources.graphics_states.is_empty())
                .then(|| ReferenceOrObject::Reference(writer.ext_g_states_id())),
            properties: None,
        };
        let resources_id = writer.insert_object(form_resources.into_dictionary().into());
        forms
            .map(|(id, form)| Ok((id.clone(), form.render(resources, resources_id)?)))
            .collect()
    }
    /// Writes the `XObjects` into the pdf file
    ///
    /// `forms` holds the content streams built by [`render_forms`](Self::render_forms).
    pub(crate) fn dictionary(
        self,
        mut forms: BTreeMap<XObjectId, Stream>,
        writer: &mut DocumentWriter,
    ) -> Result<Dictionary, TuxPdfError> {
        let mut xobject_dict = Dictionary::new();
        for (id, xobject) in self.map.into_iter() {
            let dictionary: Object = match xobject {
                XObject::Image(image) => {
                    let PdfXObjectImage {
                        mut image, mask, ..
                    } = *image;
                    if let Some(mask) = mask {
                        image.smask = Some(writer.insert_object(Object::from(mask.into_stream()?)));
                    }
                    image.into_stream()?.into()
                }
                XObject::Form(_) => forms
                    .remove(&id)
                    .ok_or(TuxPdfError::InvalidReference("rendered Form XObject"))?
                    .into(),
            };
            let object_id = writer.insert_object(dictionary);
            xobject_dict.set(id.to_string(), object_id);
        }
        Ok(xobject_dict)
    }
}

impl ObjectMapType for XObjectMap {
    type IdType = XObjectId;

    fn has_id(&self, id: &Self::IdType) -> bool {
        self.map.contains_key(id)
    }
    fn id_rng(&self) -> &IdRng {
        &self.id_rng
    }
}

/// An external object: content stored once and drawn by reference.
#[derive(Debug, PartialEq, Clone)]
pub enum XObject {
    /// Image `XObject`, for images
    Image(Box<PdfXObjectImage>),
    /// Form `XObject`, NOT A PDF FORM, this just allows repeatable content
    /// on a page
    Form(Box<FormXObject>),
}
impl XObject {
    /// Borrows the inner value.
    pub fn as_ref(&self) -> XObjectRef<'_> {
        match self {
            XObject::Image(image) => XObjectRef::Image(image),
            XObject::Form(form) => XObjectRef::Form(form),
        }
    }
}

impl From<PdfXObjectImage> for XObject {
    fn from(image: PdfXObjectImage) -> Self {
        XObject::Image(Box::new(image))
    }
}
impl From<FormXObject> for XObject {
    fn from(form: FormXObject) -> Self {
        XObject::Form(Box::new(form))
    }
}

/// A borrowed [`XObject`].
#[derive(Debug, PartialEq, Clone)]
pub enum XObjectRef<'resources> {
    /// An image.
    Image(&'resources PdfXObjectImage),
    /// A form.
    Form(&'resources FormXObject),
}
