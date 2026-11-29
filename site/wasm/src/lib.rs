//! Example documents for the tux-pdf showcase site.
//!
//! Each module in [`examples`] takes a `Params` struct deserialized from the page's form and
//! builds a [`PdfDocument`].
pub mod examples;

use serde::de::DeserializeOwned;
use tux_pdf::document::PdfDocument;
use wasm_bindgen::prelude::*;

#[wasm_bindgen(start)]
fn start() {
    console_error_panic_hook::set_once();
}

/// Builds the example named `example` from the form values in `params` and returns PDF bytes.
#[wasm_bindgen]
pub fn generate(example: &str, params: JsValue) -> Result<Vec<u8>, JsError> {
    use examples::*;
    let result = match example {
        "hello_world" => run(params, hello_world::build),
        "table" => run(params, table::build),
        "shapes" => run(params, shapes::build),
        "forms" => run(params, forms::build),
        "images" => run(params, images::build),
        other => Err(anyhow::anyhow!("Unknown example: {other}")),
    };
    result.map_err(|err| JsError::new(&format!("{err:#}")))
}

fn run<P: DeserializeOwned>(
    params: JsValue,
    build: fn(P) -> anyhow::Result<PdfDocument>,
) -> anyhow::Result<Vec<u8>> {
    let params = serde_wasm_bindgen::from_value(params)
        .map_err(|err| anyhow::anyhow!("Invalid parameters: {err}"))?;
    examples::render(build(params)?)
}
