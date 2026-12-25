//! Hashes hh-core's sources into `HH_RULES_CODE` (495): the engine code this binary is built
//! from, which the debug checkpoints are compared with (`checkpoints::rules_code`,
//! docs/checkpoints.md). Every `.rs` file but the tests', by path; blank lines and lines that
//! are only a comment are left out, so rewording a comment rebuilds nothing.

use std::path::{Path, PathBuf};

fn sources(dir: &Path, out: &mut Vec<PathBuf>) {
    let entries = std::fs::read_dir(dir).unwrap_or_else(|e| panic!("{}: {e}", dir.display()));
    for path in entries.map(|e| e.expect("a directory entry").path()) {
        if path.is_dir() {
            if path.file_name().is_some_and(|n| n != "tests") {
                sources(&path, out);
            }
        } else if path.extension().is_some_and(|x| x == "rs") {
            out.push(path);
        }
    }
}

fn main() {
    let root = Path::new("../hh-core/src");
    let mut files = Vec::new();
    sources(root, &mut files);
    let name = |p: &Path| p.strip_prefix(root).expect("under the root").to_string_lossy().replace('\\', "/");
    files.sort_by_key(|p| name(p));
    // FNV-1a, as `hh_core::hash::fnv1a64`: a build script can't call the crate it hashes.
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    let mut add = |s: &str| {
        for b in s.bytes().chain([0]) {
            h = (h ^ u64::from(b)).wrapping_mul(0x0100_0000_01b3);
        }
    };
    println!("cargo:rerun-if-changed=build.rs");
    for p in &files {
        // Each file, never the folder: a tests/ edit then rebuilds nothing. A new module is
        // named in a file listed here.
        println!("cargo:rerun-if-changed={}", p.display());
        add(&name(p));
        let text = std::fs::read_to_string(p).unwrap_or_else(|e| panic!("{}: {e}", p.display()));
        for line in text.lines().map(str::trim).filter(|l| !l.is_empty() && !l.starts_with("//")) {
            add(line);
        }
    }
    println!("cargo:rustc-env=HH_RULES_CODE={h:016x}");
}
