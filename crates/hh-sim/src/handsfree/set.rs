//! A hands-free set (split from `handsfree.rs`, 397): its saved programs as files, their
//! directives (`@startup`, `@cortex`, `@targets`), the lines sets share
//! (`@include`) and reading a set's folder.

use super::*;
use crate::agents::loadout;
use hh_core::modules::programs::{
    lists::Lists,
    variables::{var_lines, VarLine},
};

/// One saved program of the set: its name (the file's stem), lines and Cortex setup.
#[derive(Debug, Clone)]
pub struct Program {
    pub name: String,
    pub entries: Vec<Entry>,
    pub cortex: Option<Vec<String>>,
    /// (440) The achievement entries the set is for (`@targets`), by content id: a career's
    /// report says of each whether it was earned.
    pub targets: Vec<String>,
    /// (532) `@plain`: the set's only program, before Metaprogramming; a player's hand places it.
    pub plain: bool,
    /// Statement lines (no notes, blanks, directives or 524 `var` lines): the length the score reports.
    pub lines: usize,
}

/// The set: its programs, the startup one first.
#[derive(Debug, Clone)]
pub struct Set {
    pub programs: Vec<Program>,
}

impl Set {
    /// (328) `--vars`: each named variable's start value, as its declaration would write it,
    /// wherever the set declares it; a name no program declares is an error.
    pub fn override_vars(&mut self, vars: &[(String, String)]) -> Result<(), String> {
        for (n, v) in vars {
            let mut hit = false;
            for p in &mut self.programs {
                let to = |kind| loadout::value(kind, v).map_err(|e| format!("--vars: {n}: {e}"));
                hit |= loadout::redeclare(&mut p.entries, n, to)?;
            }
            if !hit {
                return Err(format!("--vars: no program in the set declares {n}"));
            }
        }
        Ok(())
    }

    /// The entries the set is for ([`Program::targets`]).
    pub fn targets(&self) -> impl Iterator<Item = &str> {
        self.programs.iter().flat_map(|p| p.targets.iter().map(String::as_str))
    }

    /// (532) One plain program, played without Metaprogramming ([`Program::plain`]).
    pub fn plain(&self) -> bool {
        self.programs.iter().any(|p| p.plain)
    }

    /// Every program's statement lines.
    pub fn length(&self) -> usize {
        self.programs.iter().map(|p| p.lines).sum()
    }
}

/// Reads one program file. Lines are the game's text form (`hh_core::program_text`, as a
/// loadout file's); a `#` opening the line or after a space starts a note; `@startup` marks the startup program (532: `@plain` a set's one program, placed by hand); `@cortex a, b,
/// ...` is a talent setup named after it in the Talents library (360), in order (`node`,
/// `node#part`, a Theorem id);
/// `@targets a, b, ...` names the achievement entries the set is for, by id (440).
pub fn parse_program(name: &str, text: &str) -> Result<(Program, bool), String> {
    let mut p = Program {
        name: name.to_string(),
        entries: Vec::new(),
        cortex: None,
        targets: Vec::new(),
        plain: false,
        lines: 0,
    };
    let list = |s: &str| s.split(',').map(|e| e.trim().to_string()).filter(|e| !e.is_empty()).collect::<Vec<String>>();
    let mut startup = false;
    // The file line of each entry, for an error found once the program is whole.
    let mut from = Vec::new();
    let mut levels = hh_core::program_text::Levels::default();
    for (n, raw) in text.lines().enumerate() {
        let at = |e: String| format!("{name} line {}: {e}", n + 1);
        // A note starts at a `#` opening the line or after a space (`b#1` is a Cortex part).
        let note = raw.char_indices().find(|&(i, ch)| ch == '#' && (i == 0 || raw[..i].ends_with(char::is_whitespace)));
        let t = raw[..note.map_or(raw.len(), |(i, _)| i)].trim_end();
        if t.trim().is_empty() {
            continue;
        }

        if let Some(d) = t.trim().strip_prefix('@') {
            match d.split_once(' ').map_or((d, ""), |(a, b)| (a, b.trim())) {
                ("startup", "") => startup = true,
                ("plain", "") => (startup, p.plain) = (true, true),
                ("cortex", x) => p.cortex = Some(list(x)),
                ("targets", x) => {
                    p.targets = list(x);
                    let known = &hh_core::content::content().achievements;
                    if let Some(id) = p.targets.iter().find(|&id| !known.iter().any(|a| a.id == *id)) {
                        return Err(at(format!("@targets: no achievement {id:?}")));
                    }
                }
                _ => return Err(at(format!("unknown directive {t:?}"))),
            }
            continue;
        }
        let (op, var) = hh_core::program_text::parse_line(t.trim()).map_err(at)?;
        let depth = levels.depth(t).min(u8::MAX as usize) as u8;
        p.lines += usize::from(!matches!(op, Op::Var { .. }));
        p.entries.push(Entry { var, ..Entry::at(op, depth) });
        from.push(n + 1);
    }
    // 496: a list is checked against the whole program.
    if let Some((i, why)) = Lists::of(&p.entries).first_error(&p.entries) {
        return Err(format!("{name} line {}: {why}", from[i]));
    }
    if let Some(why) = loadout::misplaced_var(&p.entries) {
        return Err(format!("{name}: {why}"));
    }
    Ok((p, startup))
}

/// `text` with each `@include NAME` line replaced by the text of `NAME.txt` in the folder
/// above the set's (440: lines several sets share, `configs/sim/achievements/opening.txt`; 618: `NAME`
/// may start `../`, and an included file may include others beside it, [`NESTED`] deep).
/// A line number in a later error counts the included lines too.
fn expand(dir: &str, text: &str) -> Result<String, String> {
    fn lines(folder: &str, text: &str, depth: usize) -> Result<String, String> {
        let mut out = String::new();
        for l in text.lines() {
            match l.strip_prefix("@include ") {
                Some(_) if depth == NESTED => return Err(format!("`{l}`: includes nest more than {NESTED} deep")),
                Some(name) => {
                    let path = crate::files::key(&format!("{folder}/{}.txt", name.trim()));
                    let beside = path.rsplit_once('/').map_or(".", |(a, _)| a);
                    out.push_str(lines(beside, &crate::files::read(&path)?, depth + 1)?.trim_end_matches('\n'))
                }
                None => out.push_str(l),
            }
            out.push('\n');
        }
        Ok(out)
    }
    let dir = crate::files::key(dir);
    lines(dir.trim_end_matches('/').rsplit_once('/').map_or(".", |(a, _)| a), text, 0)
}

/// How deep `@include`s may nest: a file that includes itself is an error, not a hang.
const NESTED: usize = 4;

/// Reads a set's folder: every `*.txt`, exactly one marked `@startup` (from the farm's
/// tree in a farm run, `files.rs`).
pub fn read_set(dir: &str) -> Result<Set, String> {
    let files = crate::files::texts_in(dir)?;
    let mut programs = Vec::new();
    let mut first = None;
    for (name, text) in files {
        let (p, startup) = parse_program(&name, &expand(dir, &text)?)?;
        if startup {
            if first.is_some() {
                return Err(format!("{dir}: two @startup programs"));
            }
            first = Some(programs.len());
        }
        programs.push(p);
    }
    let i = first.ok_or_else(|| format!("{dir}: no program marked @startup"))?;
    if programs.len() > 1 && programs.iter().any(|p| p.plain) {
        return Err(format!("{dir}: a @plain program is a set of one"));
    }
    // 328: one start value a variable across the set, (527) and one lifetime.
    let mut seen: std::collections::BTreeMap<String, (VarLine, &str)> = Default::default();
    for p in &programs {
        for v in var_lines(&p.entries) {
            match seen.get(&v.name) {
                Some((w, other)) if (&w.value, w.life) != (&v.value, v.life) => {
                    let says = |x: &VarLine| format!("{:?} ({})", x.value, x.life.word());
                    return Err(format!("{dir}: {} is {} in {other} but {} in {}", v.name, says(w), says(&v), p.name));
                }
                _ => {
                    seen.insert(v.name.clone(), (v, &p.name));
                }
            }
        }
    }
    let s = programs.remove(i);
    programs.insert(0, s);
    Ok(Set { programs })
}
