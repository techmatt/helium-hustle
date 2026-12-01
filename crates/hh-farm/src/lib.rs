//! The farm's wasm bundle (183): conductor's remote workers play a search batch's cases
//! in a browser tab with `hh_sim::farm`, the code the native `hh-sim farm` runs. No rules
//! and no sim code live here.
//!
//! JS sees (through `farm.mjs`, which `scripts/farm/build.mjs` writes beside the wasm):
//! `init()`, `fingerprint() -> string`, `run(first, count, args) -> string` (cases
//! `first .. first + count`, one line each) and `engine() -> string`. Errors are thrown.

use wasm_bindgen::prelude::*;

/// A case index or count from JS: a whole number a double holds exactly.
fn whole(what: &str, v: f64) -> Result<usize, String> {
    if v.fract() != 0.0 || !(0.0..=4_294_967_295.0).contains(&v) {
        return Err(format!("{what} must be a whole number from 0 to 2^32 - 1, not {v}"));
    }
    Ok(v as usize)
}

/// The worker's fingerprint (`hh-sim farm --fingerprint`'s line, without its newline).
#[wasm_bindgen]
pub fn fingerprint() -> Result<String, JsError> {
    hh_sim::farm::fingerprint().map_err(|e| JsError::new(&e))
}

/// A shard: cases `first .. first + count` of the batch `args` names.
#[wasm_bindgen]
pub fn run(first: f64, count: f64, args: &str) -> Result<String, JsError> {
    let go = || hh_sim::farm::run_text(whole("first", first)?, whole("count", count)?, args);
    go().map_err(|e| JsError::new(&e))
}

/// The engine this bundle plays as.
#[wasm_bindgen]
pub fn engine() -> String {
    if cfg!(target_arch = "wasm32") { "wasm" } else { "native" }.to_string()
}
