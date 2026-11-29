use std::collections::BTreeMap;

use tux_pdf_low::{
    dictionary,
    types::{Dictionary, Object},
};

use crate::graphics::color::Cmyk;

use super::{IdRng, IdType, ObjectMapType};

/// Identifies a spot color registered in a [`SpotColorMap`].
#[derive(Debug, PartialEq, Clone, Eq, PartialOrd, Ord, Hash)]
pub struct SpotColorId(pub(crate) String);
impl IdType for SpotColorId {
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
        "SpotColor"
    }
}

/// A named colorant, such as a Pantone ink, written as a `Separation` color space.
#[derive(Debug, Clone, PartialEq)]
pub struct SpotColorDefinition {
    /// Colorant name the printer matches against, for example `PANTONE 185 C`.
    pub name: String,
    /// The CMYK color shown at full tint by devices that lack the colorant.
    pub fallback: Cmyk,
}
impl SpotColorDefinition {
    /// Creates a spot color with the given colorant name and CMYK fallback.
    pub fn new(name: impl Into<String>, fallback: Cmyk) -> Self {
        Self {
            name: name.into(),
            fallback,
        }
    }
    /// Builds `[/Separation /<name> /DeviceCMYK <tint transform>]`.
    ///
    /// The tint transform is a Type 2 (exponential, `N = 1`) function that interpolates
    /// linearly from no ink at tint `0.0` to the fallback color at tint `1.0`.
    fn into_color_space(self) -> Object {
        let Cmyk { c, m, y, k, .. } = self.fallback;
        let tint_transform = dictionary! {
            "FunctionType" => 2i64,
            "Domain" => Object::Array(vec![Object::Real(0.0), Object::Real(1.0)]),
            "C0" => Object::Array(vec![Object::Real(0.0); 4]),
            "C1" => Object::Array(vec![c, m, y, k].into_iter().map(Object::Real).collect()),
            "N" => Object::Real(1.0)
        };
        Object::Array(vec![
            Object::name("Separation"),
            Object::name(self.name),
            Object::name("DeviceCMYK"),
            tint_transform.into(),
        ])
    }
}

/// The spot colors registered on a document.
#[derive(Debug, PartialEq, Default, Clone)]
pub struct SpotColorMap {
    /// Spot colors keyed by ID.
    pub map: BTreeMap<SpotColorId, SpotColorDefinition>,
    pub(crate) id_rng: IdRng,
}
impl SpotColorMap {
    /// Registers a spot color and returns its ID.
    pub fn add_spot_color(&mut self, definition: SpotColorDefinition) -> SpotColorId {
        let id = self.new_id();
        self.map.insert(id.clone(), definition);
        id
    }
    /// Returns the spot color with this ID, if any.
    pub fn get(&self, id: &SpotColorId) -> Option<&SpotColorDefinition> {
        self.map.get(id)
    }
    /// Returns `true` if no spot colors are registered.
    pub fn is_empty(&self) -> bool {
        self.map.is_empty()
    }
    /// Builds the `/ColorSpace` resource dictionary.
    pub(crate) fn dictionary(self) -> Dictionary {
        let mut dict = Dictionary::new();
        for (id, definition) in self.map {
            dict.set(id.into_string(), definition.into_color_space());
        }
        dict
    }
}
impl ObjectMapType for SpotColorMap {
    type IdType = SpotColorId;

    fn has_id(&self, id: &Self::IdType) -> bool {
        self.map.contains_key(id)
    }
    fn id_rng(&self) -> &IdRng {
        &self.id_rng
    }
}
