//! The files a career reads (a config, a program set, a loadout), from disk or from the
//! farm's tree (308, `farm.rs`). A farm run reads only its tree, natively and in wasm alike,
//! so a shard reads the same bytes on every worker: native walks the disk into it, the wasm
//! bundle is handed the copy `scripts/farm/build.mjs` walked from the same folders.
//!
//! The tree is per thread (`pool::par_map` passes it on to its workers), so a test that
//! farms never changes what another test reads.

use std::cell::RefCell;
use std::collections::BTreeMap;
use std::sync::Arc;

use hh_core::hash;

/// The folders the tree holds, relative to the repo root: every config, and each item's
/// `farm/` folder under its results (a candidate program set or config a tuning item farms).
pub const ROOTS: &str = "configs/**, experiments/results/*/farm/**";

/// The file kinds the tree holds (text a career reads; build.mjs takes the same).
pub const KINDS: [&str; 2] = [".json", ".txt"];

/// The farm's files: repo-relative path (`/`-separated) to text.
#[derive(Debug, Clone, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Tree(pub BTreeMap<String, String>);

thread_local! {
    static TREE: RefCell<Option<Arc<Tree>>> = const { RefCell::new(None) };
}

/// `path` as the tree keys it: `/` for `\`, no leading `./`, a `..` after a folder resolved.
pub fn key(path: &str) -> String {
    let p = path.replace('\\', "/");
    let mut s = p.as_str();
    while let Some(rest) = s.strip_prefix("./") {
        s = rest;
    }
    let mut parts: Vec<&str> = Vec::new();
    for part in s.split('/') {
        if part == ".." && parts.last().is_some_and(|p| *p != "..") {
            parts.pop();
        } else {
            parts.push(part);
        }
    }
    parts.join("/")
}

impl Tree {
    /// Whether the tree holds `key` by the root and kind rules (build.mjs's `wanted`).
    pub fn wanted(key: &str) -> bool {
        if !KINDS.iter().any(|k| key.ends_with(k)) {
            return false;
        }
        if key.starts_with("configs/") {
            return true;
        }
        let parts: Vec<&str> = key.split('/').collect();
        parts.len() > 4 && parts[0] == "experiments" && parts[1] == "results" && parts[3] == "farm"
    }

    /// The tree walked from `root` (the repo root): every wanted file under `configs/` and
    /// `experiments/results/*/farm/`.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn from_disk(root: &std::path::Path) -> Result<Tree, String> {
        fn walk(root: &std::path::Path, rel: &str, out: &mut BTreeMap<String, String>) -> Result<(), String> {
            let dir = root.join(rel);
            let Ok(entries) = std::fs::read_dir(&dir) else { return Ok(()) };
            for e in entries {
                let e = e.map_err(|e| format!("{}: {e}", dir.display()))?;
                let name = e.file_name().to_string_lossy().into_owned();
                let k = format!("{rel}/{name}");
                let ty = e.file_type().map_err(|e| format!("{k}: {e}"))?;
                if ty.is_dir() {
                    walk(root, &k, out)?;
                } else if Tree::wanted(&k) {
                    let text = std::fs::read_to_string(e.path()).map_err(|e| format!("{k}: {e}"))?;
                    out.insert(k, text);
                }
            }
            Ok(())
        }
        let mut out = BTreeMap::new();
        walk(root, "configs", &mut out)?;
        if let Ok(items) = std::fs::read_dir(root.join("experiments/results")) {
            // Real folders only, as build.mjs's `Dirent.isDirectory()` (a link is skipped on both).
            for item in items.flatten().filter(|i| i.file_type().is_ok_and(|t| t.is_dir())) {
                let name = item.file_name().to_string_lossy().into_owned();
                walk(root, &format!("experiments/results/{name}/farm"), &mut out)?;
            }
        }
        Ok(Tree(out))
    }

    /// FNV-1a over each path and text in order: the tree's part of the fingerprint.
    pub fn hash(&self) -> String {
        let mut bytes = Vec::new();
        for (k, v) in &self.0 {
            bytes.extend_from_slice(k.as_bytes());
            bytes.push(0);
            bytes.extend_from_slice(v.as_bytes());
            bytes.push(0);
        }
        hash::hex(hash::fnv1a64(&bytes))
    }
}

/// FNV-1a, 64 bits, as hex (the fingerprint's hashes).
pub fn fnv(s: &str) -> String {
    hash::hex(hash::fnv1a64(s.as_bytes()))
}

/// This thread's tree, if a farm run set one.
pub fn current() -> Option<Arc<Tree>> {
    TREE.with(|t| t.borrow().clone())
}

/// Runs `f` with `tree` as this thread's files (`None`: the disk), then restores the old.
pub fn with_tree<R>(tree: Option<Arc<Tree>>, f: impl FnOnce() -> R) -> R {
    let old = TREE.with(|t| std::mem::replace(&mut *t.borrow_mut(), tree));
    struct Restore(Option<Option<Arc<Tree>>>);
    impl Drop for Restore {
        fn drop(&mut self) {
            let old = self.0.take().flatten();
            TREE.with(|t| *t.borrow_mut() = old);
        }
    }
    let _restore = Restore(Some(old));
    f()
}

fn missing(path: &str) -> String {
    format!("{path}: not in the farm's file tree ({ROOTS}; {} files only)", KINDS.join(" and "))
}

/// A file's text: from the tree when one is set, else from disk (native; wasm has none).
pub fn read(path: &str) -> Result<String, String> {
    if let Some(t) = current() {
        return t.0.get(&key(path)).cloned().ok_or_else(|| missing(path));
    }
    disk(path)
}

#[cfg(not(target_arch = "wasm32"))]
fn disk(path: &str) -> Result<String, String> {
    std::fs::read_to_string(path).map_err(|e| format!("{path}: {e}"))
}

#[cfg(target_arch = "wasm32")]
fn disk(path: &str) -> Result<String, String> {
    Err(format!("{path}: no files to read in wasm outside a farm run"))
}

/// The `.txt` files directly in folder `dir`, as (file stem, text), by file name; an
/// error when the folder is missing or unreadable.
pub fn texts_in(dir: &str) -> Result<Vec<(String, String)>, String> {
    if let Some(t) = current() {
        let prefix = format!("{}/", key(dir).trim_end_matches('/'));
        let found: Vec<(String, String)> = t
            .0
            .range(prefix.clone()..)
            .take_while(|(k, _)| k.starts_with(&prefix))
            .filter_map(|(k, v)| {
                let name = &k[prefix.len()..];
                (!name.contains('/')).then(|| name.strip_suffix(".txt").map(|s| (s.to_string(), v.clone()))).flatten()
            })
            .collect();
        if found.is_empty() {
            return Err(missing(dir));
        }
        return Ok(found);
    }
    disk_texts(dir)
}

#[cfg(not(target_arch = "wasm32"))]
fn disk_texts(dir: &str) -> Result<Vec<(String, String)>, String> {
    let mut files: Vec<_> = std::fs::read_dir(dir)
        .map_err(|e| format!("{dir}: {e}"))?
        .filter_map(|e| e.ok().map(|e| e.path()))
        .filter(|p| p.is_file() && p.extension().is_some_and(|x| x == "txt"))
        .collect();
    files.sort();
    files
        .into_iter()
        .map(|f| {
            let name = f.file_stem().and_then(|s| s.to_str()).unwrap_or_default().to_string();
            std::fs::read_to_string(&f).map(|t| (name, t)).map_err(|e| format!("{}: {e}", f.display()))
        })
        .collect()
}

#[cfg(target_arch = "wasm32")]
fn disk_texts(dir: &str) -> Result<Vec<(String, String)>, String> {
    Err(format!("{dir}: no files to read in wasm outside a farm run"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_tree_holds_configs_and_farm_folders_only() {
        assert!(Tree::wanted("configs/baseline.json"));
        assert!(Tree::wanted("configs/sim/handsfree/hypervisor.txt"));
        assert!(Tree::wanted("experiments/results/308_x/farm/set/a.txt"));
        assert!(!Tree::wanted("experiments/results/308_x/notes.txt"));
        assert!(!Tree::wanted("experiments/results/308_x/farm/run.sh"));
        assert!(!Tree::wanted("content/buildings.json"));
        assert_eq!(key(".\\configs\\baseline.json"), "configs/baseline.json");
    }

    #[test]
    fn a_tree_reads_its_files_and_lists_a_folder() {
        let mut m = BTreeMap::new();
        m.insert("configs/a.json".to_string(), "{}".to_string());
        m.insert("configs/s/b.txt".to_string(), "b".to_string());
        m.insert("configs/s/a.txt".to_string(), "a".to_string());
        m.insert("configs/s/deeper/c.txt".to_string(), "c".to_string());
        let tree = Some(Arc::new(Tree(m)));
        with_tree(tree, || {
            assert_eq!(read("./configs/a.json").unwrap(), "{}");
            assert!(read("configs/nope.json").unwrap_err().contains("not in the farm's file tree"));
            let got = texts_in("configs/s/").unwrap();
            assert_eq!(got, [("a".to_string(), "a".to_string()), ("b".to_string(), "b".to_string())]);
            assert!(texts_in("configs/none").is_err());
        });
        assert!(current().is_none(), "the old tree comes back");
    }
}
