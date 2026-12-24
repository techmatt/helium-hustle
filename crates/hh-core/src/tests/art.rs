//! Every content row the page draws has its art under `web/src/assets/` (275 wired the last
//! placeholders; 280): a row added without it shows a blank card, chip or glyph. Checked
//! here, in the fast lane, rather than only by `npm test`, which waits on a cold wasm build in
//! a fresh worktree (362). Reads the files at test time: nothing is embedded.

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
