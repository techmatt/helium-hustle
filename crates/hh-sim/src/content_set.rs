//! `--content-set FILE.ID.PATH=VALUE` (394): a content number changed for this process (the flag repeats), so
//! a read arms a content value without a commit or a build (`hh-sim ab`'s content arms).
//! `buildings.fusion_plant.produces.energy=40` is the `energy` of `produces` in the row of
//! `content/buildings.json` whose `id` is `fusion_plant`. An id `@GROUP` is every row of that `group`, and a
//! value `xN` is N times each number at or under the path: `projects.@ships.costs=x1.3` plays every ship, AEGIS
//! too, at 1.3 times its price (658). The embedded file's text is
//! spliced at the value's bytes (nothing else in it moves) and handed to
//! `hh_core::content::set_variant`, which takes it only before content first loads: a
//! process plays one content. Never the game's: only a sim read's.

use crate::Fail;

/// A JSON value's byte span in `b`, from its first byte at `i` (whitespace skipped by the
/// callers).
fn value_end(b: &[u8], i: usize) -> Result<usize, String> {
    match b.get(i) {
        Some(b'"') => string_end(b, i),
        Some(b'{') => Ok(members(b, i)?.1),
        Some(b'[') => Ok(elements(b, i)?.1),
        Some(_) => {
            let mut j = i;
            while j < b.len() && !matches!(b[j], b',' | b'}' | b']' | b' ' | b'\n' | b'\r' | b'\t') {
                j += 1;
            }
            if j == i {
                return Err(format!("no value at byte {i}"));
            }
            Ok(j)
        }
        None => Err("the text ends inside a value".into()),
    }
}

fn ws(b: &[u8], mut i: usize) -> usize {
    while i < b.len() && matches!(b[i], b' ' | b'\n' | b'\r' | b'\t') {
        i += 1;
    }
    i
}

/// The byte after the string that opens at `i`.
fn string_end(b: &[u8], i: usize) -> Result<usize, String> {
    let mut j = i + 1;
    while j < b.len() {
        match b[j] {
            b'\\' => j += 2,
            b'"' => return Ok(j + 1),
            _ => j += 1,
        }
    }
    Err("the text ends inside a string".into())
}

/// A span of the text: first byte and the byte after the last.
type Span = (usize, usize);

/// The object opening at `i`: each member's key and value span, and the byte after it.
fn members(b: &[u8], i: usize) -> Result<(Vec<(String, Span)>, usize), String> {
    let mut out = Vec::new();
    let mut j = ws(b, i + 1);
    if b.get(j) == Some(&b'}') {
        return Ok((out, j + 1));
    }
    loop {
        if b.get(j) != Some(&b'"') {
            return Err(format!("a key expected at byte {j}"));
        }
        let k = string_end(b, j)?;
        let key: String = std::str::from_utf8(&b[j..k])
            .ok()
            .and_then(|s| serde_json::from_str(s).ok())
            .ok_or_else(|| format!("a bad key at byte {j}"))?;
        j = ws(b, k);
        if b.get(j) != Some(&b':') {
            return Err(format!("':' expected at byte {j}"));
        }
        j = ws(b, j + 1);
        let e = value_end(b, j)?;
        out.push((key, (j, e)));
        j = ws(b, e);
        match b.get(j) {
            Some(b',') => j = ws(b, j + 1),
            Some(b'}') => return Ok((out, j + 1)),
            _ => return Err(format!("',' or '}}' expected at byte {j}")),
        }
    }
}

/// The array opening at `i`: each element's span, and the byte after it.
fn elements(b: &[u8], i: usize) -> Result<(Vec<Span>, usize), String> {
    let mut out = Vec::new();
    let mut j = ws(b, i + 1);
    if b.get(j) == Some(&b']') {
        return Ok((out, j + 1));
    }
    loop {
        let e = value_end(b, j)?;
        out.push((j, e));
        j = ws(b, e);
        match b.get(j) {
            Some(b',') => j = ws(b, j + 1),
            Some(b']') => return Ok((out, j + 1)),
            _ => return Err(format!("',' or ']' expected at byte {j}")),
        }
    }
}

/// `text` (a content file: an array of rows) with the value at `path` (keys, or an index
/// into an array) of the row whose `id` is `id` replaced by `value`: as a string where a
/// string stood (content's numbers are decimal strings), else as the JSON it is.
pub fn patch(text: &str, id: &str, path: &[&str], value: &str) -> Result<String, String> {
    let b = text.as_bytes();
    let top = ws(b, 0);
    if b.get(top) != Some(&b'[') {
        return Err("not a list of rows".into());
    }
    let want = serde_json::to_string(id).expect("a string serializes");
    let mut cur = None;
    for (s, e) in elements(b, top)?.0 {
        if b[s] == b'{' && members(b, s)?.0.iter().any(|(k, v)| k == "id" && text[v.0..v.1] == want) {
            cur = Some((s, e));
            break;
        }
    }
    let mut cur = cur.ok_or_else(|| format!("no row with id {id:?}"))?;
    for key in path {
        cur = match b[cur.0] {
            b'{' => {
                let (m, _) = members(b, cur.0)?;
                let keys: Vec<&str> = m.iter().map(|x| x.0.as_str()).collect();
                m.iter()
                    .find(|x| x.0 == *key)
                    .map(|x| x.1)
                    .ok_or_else(|| format!("no key {key:?} there (its keys: {})", keys.join(", ")))?
            }
            b'[' => {
                let (el, _) = elements(b, cur.0)?;
                key.parse::<usize>()
                    .ok()
                    .and_then(|i| el.get(i).copied())
                    .ok_or_else(|| format!("{key:?} is no index into a list of {}", el.len()))?
            }
            _ => return Err(format!("{key:?}: the value above it is neither an object nor a list")),
        };
    }
    let new = if b[cur.0] == b'"' {
        serde_json::to_string(value).expect("a string serializes")
    } else if matches!(b[cur.0], b'{' | b'[') {
        return Err("the path names an object or a list, not one value".into());
    } else {
        serde_json::from_str::<serde_json::Value>(value).map_err(|_| format!("{value:?} is not a JSON value"))?;
        value.to_string()
    };
    Ok(format!("{}{new}{}", &text[..cur.0], &text[cur.1..]))
}

/// The paths (keys and indices) of the values at or under `v`, each with its number.
fn numbers(v: &serde_json::Value, at: Vec<String>, out: &mut Vec<(Vec<String>, hh_core::Fx)>) -> Result<(), String> {
    let with = |k: String| at.iter().cloned().chain([k]).collect::<Vec<_>>();
    match v {
        serde_json::Value::Object(m) => m.iter().try_for_each(|(k, x)| numbers(x, with(k.clone()), out)),
        serde_json::Value::Array(a) => a.iter().enumerate().try_for_each(|(i, x)| numbers(x, with(i.to_string()), out)),
        x => {
            let text = x.as_str().map_or_else(|| x.to_string(), str::to_string);
            let n = hh_core::Fx::parse(&text).map_err(|_| format!("{}: {text:?} is no number", at.join(".")))?;
            out.push((at, n));
            Ok(())
        }
    }
}

/// [`patch`] for the rows `id` names (`@GROUP`: every row of that `group`), a value `xN` N times what stands.
fn patch_rows(text: &str, id: &str, path: &[&str], value: &str) -> Result<String, String> {
    let times = value.strip_prefix('x').map(|n| hh_core::Fx::parse(n).map_err(|_| format!("{value:?}: xN expected")));
    let times = times.transpose()?;
    if times.is_none() && !id.starts_with('@') {
        return patch(text, id, path, value);
    }
    let rows: Vec<serde_json::Value> = serde_json::from_str(text).map_err(|e| e.to_string())?;
    let named: Vec<&serde_json::Value> = match id.strip_prefix('@') {
        Some(group) => rows.iter().filter(|r| r["group"] == group).collect(),
        None => rows.iter().filter(|r| r["id"] == id).collect(),
    };
    if named.is_empty() {
        return Err(format!(
            "no row with {} {:?}",
            if id.starts_with('@') { "group" } else { "id" },
            id.trim_start_matches('@')
        ));
    }
    let mut out = text.to_string();
    for row in named {
        let id = row["id"].as_str().ok_or("a row with no id")?;
        let Some(times) = times else {
            out = patch(&out, id, path, value)?;
            continue;
        };
        let mut at = row;
        for key in path {
            at = key
                .parse::<usize>()
                .ok()
                .and_then(|i| at.get(i))
                .or_else(|| at.get(key))
                .ok_or_else(|| format!("{id}: no key {key:?}"))?;
        }
        let mut all = Vec::new();
        numbers(at, path.iter().map(|k| k.to_string()).collect(), &mut all)?;
        // At x1 a number stays as it is written, so the arm is no variant.
        for (p, n) in all.into_iter().filter(|(_, n)| *n * times != *n) {
            let keys: Vec<&str> = p.iter().map(String::as_str).collect();
            out = patch(&out, id, &keys, &(n * times).to_string())?;
        }
    }
    Ok(out)
}

/// The content variant `sets` (each `FILE.ID.PATH=VALUE`) make of the embedded content: the
/// changed files, name and text. A set that leaves its file as shipped changes nothing, so
/// an arm at the shipped value plays the embedded content.
pub fn variant(sets: &[String]) -> Result<Vec<(String, String)>, String> {
    let mut files: Vec<(String, String)> = Vec::new();
    for set in sets {
        let bad = |why: String| format!("--content-set {set}: {why}");
        let (target, value) = set.split_once('=').ok_or_else(|| bad("FILE.ID.PATH=VALUE expected".into()))?;
        let parts: Vec<&str> = target.split('.').collect();
        let [file, id, path @ ..] = parts.as_slice() else {
            return Err(bad("FILE.ID.PATH=VALUE expected".into()));
        };
        if path.is_empty() {
            return Err(bad("FILE.ID.PATH=VALUE expected".into()));
        }
        let name = format!("{file}.json");
        let base = hh_core::content::embedded(&name).ok_or_else(|| {
            bad(format!("no content file {name} (files: {})", hh_core::content::file_names().join(", ")))
        })?;
        let at = files.iter().position(|f| f.0 == name);
        let text = at.map_or(base, |i| files[i].1.as_str());
        let new = patch_rows(text, id, path, value).map_err(|e| bad(format!("content/{name}: {e}")))?;
        match at {
            Some(i) => files[i].1 = new,
            None => files.push((name, new)),
        }
    }
    files.retain(|(n, t)| hh_core::content::embedded(n) != Some(t.as_str()));
    Ok(files)
}

/// `--content-set X` (any number of them) taken out of a command line and made this
/// process's content. A process that has loaded another content refuses: one content a
/// process (a farm's shards run one a process natively; a browser worker's one instance
/// loads the embedded content at its fingerprint, so a content arm farms `--native-only`).
pub(crate) fn take(args: &[String]) -> Result<Vec<String>, Fail> {
    let (mut out, mut sets) = (Vec::new(), Vec::new());
    let mut it = args.iter();
    while let Some(a) = it.next() {
        if a == "--content-set" {
            sets.push(it.next().cloned().ok_or_else(|| Fail::Usage("--content-set needs a value".into()))?);
        } else {
            out.push(a.clone());
        }
    }
    let files = variant(&sets).map_err(Fail::Usage)?;
    hh_core::content::set_variant(files).map_err(|e| {
        Fail::Check(format!(
            "--content-set: {e}: this process already plays another content (one content a process; farm a content arm with farm-seeds --native-only)"
        ))
    })?;
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    const ROWS: &str = r#"[
  {"id": "a", "cost": {"credits": "10", "ice": "2"}, "n": 3, "list": ["x", {"k": "1"}]},
  {"name": "B \"q\" }", "id": "b", "cost": {"credits": "20"}, "on": true}
]
"#;

    #[test]
    fn a_patch_moves_only_its_value() {
        let t = patch(ROWS, "b", &["cost", "credits"], "25.5").unwrap();
        assert_eq!(t, ROWS.replace(r#""credits": "20""#, r#""credits": "25.5""#));
        let t = patch(ROWS, "a", &["n"], "4").unwrap();
        assert_eq!(t, ROWS.replace(r#""n": 3"#, r#""n": 4"#));
        let t = patch(ROWS, "a", &["list", "1", "k"], "7").unwrap();
        assert_eq!(t, ROWS.replace(r#"{"k": "1"}"#, r#"{"k": "7"}"#));
        assert_eq!(patch(ROWS, "b", &["on"], "false").unwrap(), ROWS.replace("true", "false"));
    }

    #[test]
    fn a_bad_patch_says_why() {
        for (id, path, value, why) in [
            ("c", vec!["cost"], "1", "no row"),
            ("a", vec!["price"], "1", "no key"),
            ("a", vec!["cost"], "1", "an object or a list"),
            ("a", vec!["n"], "x y", "not a JSON value"),
            ("a", vec!["list", "9"], "1", "no index"),
            ("a", vec!["n", "deeper"], "1", "neither"),
        ] {
            let e = patch(ROWS, id, &path, value).unwrap_err();
            assert!(e.contains(why), "{id} {path:?}: {e}");
        }
    }

    /// (658) One arm plays every ship at another price: each cost of each Ships-group row, and nothing else.
    #[test]
    fn a_group_times_a_factor_prices_every_ship() {
        let shipped: Vec<serde_json::Value> =
            serde_json::from_str(hh_core::content::embedded("projects.json").unwrap()).unwrap();
        let new = variant(&["projects.@ships.costs=x1.5".into()]).unwrap();
        let armed: Vec<serde_json::Value> = serde_json::from_str(&new[0].1).unwrap();
        let n = |v: &serde_json::Value| hh_core::Fx::parse(v.as_str().unwrap()).unwrap();
        let mut ships = 0;
        for (was, mut now) in shipped.iter().zip(armed) {
            if was["group"] == "ships" {
                ships += 1;
                for (res, x) in was["costs"].as_object().unwrap() {
                    assert_eq!(n(&now["costs"][res]), n(x).mul_ratio(3, 2), "{} {res}", was["id"]);
                }
                now["costs"] = was["costs"].clone();
            }
            assert_eq!(*was, now);
        }
        assert_eq!(ships, 7);
        assert!(variant(&["projects.@ships.costs=x1".into()]).unwrap().is_empty());
        assert!(variant(&["projects.@boats.costs=x2".into()]).is_err());
        assert!(variant(&["projects.@ships.name=x2".into()]).is_err());
    }

    /// Every embedded file scans, and a set at the shipped value is no variant.
    #[test]
    fn the_shipped_value_is_no_variant() {
        for name in hh_core::content::file_names() {
            let text = hh_core::content::embedded(name).unwrap();
            let rows = elements(text.as_bytes(), ws(text.as_bytes(), 0)).unwrap_or_else(|e| panic!("{name}: {e}")).0;
            let parsed: Vec<serde_json::Value> =
                serde_json::from_str(text).unwrap_or_else(|e| panic!("{name}: a list of rows: {e}"));
            assert_eq!(rows.len(), parsed.len(), "{name}");
        }
        let rows: Vec<serde_json::Value> =
            serde_json::from_str(hh_core::content::embedded("buildings.json").unwrap()).unwrap();
        let row = rows.iter().find(|r| r["id"] == "fusion_plant").expect("a Fusion Plant");
        let energy = row["produces"]["energy"].as_str().expect("it makes energy");
        let same = variant(&[format!("buildings.fusion_plant.produces.energy={energy}")]).unwrap();
        assert!(same.is_empty(), "{same:?}");
        let other = variant(&["buildings.fusion_plant.produces.energy=1".into()]).unwrap();
        assert_eq!(other.len(), 1);
        assert_eq!(other[0].0, "buildings.json");
        assert!(variant(&["nope.x.y=1".into()]).is_err());
        assert!(variant(&["buildings.fusion_plant=1".into()]).is_err());
    }
}
