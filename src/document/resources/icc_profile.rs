use crate::utils::random::random_character_string;

/// Identifies an embedded ICC color profile. ICC profiles are not supported yet.
#[derive(Debug, PartialEq, Clone, Eq, PartialOrd, Ord)]
pub struct IccProfileId(pub String);
impl Default for IccProfileId {
    fn default() -> Self {
        Self(random_character_string(32))
    }
}
