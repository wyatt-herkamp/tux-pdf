use core::fmt;
use std::{
    collections::BTreeMap,
    fmt::{Display, Formatter},
};

use crate::{
    document::types::OptionalContentGroup,
    graphics::{LayerType, PdfObject},
};

use super::{IdRng, IdType, ObjectMapType};

/// The layers (optional content groups) registered on a document.
#[derive(Debug, PartialEq, Default, Clone)]
pub struct PdfLayerMap {
    /// Layers keyed by ID.
    pub map: BTreeMap<LayerId, Layer>,
    pub(crate) id_rng: IdRng,
}
impl PdfLayerMap {
    /// Returns the layer with this ID, if any.
    pub fn get_layer(&self, id: &LayerId) -> Option<&Layer> {
        self.map.get(id)
    }
    /// Returns the layer with this ID mutably, for adding content to it.
    pub fn get_layer_mut(&mut self, id: &LayerId) -> Option<&mut Layer> {
        self.map.get_mut(id)
    }
    /// Returns a copy of the layer's content, if the layer exists.
    pub fn clone_layer_content(&self, id: &LayerId) -> Option<Vec<PdfObject>> {
        self.map.get(id).map(|layer| layer.operations.clone())
    }

    /// Creates an empty layer named `name` and returns its new random ID.
    pub fn create_layer(&mut self, name: &str) -> LayerId {
        let id = self.new_id();
        self.map.insert(id.clone(), Layer::new(name));
        id
    }
}
impl ObjectMapType for PdfLayerMap {
    type IdType = LayerId;

    fn has_id(&self, id: &Self::IdType) -> bool {
        self.map.contains_key(id)
    }
    fn id_rng(&self) -> &IdRng {
        &self.id_rng
    }
}
/// Identifies a [`Layer`] registered in a [`PdfLayerMap`].
#[derive(Debug, PartialEq, Clone, Eq, PartialOrd, Ord, Hash)]
pub struct LayerId(pub(crate) String);
impl IdType for LayerId {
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
        "Layer"
    }
}
/// A layer in a PDF document
///
/// A layer is an optional content group that can be used to hide or show content in a PDF document.
///
/// They also create their own Content Stream meaning if you have a a header that is repeated on every page
///
/// This could be a good way to save some space in the PDF file.
#[derive(Debug, PartialEq, Clone, Default)]
pub struct Layer {
    /// Name shown in the viewer's layer panel.
    pub name: String,
    /// Content drawn on this layer.
    pub operations: Vec<PdfObject>,
    /// Application that created the layer.
    pub creator: Option<String>,
    /// Intended use of the layer.
    pub intent: LayerIntent,
    /// Kind of content the layer holds.
    pub usage: LayerSubtype,
}
impl LayerType for Layer {
    fn add_to_layer(&mut self, object: impl Into<PdfObject>) -> Result<(), crate::TuxPdfError> {
        self.operations.push(object.into());
        Ok(())
    }
}
impl Layer {
    /// Creates an empty layer named `name`.
    pub fn new(name: &str) -> Self {
        Self {
            name: name.to_string(),
            ..Default::default()
        }
    }

    /// Sets [`creator`](Self::creator).
    pub fn set_creator(&mut self, creator: impl Into<String>) {
        self.creator = Some(creator.into());
    }
    /// Sets [`intent`](Self::intent).
    pub fn set_intent(&mut self, intent: LayerIntent) {
        self.intent = intent;
    }
    /// Sets [`usage`](Self::usage).
    pub fn set_usage(&mut self, usage: LayerSubtype) {
        self.usage = usage;
    }
    pub(crate) fn create_ocg_dictionary(&self) -> OptionalContentGroup {
        OptionalContentGroup {
            name: self.name.clone(),
        }
    }
}

/// The kind of content a layer holds.
#[derive(Debug, PartialEq, Clone, Default)]
pub enum LayerSubtype {
    /// General artwork.
    #[default]
    Artwork,
}
/// The intended use of a layer (the optional content group `/Intent`).
#[derive(Debug, PartialEq, Clone, Default)]
pub enum LayerIntent {
    /// Content meant for viewing.
    View,
    /// Content meant for design work, such as guides or annotations.
    #[default]
    Design,
}
impl AsRef<str> for LayerSubtype {
    fn as_ref(&self) -> &str {
        match self {
            LayerSubtype::Artwork => "Artwork",
        }
    }
}
impl Display for LayerSubtype {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.as_ref())
    }
}
