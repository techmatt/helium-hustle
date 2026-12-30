//! Every content row the page draws has its art under `web/src/assets/` (275 wired the last
//! placeholders; 280): a row added without it shows a blank card, chip or glyph. Checked
//! here, in the fast lane, rather than only by `npm test`, which waits on a cold wasm build in
//! a fresh worktree (362). Reads the files at test time: nothing is embedded. Also (580) that git
//! tracks no image outside the folders meant for them.

use std::collections::BTreeSet;
use std::path::PathBuf;

fn repo() -> PathBuf {
    PathBuf::from("../..")
}

fn rows(file: &str) -> Vec<serde_json::Value> {
    let path = repo().join("content").join(format!("{file}.json"));
    serde_json::from_str(&std::fs::read_to_string(&path).unwrap()).unwrap()
}

/// The stems of `web/src/assets/<dir>/`'s `.webp` and `.svg` files.
fn stems(dir: &str) -> BTreeSet<String> {
    let path = repo().join("web").join("src").join("assets").join(dir);
    std::fs::read_dir(&path)
        .unwrap_or_else(|e| panic!("{}: {e}", path.display()))
        .filter_map(|e| {
            let name = e.unwrap().file_name().into_string().unwrap();
            name.strip_suffix(".webp").or_else(|| name.strip_suffix(".svg")).map(str::to_string)
        })
        .collect()
}

#[test]
fn every_building_project_research_nav_and_resource_row_has_its_art() {
    let mut missing = Vec::new();
    for (file, dir) in [
        ("buildings", "buildings"),
        ("projects", "projects"),
        ("research", "research"),
        ("nav", "nav"),
        ("resources", "chips"),
    ] {
        let have = stems(dir);
        // The Ships group's cards are compact, with no art (299).
        for r in rows(file).iter().filter(|r| r["group"] != "ships") {
            let id = r["id"].as_str().unwrap();
            if !have.contains(id) {
                missing.push(format!("content/{file}.json {id}: no web/src/assets/{dir}/{id}.webp or .svg"));
            }
        }
    }
    assert!(missing.is_empty(), "rows without art:\n{}", missing.join("\n"));
}

#[test]
fn every_quest_picture_names_a_file_the_page_has() {
    // A dangling stem shows nothing, silently (web/src/ui/art.tsx `questPicture`).
    let have = stems("quests");
    let mut named = 0;
    for e in rows("events") {
        if let Some(p) = e["picture"].as_str() {
            named += 1;
            assert!(have.contains(p), "{}: picture {p} has no web/src/assets/quests/{p}.webp", e["id"]);
        }
    }
    assert!(named > 0, "no event names a picture");
}

/// Git's answer from the repo's root, by line, or `None` where it can't give one (no git, or a
/// copy that is no repository).
fn git(args: &[&str]) -> Option<Vec<String>> {
    let out = std::process::Command::new("git").args(args).current_dir(repo()).output().ok()?;
    let text = String::from_utf8(out.stdout).ok()?;
    out.status.success().then(|| text.lines().map(str::to_string).collect())
}

/// Where git may hold images: what ships and the reference looks. `.gitignore` un-ignores the same two.
const IMAGE_FOLDERS: [&str; 2] = ["web/src/assets/", "docs/art/"];

/// No screenshots or result images in git (Matt, Dec 29; docs/rulings/ui.md, *Screenshots stay out
/// of git*): catches one added by force, or past a loosened ignore rule.
#[test]
fn no_image_is_tracked_outside_its_folders() {
    const LIST: &str = "scripts/image_exceptions.json";
    if git(&["rev-parse", "--is-inside-work-tree"]).is_none() {
        return;
    }
    let probe = "experiments/results/x.png";
    assert!(git(&["check-ignore", "--no-index", probe]).is_some(), ".gitignore no longer ignores {probe}");
    let image = |f: &String| {
        let ext = f.rsplit('.').next().unwrap().to_ascii_lowercase();
        ["png", "jpg", "jpeg", "gif", "webp", "avif", "bmp", "tif", "tiff", "ico", "svg"].contains(&ext.as_str())
    };
    let tracked = git(&["-c", "core.quotepath=off", "ls-files"]).unwrap();
    let past: BTreeSet<String> =
        tracked.into_iter().filter(|f| image(f) && !IMAGE_FOLDERS.iter().any(|d| f.starts_with(d))).collect();
    let list = std::fs::read_to_string(repo().join(LIST)).unwrap();
    let list: Vec<serde_json::Value> = serde_json::from_str(&list).unwrap();
    let allowed: BTreeSet<String> = list
        .iter()
        .map(|e| {
            assert!(e["why"].as_str().is_some_and(|w| !w.is_empty()), "{LIST}: {e} gives no \"why\"");
            e["path"].as_str().unwrap_or_else(|| panic!("{LIST}: {e} has no \"path\"")).to_string()
        })
        .collect();
    let new: Vec<&String> = past.difference(&allowed).collect();
    assert!(
        new.is_empty(),
        "images tracked outside {IMAGE_FOLDERS:?}:\n{new:#?}\nUntrack each (git rm --cached) and \
         keep an item's own pictures in out/<item>/. If git must hold one, add {{\"path\": ..., \"why\": ...}} to {LIST}."
    );
    let stale: Vec<&String> = allowed.difference(&past).collect();
    assert!(stale.is_empty(), "{LIST} names files that need no exception: {stale:?}");
}
