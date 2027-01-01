//! `content/panels.json`: every sentence a panel shows (242: intros, help lines, hovers, and the
//! reasons a program line or a tab's light gives), one row each, display only. No rule reads it, so
//! it sits outside [`super::FILES`] and the content hash: a rewrite of a panel's text plays the
//! same game and moves no golden constant.
//! `scripts/prose.py` exports it with the rest of the player-facing text.

use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;
use std::sync::OnceLock;

/// The file, embedded.
pub const PANELS_JSON: &str = include_str!("../../../../content/panels.json");

/// One line of a panel's text. `id` is `<panel>.<line>` (`projects.intro`); `text` may hold
/// `{name}` placeholders the client fills (each listed in the row's `vars`).
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PanelText {
    pub id: String,
    /// Where it shows, in words, for whoever edits it.
    pub place: String,
    pub text: String,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub vars: Vec<String>,
}

/// Parsed and checked: ids unique and `<panel>.<line>`, no text empty, and every
/// placeholder in a text listed in its `vars` and the reverse.
pub fn check(rows: &[PanelText]) -> Result<(), String> {
    let mut seen = BTreeSet::new();
    for p in rows {
        let w = format!("panels.json {:?}", p.id);
        if !seen.insert(p.id.as_str()) {
            return Err(format!("{w}: id twice"));
        }
        let parts = p.id.split_once('.');
        if !parts.is_some_and(|(panel, line)| !panel.is_empty() && !line.is_empty() && !line.contains('.')) {
            return Err(format!("{w}: id is not <panel>.<line>"));
        }
        if p.text.trim().is_empty() || p.place.trim().is_empty() {
            return Err(format!("{w}: empty text or place"));
        }
        let mut used = BTreeSet::new();
        let mut rest = p.text.as_str();
        while let Some(i) = rest.find('{') {
            let tail = &rest[i + 1..];
            let j = tail.find('}').ok_or_else(|| format!("{w}: an unclosed {{"))?;
            used.insert(&tail[..j]);
            rest = &tail[j + 1..];
        }
        let listed: BTreeSet<&str> = p.vars.iter().map(String::as_str).collect();
        if used != listed {
            return Err(format!("{w}: placeholders {used:?}, vars {listed:?}"));
        }
    }
    Ok(())
}

/// Every panel text, in file order (checked once; a broken file panics, as content does).
pub fn panel_texts() -> &'static [PanelText] {
    static ROWS: OnceLock<Vec<PanelText>> = OnceLock::new();
    ROWS.get_or_init(|| {
        let rows: Vec<PanelText> =
            serde_json::from_str(PANELS_JSON).unwrap_or_else(|e| panic!("content/panels.json: {e}"));
        check(&rows).unwrap_or_else(|e| panic!("{e}"));
        rows
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn panel_texts_load_and_check() {
        assert!(!panel_texts().is_empty());
        let row = |id: &str, text: &str, vars: &[&str]| PanelText {
            id: id.into(),
            place: "here".into(),
            text: text.into(),
            vars: vars.iter().map(|v| v.to_string()).collect(),
        };
        assert!(check(&[row("a.b", "x {n} y", &["n"])]).is_ok());
        assert!(check(&[row("a.b", "x {n} y", &[])]).is_err(), "an unlisted placeholder");
        assert!(check(&[row("a.b", "x", &["n"])]).is_err(), "a listed var unused");
        assert!(check(&[row("ab", "x", &[])]).is_err(), "no panel part");
        assert!(check(&[row("a.b.c", "x", &[])]).is_err(), "two dots");
        assert!(check(&[row("a.b", "x", &[]), row("a.b", "y", &[])]).is_err(), "an id twice");
    }
}
