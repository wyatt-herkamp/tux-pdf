use std::sync::Mutex;

use rand::{Rng, RngExt, SeedableRng, distr::Alphanumeric, rngs::StdRng};

/// Source of randomness for resource IDs.
///
/// Unseeded, it draws from the thread RNG. Seeded, ID generation is reproducible so identical
/// documents produce byte-identical PDFs.
#[derive(Default)]
pub struct IdRng(Mutex<Option<StdRng>>);

impl IdRng {
    pub(crate) fn seed(&self, seed: u64) {
        *self.lock() = Some(StdRng::seed_from_u64(seed));
    }

    fn lock(&self) -> std::sync::MutexGuard<'_, Option<StdRng>> {
        self.0
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
    }

    pub(crate) fn random_string(&self, length: usize) -> String {
        match self.lock().as_mut() {
            Some(rng) => sample_string(rng, length),
            None => sample_string(&mut rand::rng(), length),
        }
    }
}

fn sample_string(rng: &mut impl Rng, length: usize) -> String {
    rng.sample_iter(&Alphanumeric)
        .take(length)
        .map(char::from)
        .collect()
}

impl Clone for IdRng {
    fn clone(&self) -> Self {
        let forked = self.lock().as_mut().map(StdRng::from_rng);
        Self(Mutex::new(forked))
    }
}

impl std::fmt::Debug for IdRng {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_tuple("IdRng")
            .field(&if self.lock().is_some() {
                "seeded"
            } else {
                "thread"
            })
            .finish()
    }
}

/// Equality ignores RNG state so maps holding an `IdRng` compare by their contents.
impl PartialEq for IdRng {
    fn eq(&self, _: &Self) -> bool {
        true
    }
}

/// Returns a string of `length` random alphanumeric characters from the thread RNG.
pub(crate) fn random_character_string(length: usize) -> String {
    sample_string(&mut rand::rng(), length)
}
