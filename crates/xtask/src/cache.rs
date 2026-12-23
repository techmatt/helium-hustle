//! The build cache (459; docs/build-machine.md, *The build cache*): a fresh worktree's first
//! lane, `build-fast` and wasm check build start from the last saved one, not cold.
//!
//! `%LOCALAPPDATA%\helium-hustle\build-cache` (`HH_BUILD_CACHE=<dir>` names another, `=off`
//! turns it off; Windows only) holds:
//! - `src`: a junction to the worktree building now. Every build here runs cargo there: rustc
//!   drops its incremental cache when the working directory's path changes, so a build
//!   carried between worktrees must see one path.
//! - `seed-lanes/`, `seed-fast/` and `seed-wasm/`: a copy of one worktree's build of that kind
//!   (its parts of `target/`), and `sources.txt`, the sources that build read, hashed.
//! - `wasm/`: finished wasm packages (web/scripts/build-wasm.mjs keeps them, not this).
//! - `lock`: held while the junction or a seed is in use, so one build runs at a time.
//!
//! What keeps a restored build honest: every restored file is stamped with the time the
//! restore began, and each source whose content is not the seed's is touched after it, so cargo
//! sees it as newer and rebuilds what reads it. No source is ever made older. A seed is restored only
//! where that profile has built none of its units of ours yet, and saved, only with the units
//! that build used, when no source changed after it began.

use std::collections::BTreeSet;
use std::fs::{self, File, FileTimes, TryLockError};
use std::hash::Hasher;
use std::io;
use std::path::{Component, Path, PathBuf};
use std::process::Command;
use std::time::{Duration, Instant, SystemTime};

/// A seed this old is saved again by the next green lane whose sources differ.
const FRESH_FOR: Duration = Duration::from_secs(3600);
/// A build bigger than this is not saved, and the seed goes: one cold build starts it afresh.
const MAX_BYTES: u64 = 4 << 30;
/// How long to wait for another worktree's build before building without the cache.
const WAIT: Duration = Duration::from_secs(600);
/// The profile dir's folders that make a build (cargo's own lock files stay behind).
const DIRS: [&str; 2] = ["build", "incremental"];

pub struct Cache {
    dir: PathBuf,
    root: PathBuf,
    target: PathBuf,
    /// The folders of `target` this kind of build fills, its own profile's first.
    parts: &'static [&'static str],
    seed: PathBuf,
}

/// The cache's lock, held until dropped.
pub struct Held(#[allow(dead_code)] File);

fn touch(p: &Path, t: SystemTime) -> io::Result<()> {
    fs::OpenOptions::new().write(true).open(p)?.set_times(FileTimes::new().set_modified(t))
}

fn read(p: &Path) -> String {
    fs::read_to_string(p).unwrap_or_default()
}

/// A file's length and content hash, or "gone".
fn digest(p: &Path) -> String {
    let Ok(bytes) = fs::read(p) else { return "gone".into() };
    let mut h = std::hash::DefaultHasher::new();
    h.write(&bytes);
    format!("{}-{:016x}", bytes.len(), h.finish())
}

/// `a/b/../c` as `a/c` with forward slashes; None for a path outside the root.
fn relative(p: &str) -> Option<String> {
    let mut parts: Vec<String> = Vec::new();
    for c in Path::new(p).components() {
        match c {
            Component::Normal(s) => parts.push(s.to_str()?.to_string()),
            Component::ParentDir => drop(parts.pop()?),
            Component::CurDir => {}
            _ => return None,
        }
    }
    Some(parts.join("/"))
}

/// Every file under `dir`, as (path, bytes).
fn files(dir: &Path, out: &mut Vec<(PathBuf, u64)>) -> io::Result<()> {
    for e in fs::read_dir(dir)? {
        let e = e?;
        if e.file_type()?.is_dir() {
            files(&e.path(), out)?;
        } else {
            out.push((e.path(), e.metadata()?.len()));
        }
    }
    Ok(())
}

/// Copies `list` (files under `from`) to `to`, on four threads, each stamped `at` if given.
fn copy(list: &[(PathBuf, u64)], from: &Path, to: &Path, at: Option<SystemTime>) -> io::Result<()> {
    let dirs: BTreeSet<PathBuf> =
        list.iter().map(|(p, _)| to.join(p.strip_prefix(from).unwrap().parent().unwrap())).collect();
    for d in dirs {
        fs::create_dir_all(d)?;
    }
    let next = std::sync::atomic::AtomicUsize::new(0);
    std::thread::scope(|s| {
        let work = || -> io::Result<()> {
            while let Some((p, _)) = list.get(next.fetch_add(1, std::sync::atomic::Ordering::Relaxed)) {
                let dest = to.join(p.strip_prefix(from).unwrap());
                fs::copy(p, &dest)?;
                if let Some(at) = at {
                    touch(&dest, at)?;
                }
            }
            Ok(())
        };
        let all: Vec<_> = (0..4).map(|_| s.spawn(work)).collect();
        all.into_iter().try_for_each(|t| t.join().unwrap())
    })
}

/// The sources our crates' units (of `units`) read: the phony `path:` rules of rustc's dep files.
fn sources(target: &Path, units: &BTreeSet<PathBuf>) -> io::Result<BTreeSet<String>> {
    let mut out = BTreeSet::new();
    for unit in units.iter().filter(|u| is_ours(u)) {
        let mut list = Vec::new();
        files(&target.join(unit).join("out"), &mut list).or_else(|e| {
            if e.kind() == io::ErrorKind::NotFound {
                Ok(())
            } else {
                Err(e)
            }
        })?;
        for (p, _) in list.iter().filter(|(p, _)| p.extension().is_some_and(|x| x == "d")) {
            for l in read(p).lines().filter_map(|l| l.strip_suffix(':')) {
                out.extend(relative(&l.replace("\\ ", " ")));
            }
        }
    }
    Ok(out)
}

/// Whether a unit folder (`<part>/build/<crate>/<hash>`) is one of our crates'.
fn is_ours(unit: &Path) -> bool {
    unit.parent().and_then(Path::file_name).is_some_and(|n| n.to_string_lossy().starts_with("hh-"))
}

/// The unit folder a build file is in, from the target folder: `<part>/build/<crate>/<hash>`
/// or `<part>/incremental/<crate>-<hash>`.
fn unit(p: &Path) -> Option<PathBuf> {
    let at = p.components().position(|c| DIRS.iter().any(|d| c.as_os_str() == *d))?;
    let n = at + if p.components().nth(at)?.as_os_str() == "build" { 3 } else { 2 };
    (p.components().count() > n).then(|| p.components().take(n).collect())
}

/// The unit folders cargo's JSON messages name: every unit the build just run used, built or
/// fresh. Not all that the target folder holds: an old unit (clippy's, a `-p` build's) may be
/// stale, and restoring stamps a seed's files all alike, which would make it look fresh.
fn used(target: &Path, parts: &[&str], messages: &str) -> io::Result<BTreeSet<PathBuf>> {
    let mut out = BTreeSet::new();
    for path in messages.replace("\\\\", "/").split('"') {
        if let Some((before, rest)) = path.split_once("/build/") {
            // The longest part it can be: `wasm32-unknown-unknown/fast` ends in `fast` too.
            let part = parts.iter().filter(|p| before.ends_with(&format!("/{p}"))).max_by_key(|p| p.len());
            let mut rest = rest.split('/');
            if let (Some(part), Some(krate), Some(hash)) = (part, rest.next(), rest.next()) {
                out.insert(Path::new(part).join("build").join(krate).join(hash));
            }
        } else if let Some((before, file)) = path.rsplit_once('/').filter(|(_, f)| f.ends_with(".exe")) {
            // A binary cargo names by its hard link in the part's folder.
            if let Some(part) = parts.iter().find(|p| before.ends_with(&format!("/{p}"))) {
                out.extend(linked(target, part, file)?);
            }
        }
    }
    Ok(out)
}

/// The unit whose binary `file`, in the part's folder, is a link to.
fn linked(target: &Path, part: &str, file: &str) -> io::Result<Option<PathBuf>> {
    let what = |p: &Path| fs::metadata(p).and_then(|m| Ok((m.len(), m.modified()?))).ok();
    let Some(it) = what(&target.join(part).join(file)) else { return Ok(None) };
    let mut all = Vec::new();
    files(&target.join(part).join("build"), &mut all)?;
    let same = |p: &Path| p.extension().is_some_and(|x| x == "exe") && what(p) == Some(it);
    let found = all.iter().find(|(p, _)| same(p)).map(|(p, _)| p.strip_prefix(target).unwrap());
    Ok(found.and_then(unit).filter(|u| is_ours(u)))
}

/// What must be the same for a seed to be worth restoring: the compiler, the dependencies and
/// the profiles. (Cargo itself checks all of it again, and the flags and features.)
fn key(root: &Path) -> String {
    let rustc = Command::new("rustc").arg("-vV").output().map(|o| String::from_utf8_lossy(&o.stdout).into_owned());
    let rustc = rustc.unwrap_or_default().replace(['\r', '\n'], " ");
    // `layout 2`: how a seed's folders are laid out; count it up when `save` changes that.
    format!(
        "layout 2 | {rustc}| Cargo.lock {} Cargo.toml {}",
        digest(&root.join("Cargo.lock")),
        digest(&root.join("Cargo.toml"))
    )
}

impl Cache {
    /// The cache for builds of kind `name` by the worktree at `root`, which fill `parts` of
    /// `target`; None where it is off.
    pub fn open(root: &Path, target: &Path, name: &str, parts: &'static [&'static str]) -> Option<Cache> {
        let dir = match std::env::var("HH_BUILD_CACHE") {
            Ok(v) if v == "off" => return None,
            Ok(v) if !v.is_empty() => PathBuf::from(v),
            _ if cfg!(windows) => {
                PathBuf::from(std::env::var_os("LOCALAPPDATA")?).join("helium-hustle").join("build-cache")
            }
            _ => return None,
        };
        if !cfg!(windows) || !dir.is_absolute() {
            return None;
        }
        fs::create_dir_all(&dir).ok()?;
        let seed = dir.join(format!("seed-{name}"));
        Some(Cache { dir, root: root.to_path_buf(), target: target.to_path_buf(), parts, seed })
    }

    /// The path every build runs in: the junction.
    pub fn src(&self) -> PathBuf {
        self.dir.join("src")
    }

    /// A path cargo printed under the junction, as this worktree's own.
    pub fn real(&self, p: &str) -> PathBuf {
        match Path::new(p).strip_prefix(self.src()) {
            Ok(rest) => self.root.join(rest),
            Err(_) => PathBuf::from(p),
        }
    }

    /// Takes the lock, points the junction here and restores the seed if this worktree has
    /// built nothing yet. None (building without the cache) when that fails.
    pub fn enter(&self) -> Option<Held> {
        let r = self.lock().and_then(|held| {
            self.point()?;
            self.restore()?;
            Ok(held)
        });
        r.map_err(|e| eprintln!("build cache: not used: {e}")).ok()
    }

    fn lock(&self) -> io::Result<Held> {
        let f = File::options().create(true).truncate(false).write(true).open(self.dir.join("lock"))?;
        wait_for(&f, "another worktree's build")?;
        Ok(Held(f))
    }

    fn point(&self) -> io::Result<()> {
        let (src, owner) = (self.src(), self.dir.join("owner.txt"));
        let me = format!("{}\n{}\n", self.root.display(), self.target.join(self.parts[0]).display());
        let was = read(&owner);
        if was == me && fs::read_link(&src).is_ok_and(|to| to == self.root) {
            return Ok(());
        }
        // A cargo whose lane was killed may still be building through the junction: its own
        // build lock says so.
        if let Some(f) = was.lines().nth(1).and_then(|d| File::open(Path::new(d).join(".cargo-build-lock")).ok()) {
            wait_for(&f, "a build another worktree left running")?;
        }
        if fs::symlink_metadata(&src).is_ok() {
            fs::remove_dir(&src)?; // the junction itself, never what it points to
        }
        let made = Command::new("cmd").args(["/c", "mklink", "/J"]).arg(&src).arg(&self.root).output()?;
        if !made.status.success() {
            return Err(io::Error::other(format!("mklink: {}", String::from_utf8_lossy(&made.stderr).trim())));
        }
        fs::write(owner, me)
    }

    fn restore(&self) -> io::Result<()> {
        let half = self.target.join(self.parts[0]).join(".build-cache-restoring");
        if half.exists() {
            self.wipe()?; // a restore that was stopped part way
            fs::remove_file(&half)?;
        }
        let seed = &self.seed;
        let list = read(&seed.join("sources.txt"));
        if list.is_empty() {
            return Ok(());
        }
        let mut all = Vec::new();
        self.files(seed, &mut all)?;
        let units: BTreeSet<PathBuf> = all.iter().filter_map(|(p, _)| unit(p.strip_prefix(seed).unwrap())).collect();
        // Never over the same units built here: their files' times mean their own sources.
        if units.iter().any(|u| is_ours(u) && self.target.join(u).exists()) {
            return Ok(());
        }
        let mut lines = list.lines();
        if lines.next() != Some(key(&self.root).as_str()) {
            eprintln!("build cache: the saved build is of another toolchain, Cargo.lock or Cargo.toml: a cold build");
            return Ok(());
        }
        let t = Instant::now();
        // A unit this worktree has (xtask's, a shared dependency's) stays as it is.
        let new: BTreeSet<PathBuf> = units.into_iter().filter(|u| !self.target.join(u).exists()).collect();
        all.retain(|(p, _)| unit(p.strip_prefix(seed).unwrap()).is_some_and(|u| new.contains(&u)));
        // The changed sources first: stopped anywhere after this, no source reads as older
        // than a build it is not in.
        let at = SystemTime::now();
        let mut changed = 0;
        for l in lines {
            let Some((was, path)) = l.split_once(' ') else { continue };
            let p = self.root.join(path);
            if digest(&p) != was {
                changed += 1;
                if p.exists() {
                    std::thread::sleep(Duration::from_millis(1)); // past `at` on any clock
                    touch(&p, SystemTime::now())?;
                }
            }
        }
        fs::create_dir_all(half.parent().unwrap())?;
        fs::write(&half, "")?;
        copy(&all, seed, &self.target, Some(at))?;
        fs::remove_file(&half)?;
        eprintln!(
            "build cache: a saved build restored in {:.1} s, {changed} of its sources changed since",
            t.elapsed().as_secs_f64()
        );
        Ok(())
    }

    /// Drops every built unit but xtask's own (it is running).
    fn wipe(&self) -> io::Result<()> {
        for (part, d) in self.parts.iter().flat_map(|p| DIRS.map(|d| (p, d))) {
            for e in fs::read_dir(self.target.join(part).join(d)).into_iter().flatten() {
                let e = e?;
                if !e.file_name().to_string_lossy().starts_with("xtask") {
                    fs::remove_dir_all(e.path())?;
                }
            }
        }
        Ok(())
    }

    /// Every file of this kind of build under `base` (the target folder, or a seed).
    fn files(&self, base: &Path, out: &mut Vec<(PathBuf, u64)>) -> io::Result<()> {
        for (part, d) in self.parts.iter().flat_map(|p| DIRS.map(|d| (p, d))) {
            let dir = base.join(part).join(d);
            if dir.exists() {
                files(&dir, out)?;
            }
        }
        Ok(())
    }

    /// Saves this worktree's build after a green lane that began building at `began`, when
    /// there is none for this toolchain, or the one there is old and its sources differ.
    /// `messages`: that build's, from cargo.
    pub fn save(&self, began: SystemTime, messages: &str) {
        if let Err(e) = self.try_save(began, messages) {
            eprintln!("build cache: not saved: {e}");
        }
    }

    fn try_save(&self, began: SystemTime, messages: &str) -> io::Result<()> {
        let (seed, tmp) = (&self.seed, self.seed.with_extension("new"));
        let list = seed.join("sources.txt");
        let key = key(&self.root);
        let (was, at) = (read(&list), fs::metadata(&list).and_then(|m| m.modified()).ok());
        let usable = was.lines().next() == Some(key.as_str());
        if usable && at.is_some_and(|at| at.elapsed().is_ok_and(|d| d < FRESH_FOR)) {
            return Ok(());
        }
        let _held = self.lock()?;
        let t = Instant::now();
        let mut now = format!("{key}\n");
        let units = used(&self.target, self.parts, messages)?;
        if !units.iter().any(|u| is_ours(u)) {
            return Err(io::Error::other("no unit of ours in cargo's messages"));
        }
        for s in sources(&self.target, &units)? {
            let p = self.root.join(&s);
            if fs::metadata(&p).and_then(|m| m.modified()).is_ok_and(|m| m >= began) {
                return Ok(()); // edited since the build began: the build may not be of this text
            }
            now += &format!("{} {s}\n", digest(&p));
        }
        if now == was {
            return Ok(());
        }
        let mut all = Vec::new();
        self.files(&self.target, &mut all)?;
        // rustc checks an incremental folder against its sources' content, so any may go: the ones
        // written since the oldest of these units was, not an old profile's.
        let changed = |p: PathBuf| fs::metadata(p).and_then(|m| m.modified()).ok();
        let ours = units.iter().filter(|u| is_ours(u));
        let since =
            ours.filter_map(|u| changed(self.target.join(u).join("fingerprint").join("invoked.timestamp"))).min();
        all.retain(|(p, _)| {
            unit(p.strip_prefix(&self.target).unwrap()).is_some_and(|u| {
                units.contains(&u)
                    || (!u.components().any(|c| c.as_os_str() == DIRS[0]) && changed(self.target.join(&u)) >= since)
            })
        });
        let bytes: u64 = all.iter().map(|(_, n)| n).sum();
        if bytes > MAX_BYTES {
            let _ = fs::remove_file(&list);
            let _ = fs::remove_dir_all(seed);
            return Err(io::Error::other(format!("{} MB, over the cap: the next worktree starts cold", bytes >> 20)));
        }
        let _ = fs::remove_dir_all(&tmp);
        copy(&all, &self.target, &tmp, None)?;
        // The old seed goes list first: a seed without its list is never restored.
        let _ = fs::remove_file(&list);
        if seed.exists() {
            fs::remove_dir_all(seed)?;
        }
        fs::rename(&tmp, seed)?;
        fs::write(&list, now)?;
        eprintln!(
            "build cache: this build saved for the next worktree ({} MB, {:.1} s)",
            bytes >> 20,
            t.elapsed().as_secs_f64()
        );
        Ok(())
    }
}

fn wait_for(f: &File, what: &str) -> io::Result<()> {
    let start = Instant::now();
    loop {
        match f.try_lock() {
            Ok(()) => return Ok(()),
            Err(TryLockError::Error(e)) => return Err(e),
            Err(TryLockError::WouldBlock) if start.elapsed() > WAIT => {
                return Err(io::Error::other(format!("{what} still going after {} s", WAIT.as_secs())))
            }
            Err(TryLockError::WouldBlock) => {
                if start.elapsed() < Duration::from_millis(200) {
                    eprintln!("build cache: waiting for {what}");
                }
                std::thread::sleep(Duration::from_millis(200));
            }
        }
    }
}
