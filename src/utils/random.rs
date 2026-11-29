use std::sync::Mutex;

use rand::{Rng, RngExt, SeedableRng, distr::Alphanumeric, rngs::StdRng};

/// Source of randomness for resource IDs.
///
/// Unseeded, it draws from the thread RNG when the `os-rng` feature is enabled, or from a
/// process-local counter-seeded RNG otherwise (e.g. on `wasm32-unknown-unknown`). Seeded, ID
/// generation is reproducible so identical documents produce byte-identical PDFs.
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
            None => sample_string(&mut fallback_rng(), length),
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

/// Returns a string of `length` random alphanumeric characters from the unseeded RNG.
pub(crate) fn random_character_string(length: usize) -> String {
    sample_string(&mut fallback_rng(), length)
}

#[cfg(feature = "os-rng")]
fn fallback_rng() -> impl Rng {
    rand::rng()
}

/// Without OS entropy, IDs only need to differ between calls; resource registration already
/// resolves collisions within a document.
#[cfg(not(feature = "os-rng"))]
fn fallback_rng() -> impl Rng {
    use std::sync::atomic::{AtomicU64, Ordering};
    static COUNTER: AtomicU64 = AtomicU64::new(0);
    let n = COUNTER.fetch_add(1, Ordering::Relaxed);
    StdRng::seed_from_u64(n ^ 0x9E37_79B9_7F4A_7C15)
}
