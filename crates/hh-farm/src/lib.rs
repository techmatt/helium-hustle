//! The farm's wasm bundle (308): conductor's remote workers play a read's careers in a
//! browser tab with `hh_sim::farm`, the code the native `hh-sim farm` runs. No rules and no
//! sim code live here.
//!
//! JS sees (through `farm.mjs`, which `scripts/farm/build.mjs` writes beside the wasm):
//! `init()` (which hands over the file tree, `set_files`), `fingerprint() -> string`,
//! `run(first, count, args) -> string` (seeds `first .. first + count`, a JSON line each) and
//! `engine() -> string`. Errors are thrown.

use std::cell::RefCell;
use std::sync::Arc;

use hh_sim::files::Tree;
use wasm_bindgen::prelude::*;

thread_local! {
    static TREE: RefCell<Option<Arc<Tree>>> = const { RefCell::new(None) };
}

fn tree() -> Result<Arc<Tree>, String> {
    TREE.with(|t| t.borrow().clone()).ok_or_else(|| "no file tree: init() hands it over first".to_string())
}

/// A seed or count from JS: a whole number a double holds exactly.
fn whole(what: &str, v: f64) -> Result<u64, String> {
    if v.fract() != 0.0 || !(0.0..=9_007_199_254_740_991.0).contains(&v) {
        return Err(format!("{what} must be a whole number from 0 to 2^53 - 1, not {v}"));
    }
    Ok(v as u64)
}

#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(js_namespace = console)]
    fn error(s: &str);
}

/// The farm's file tree (`files.mjs`, path to text, as JSON): what every read's files come
/// from. Also sets the panic hook: a panic's message goes to the console before wasm's
/// `unreachable` (the worker's log shows why a shard died).
#[wasm_bindgen]
pub fn set_files(json: &str) -> Result<(), JsError> {
    std::panic::set_hook(Box::new(|info| error(&format!("hh-farm panicked: {info}"))));
    let t: Tree = serde_json::from_str(json).map_err(|e| JsError::new(&format!("files: {e}")))?;
    TREE.with(|x| *x.borrow_mut() = Some(Arc::new(t)));
    Ok(())
}

/// The worker's fingerprint (`hh-sim farm --fingerprint`'s line, without its newline).
#[wasm_bindgen]
pub fn fingerprint() -> Result<String, JsError> {
    let go = || hh_sim::farm::fingerprint(tree()?);
    go().map_err(|e| JsError::new(&e))
}

/// A shard: seeds `first .. first + count` of the read `args` names.
#[wasm_bindgen]
pub fn run(first: f64, count: f64, args: &str) -> Result<String, JsError> {
    let go = || hh_sim::farm::run_joined(whole("first", first)?, whole("count", count)?, args, tree()?);
    go().map_err(|e| JsError::new(&e))
}

/// The engine this bundle plays as.
#[wasm_bindgen]
pub fn engine() -> String {
    if cfg!(target_arch = "wasm32") { "wasm" } else { "native" }.to_string()
}
