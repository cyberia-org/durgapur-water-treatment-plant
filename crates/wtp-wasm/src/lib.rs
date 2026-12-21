use wasm_bindgen::prelude::*;

#[wasm_bindgen]
pub fn stages_json(category: &str, query: &str) -> String {
    wtp_core::stages_json(category, query)
}

#[wasm_bindgen]
pub fn checklist_summary_json(ids_csv: &str) -> String {
    wtp_core::checklist_summary_json(ids_csv)
}

#[wasm_bindgen]
pub fn categories_json() -> String {
    wtp_core::categories_json()
}

#[wasm_bindgen]
pub fn viewport_tier(width: u32) -> String {
    wtp_core::viewport_tier(width).to_string()
}

#[wasm_bindgen]
pub fn listing_meta_json() -> String {
    wtp_core::listing_meta_json()
}

#[wasm_bindgen]
pub fn maps_url() -> String {
    wtp_core::MAPS_URL.to_string()
}
