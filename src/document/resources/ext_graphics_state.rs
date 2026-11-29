use std::collections::BTreeMap;

use tux_pdf_low::types::{Dictionary, Object};

use super::{IdRng, IdType, ObjectMapType};

/// Identifies a graphics state registered in an [`ExtGraphicsStateMap`].
#[derive(Debug, PartialEq, Clone, Eq, PartialOrd, Ord, Hash)]
pub struct ExtGraphicsStateId(pub(crate) String);
impl IdType for ExtGraphicsStateId {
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
        "ExtGState"
    }
}

/// Graphics state parameters that have no content-stream operator of their own, written as an
/// `/ExtGState` resource and applied with `gs`.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct ExtGraphicsState {
    /// `/ca`: opacity of fills, text, and images, from `0.0` (invisible) to `1.0`.
    pub fill_alpha: Option<f32>,
    /// `/CA`: opacity of strokes, from `0.0` (invisible) to `1.0`.
    pub stroke_alpha: Option<f32>,
}
impl ExtGraphicsState {
    /// A state that sets both fill and stroke opacity. Images use the fill opacity.
    pub fn opacity(alpha: f32) -> Self {
        Self {
            fill_alpha: Some(alpha),
            stroke_alpha: Some(alpha),
        }
    }
    /// Sets the fill opacity.
    pub fn with_fill_alpha(mut self, alpha: f32) -> Self {
        self.fill_alpha = Some(alpha);
        self
    }
    /// Sets the stroke opacity.
    pub fn with_stroke_alpha(mut self, alpha: f32) -> Self {
        self.stroke_alpha = Some(alpha);
        self
    }
    fn into_dictionary(self) -> Dictionary {
        let mut dict = Dictionary::new();
        dict.set("Type", Object::name("ExtGState"));
        if let Some(alpha) = self.fill_alpha {
            dict.set("ca", Object::Real(alpha.clamp(0.0, 1.0)));
        }
        if let Some(alpha) = self.stroke_alpha {
            dict.set("CA", Object::Real(alpha.clamp(0.0, 1.0)));
        }
        dict
    }
}

/// The graphics states registered on a document.
#[derive(Debug, PartialEq, Default, Clone)]
pub struct ExtGraphicsStateMap {
    /// Graphics states keyed by ID.
    pub map: BTreeMap<ExtGraphicsStateId, ExtGraphicsState>,
    pub(crate) id_rng: IdRng,
}
impl ExtGraphicsStateMap {
    /// Registers a graphics state and returns its ID. Registering an identical state again
    /// returns the existing ID.
    pub fn add_graphics_state(&mut self, state: ExtGraphicsState) -> ExtGraphicsStateId {
        if let Some((id, _)) = self.map.iter().find(|(_, existing)| **existing == state) {
            return id.clone();
        }
        let id = self.new_id();
        self.map.insert(id.clone(), state);
        id
    }
    /// Returns the graphics state with this ID, if any.
    pub fn get(&self, id: &ExtGraphicsStateId) -> Option<&ExtGraphicsState> {
        self.map.get(id)
    }
    /// Returns `true` if no graphics states are registered.
    pub fn is_empty(&self) -> bool {
        self.map.is_empty()
    }
    /// Builds the `/ExtGState` resource dictionary.
    pub(crate) fn dictionary(self) -> Dictionary {
        let mut dict = Dictionary::new();
        for (id, state) in self.map {
            dict.set(id.into_string(), state.into_dictionary());
        }
        dict
    }
}
impl ObjectMapType for ExtGraphicsStateMap {
    type IdType = ExtGraphicsStateId;

    fn has_id(&self, id: &Self::IdType) -> bool {
        self.map.contains_key(id)
    }
    fn id_rng(&self) -> &IdRng {
        &self.id_rng
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn identical_states_share_an_id() {
        let mut map = ExtGraphicsStateMap::default();
        let a = map.add_graphics_state(ExtGraphicsState::opacity(0.5));
        let b = map.add_graphics_state(ExtGraphicsState::opacity(0.5));
        let c = map.add_graphics_state(ExtGraphicsState::opacity(0.25));
        assert_eq!(a, b);
        assert_ne!(a, c);
    }
}
