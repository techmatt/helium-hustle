//! The test lanes behind `cargo test-fast`, `cargo test-all` and `cargo test-slow`
//! (.cargo/config.toml; README, *Build and test*):
//!
//!     cargo test-all [cargo test args] [-- test binary args]
//!
//! builds as `cargo test --no-run --workspace --tests <cargo test args>` would
//! (`--tests` unless a target flag is given: no
//! examples), then runs every test binary at once with the test binary args: as it is for
//! `test-fast` (the tests `cargo test --workspace` runs), with `--ignored` for `test-slow`, and
//! for `test-all` both, side by side, so its longest tests start first, not in their names'
//! order behind hundreds of short ones (547), at 4 test threads a binary unless you give a number. `cargo test` runs its binaries
//! one after another, so its time is their sum; side by side a lane takes about as long as
//! its slowest binary. `-p <package>` picks which binaries run, never what is built: given to
//! cargo it resolves features for that package alone and recompiles serde and hh-core whole
//! (473: 96 s against 3 s). A test-name filter among the cargo args goes to every binary, as with
//! `cargo test`. Each binary's output prints whole when it finishes; then a line per
//! binary with its time, and the exit is 1 if any failed.
//!
//! `xtask build-sim` builds only the lanes' hh-sim, quietly (`scripts/simbuild.py`);
//! `cargo build-fast [cargo build args]` is `cargo build --profile fast -p hh-sim`;
//! `xtask build-wasm` is the cargo half of the wasm check build (`web/scripts/build-wasm.mjs`).
//!
//! All build through the build cache (`cache.rs`): a fresh worktree starts from the last
//! saved build. `--target-dir` and `--manifest-path` build without it.

mod cache;

use cache::Cache;
use std::path::{Path, PathBuf};
use std::process::{exit, Command, Stdio};
use std::time::{Instant, SystemTime};

/// `cargo test` options that take a value as the next argument (`--opt=v` needs none).
const TAKES_VALUE: &[&str] = &[
    "--exclude",
    "-j",
    "--jobs",
    "--test",
    "--bin",
    "--example",
    "--bench",
    "-F",
    "--features",
    "--target",
    "--target-dir",
    "--profile",
    "--manifest-path",
    "--color",
    "--message-format",
    "--config",
    "-Z",
    "--lockfile-path",
];

/// The worktree's root: `cargo run` names this crate's folder.
fn root() -> PathBuf {
    let here = std::env::var_os("CARGO_MANIFEST_DIR").map_or_else(|| PathBuf::from("crates/xtask"), PathBuf::from);
    here.parent().and_then(Path::parent).map(Path::to_path_buf).unwrap_or_default()
}

/// The build cache for this worktree, if it is on: cargo's target dir is `target/`, or
/// CARGO_TARGET_DIR's (docs: absolute; a relative one is taken from the working directory).
fn open_cache(name: &str, parts: &'static [&'static str]) -> Option<Cache> {
    // Other flags or profile settings make other units: they must not replace the seed.
    let odd = |k: &str| k.starts_with("CARGO_PROFILE_") || matches!(k, "RUSTFLAGS" | "CARGO_ENCODED_RUSTFLAGS");
    if std::env::vars_os().any(|(k, _)| k.to_str().is_some_and(odd)) {
        return None;
    }
    let root = root();
    let target = match std::env::var_os("CARGO_TARGET_DIR").filter(|t| !t.is_empty()) {
        Some(t) => std::path::absolute(t).ok()?,
        None => root.join("target"),
    };
    Cache::open(&root, &target, name, parts)
}

/// `cargo` with `args`, through the build cache when it can be used: its lock is held until
/// the output is in.
fn cargo(cache: Option<&Cache>, args: &[String]) -> std::io::Result<std::process::Output> {
    let mut c = Command::new(std::env::var("CARGO").unwrap_or_else(|_| "cargo".to_string()));
    c.args(args).stderr(Stdio::inherit());
    let held = cache.and_then(Cache::enter);
    if let (Some(cache), Some(_)) = (cache, &held) {
        c.current_dir(cache.src());
        if let Some(t) = std::env::var_os("CARGO_TARGET_DIR").filter(|t| !t.is_empty()) {
            c.env("CARGO_TARGET_DIR", std::path::absolute(t)?);
        }
    }
    c.output()
}

fn open_lanes() -> Option<Cache> {
    open_cache("lanes", &["debug"])
}

fn build_sim() -> ! {
    let args = ["build", "-q", "--workspace", "--profile", "test", "--bin", "hh-sim"].map(String::from);
    match cargo(open_lanes().as_ref(), &args) {
        Ok(o) => exit(o.status.code().unwrap_or(1)),
        Err(e) => {
            eprintln!("xtask: can't run cargo: {e}");
            exit(2);
        }
    }
}

/// A `--profile fast` build, saved whenever it succeeds.
fn build_fast(seed: &str, dirs: &'static [&'static str], what: &[&str], args: Vec<String>) -> ! {
    let cache = if args.iter().any(|a| own_place(a)) { None } else { open_cache(seed, dirs) };
    let first = ["build", "--profile", "fast", "--message-format=json-render-diagnostics"];
    let mut all: Vec<String> = first.iter().chain(what).map(|a| a.to_string()).collect();
    all.extend(args);
    let began = SystemTime::now();
    match cargo(cache.as_ref(), &all) {
        Ok(o) => {
            if let Some(cache) = cache.filter(|_| o.status.success()) {
                cache.save(began, &String::from_utf8_lossy(&o.stdout));
            }
            exit(o.status.code().unwrap_or(1));
        }
        Err(e) => {
            eprintln!("xtask: can't run cargo: {e}");
            exit(2);
        }
    }
}

/// A flag that builds in a place of its own: never through the build cache.
fn own_place(a: &str) -> bool {
    a.starts_with("--target-dir") || a.starts_with("--manifest-path")
}

fn main() {
    let mut args = std::env::args().skip(1);
    let lanes: &[Option<&str>] = match args.next().as_deref() {
        Some("build-sim") => build_sim(),
        Some("build-fast") => build_fast("fast", &["fast"], &["-p", "hh-sim"], args.collect()),
        Some("build-wasm") => {
            let what = ["-p", "hh-wasm", "--lib", "--target", "wasm32-unknown-unknown"];
            build_fast("wasm", &["wasm32-unknown-unknown/fast", "fast"], &what, args.collect())
        }
        Some("test-fast") => &[None][..],
        Some("test-all") => &[Some("--ignored"), None],
        Some("test-slow") => &[Some("--ignored")],
        other => {
            eprintln!(
                "xtask: expected test-fast, test-all, test-slow, build-sim, build-fast or build-wasm, got {other:?}"
            );
            exit(2);
        }
    };
    let rest: Vec<String> = args.collect();
    let split = rest.iter().position(|a| a == "--").unwrap_or(rest.len());
    let (given, after) = (&rest[..split], rest.get(split + 1..).unwrap_or(&[]));
    // Cargo's own flags stay with cargo; a bare word is a test-name filter for the binaries.
    let (mut cargo_args, mut filters, mut packages) = (Vec::new(), Vec::new(), Vec::new());
    let mut i = 0;
    while i < given.len() {
        let a = &given[i];
        if a == "-p" || a == "--package" {
            i += 1;
            let Some(p) = given.get(i) else {
                eprintln!("xtask: {a} names no package");
                exit(2);
            };
            packages.push(p.clone());
        } else if let Some(p) = a.strip_prefix("--package=").or_else(|| a.strip_prefix("-p")) {
            packages.push(p.trim_start_matches('=').to_string());
        } else if a.starts_with('-') {
            cargo_args.push(a.clone());
            if TAKES_VALUE.contains(&a.as_str()) {
                if let Some(v) = given.get(i + 1) {
                    cargo_args.push(v.clone());
                    i += 1;
                }
            }
        } else {
            filters.push(a.clone());
        }
        i += 1;
    }
    if let Some(p) = packages.iter().find(|p| !root().join("crates").join(p).is_dir()) {
        eprintln!("xtask: no package {p} in crates/");
        exit(2);
    }
    let mut build = ["test", "--no-run", "--message-format=json-render-diagnostics"].map(String::from).to_vec();
    if !cargo_args.iter().any(|a| a == "--workspace" || a == "--all") {
        build.push("--workspace".into());
    }
    // `--tests` (320): the targets with tests (the libs, tests/ and any bin with `test` on),
    // not the examples `cargo test` also builds: hh-sim's two benches, test-free, on
    // the cold build's tail. Clippy's `--all-targets` still checks them.
    const TARGETS: &[&str] = &[
        "--lib",
        "--bins",
        "--bin",
        "--tests",
        "--test",
        "--examples",
        "--example",
        "--benches",
        "--bench",
        "--all-targets",
        "--doc",
    ];
    let names_target = cargo_args.iter().any(|a| TARGETS.contains(&a.split('=').next().unwrap_or("")));
    let whole = !names_target;
    if !names_target {
        build.push("--tests".into());
    }
    let cache = if cargo_args.iter().any(|a| own_place(a)) { None } else { open_lanes() };
    build.extend(cargo_args);
    let began = SystemTime::now();
    let built = cargo(cache.as_ref(), &build).unwrap_or_else(|e| {
        eprintln!("xtask: can't run cargo: {e}");
        exit(2);
    });
    if !built.status.success() {
        exit(built.status.code().unwrap_or(1));
    }
    let mut bins: Vec<(String, PathBuf, PathBuf)> = Vec::new();
    for line in String::from_utf8_lossy(&built.stdout).lines() {
        // A test harness (its profile's `test`), not a plain binary built beside them
        // (hh-sim's CLI for its integration tests, an example).
        let profile = line.split_once("\"profile\":{").map(|(_, p)| p.split('}').next().unwrap_or(""));
        if !line.contains("\"reason\":\"compiler-artifact\"") || !profile.is_some_and(|p| p.contains("\"test\":true")) {
            continue;
        }
        let (Some(exe), Some(manifest)) = (json_str(line, "executable"), json_str(line, "manifest_path")) else {
            continue;
        };
        // Run from this worktree, not the cache's junction: another build may move it.
        let real = |p: &str| cache.as_ref().map_or_else(|| PathBuf::from(p), |c| c.real(p));
        let dir = real(&manifest).parent().unwrap().to_path_buf();
        let pkg = dir.file_name().unwrap().to_string_lossy().into_owned();
        if !packages.is_empty() && !packages.contains(&pkg) {
            continue;
        }
        let target = line.split_once("\"target\":{").map_or("", |(_, t)| t);
        let kind = target.split_once("\"kind\":[\"").and_then(|(_, r)| r.split('"').next()).unwrap_or("");
        let name = format!("{pkg} {kind} {}", json_str(target, "name").unwrap_or_default());
        bins.push((name, real(&exe), dir));
    }
    // The caller's own choice of tests stands alone.
    let chosen = after.iter().any(|a| a == "--ignored" || a == "--include-ignored");
    let lanes = if chosen { &[None][..] } else { lanes };
    // Six busy binaries at a thread a core each only take turns: 4 each ran the whole ~3 s sooner.
    const ALL_THREADS: &str = "--test-threads=4";
    let own_threads = after.iter().any(|a| a.starts_with("--test-threads"));
    let own_threads = own_threads || std::env::var_os("RUST_TEST_THREADS").is_some();
    let threads = (lanes.len() > 1 && !own_threads).then(|| ALL_THREADS.to_string());
    let start = Instant::now();
    // This run's name, for a test binary to tell what another left in it from an older run's
    // (`checkpoints::current`).
    let lane_id =
        format!("{}-{}", std::process::id(), began.duration_since(SystemTime::UNIX_EPOCH).map_or(0, |d| d.as_millis()));
    let (tx, rx) = std::sync::mpsc::channel();
    let count = bins.len();
    for (lane, (name, exe, dir)) in lanes.iter().flat_map(|l| bins.iter().cloned().map(move |b| (l, b))) {
        let name = if lane.is_some() { format!("{name}, slow lane") } else { name };
        let slow = lane.map(String::from);
        let test_args: Vec<String> =
            filters.iter().cloned().chain(slow).chain(threads.clone()).chain(after.iter().cloned()).collect();
        let (tx, lane_id) = (tx.clone(), lane_id.clone());
        std::thread::spawn(move || {
            let t = Instant::now();
            let mut test = Command::new(&exe);
            test.args(&test_args).current_dir(&dir).env("CARGO_MANIFEST_DIR", &dir).env("HH_LANE", lane_id);
            let out = test.output();
            tx.send((name, out, t.elapsed().as_secs_f64())).unwrap();
        });
    }
    drop(tx);
    let mut times = Vec::new();
    let mut failed = false;
    for (name, out, secs) in rx {
        println!("==== {name} ({secs:.1} s)");
        let ok = match out {
            Ok(o) => {
                print!("{}", String::from_utf8_lossy(&o.stdout));
                eprint!("{}", String::from_utf8_lossy(&o.stderr));
                o.status.success()
            }
            Err(e) => {
                eprintln!("xtask: can't run {name}: {e}");
                false
            }
        };
        failed |= !ok;
        times.push(format!("{name}: {secs:.1} s{}", if ok { "" } else { ", FAILED" }));
    }
    println!("==== {count} binaries side by side, {:.1} s:", start.elapsed().as_secs_f64());
    for t in times {
        println!("  {t}");
    }
    // A whole build only: a filter on targets leaves units out.
    if let Some(cache) = cache.filter(|_| !failed && whole) {
        cache.save(began, &String::from_utf8_lossy(&built.stdout));
    }
    exit(i32::from(failed));
}

/// The string value of `"key":"..."` in one line of cargo's JSON (None for `null`).
fn json_str(line: &str, key: &str) -> Option<String> {
    let at = line.find(&format!("\"{key}\":\""))? + key.len() + 4;
    let mut s = String::new();
    let mut chars = line[at..].chars();
    while let Some(c) = chars.next() {
        match c {
            '"' => return Some(s),
            '\\' => match chars.next()? {
                'n' => s.push('\n'),
                't' => s.push('\t'),
                c => s.push(c),
            },
            c => s.push(c),
        }
    }
    None
}
