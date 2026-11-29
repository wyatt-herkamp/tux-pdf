// Utility functions for the tests. These do not reference the crate itself and are all marked as allow(dead_code)

#[allow(dead_code)]
pub fn init_logger() {
    use tracing::{error, info, level_filters::LevelFilter};
    use tracing_subscriber::{Layer, filter, layer::SubscriberExt, util::SubscriberInitExt};
    static ONCE: std::sync::Once = std::sync::Once::new();
    ONCE.call_once(|| {
        let stdout_log = tracing_subscriber::fmt::layer().pretty().without_time();
        tracing_subscriber::registry()
            .with(
                stdout_log.with_filter(
                    filter::Targets::new()
                        .with_target("tux_pdf", LevelFilter::TRACE)
                        .with_target("tux_pdf_low", LevelFilter::DEBUG),
                ),
            )
            .init();
    });
    info!("Logger initialized");
    error!("This is an error message");
}
#[allow(dead_code)]
pub fn images_dir() -> std::path::PathBuf {
    std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("tests")
        .join("images")
}
#[allow(dead_code)]
pub fn fonts_dir() -> std::path::PathBuf {
    std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("tests")
        .join("fonts")
}
/// Returns the destination directory for the tests
///
/// All output files should be saved to this location
#[allow(dead_code)]
pub fn destination_dir() -> std::path::PathBuf {
    let folder = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("tests")
        .join("output");
    if !folder.exists() {
        std::fs::create_dir_all(&folder).unwrap();
    }
    folder
}

#[allow(dead_code)]
pub fn does_end_with_ttf(path: impl AsRef<std::path::Path>) -> bool {
    path.as_ref().extension().is_some_and(|ext| ext == "ttf")
}

/// Seed for reproducible test output, read from `TUX_PDF_TEST_SEED`.
#[allow(dead_code)]
pub fn test_seed() -> Option<u64> {
    std::env::var("TUX_PDF_TEST_SEED").ok().map(|seed| {
        seed.parse()
            .expect("TUX_PDF_TEST_SEED must be an unsigned integer")
    })
}

/// Creation date stamped into test PDFs.
///
/// Reads `TUX_PDF_TEST_CREATION_DATE` (e.g. `2024-01-01T00:00:00Z` or
/// `2024-01-01T00:00:00Z[UTC]`) so output can be compared byte-for-byte across runs.
#[allow(dead_code)]
pub fn test_creation_date() -> jiff::ZonedDateTime {
    let Ok(value) = std::env::var("TUX_PDF_TEST_CREATION_DATE") else {
        return jiff::ZonedDateTime::now();
    };
    value
        .parse::<jiff::ZonedDateTime>()
        .or_else(|_| {
            value
                .parse::<jiff::Timestamp>()
                .map(|ts| ts.to_zoned_datetime(jiff::tz::TimeZone::UTC))
        })
        .unwrap_or_else(|err| panic!("Invalid TUX_PDF_TEST_CREATION_DATE {value:?}: {err}"))
}

/// RNG for test data. Seeded from [`test_seed`] when set.
#[allow(dead_code)]
pub fn test_rng() -> rand::rngs::StdRng {
    use rand::SeedableRng;
    match test_seed() {
        Some(seed) => rand::rngs::StdRng::seed_from_u64(seed),
        None => rand::rngs::StdRng::from_rng(&mut rand::rng()),
    }
}
