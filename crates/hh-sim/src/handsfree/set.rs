//! A hands-free set (split from `handsfree.rs`, 397): its saved programs as files, their
//! directives (`@startup`, `@cortex`, `@targets`, `@var`), the lines sets share
//! (`@include`) and reading a set's folder.

use super::*;
use crate::agents::loadout;
use hh_core::modules::programs::lists::Lists;
use hh_core::state::VarValue;

/// One saved program of the set: its name (the file's stem), lines and Cortex setup.
#[derive(Debug, Clone)]
pub struct Program {
    pub name: String,
    pub entries: Vec<Entry>,
    pub cortex: Option<Vec<String>>,
    /// (440) The achievement entries the set is for (`@targets`), by content id: a career's
    /// report says of each whether it was earned.
    pub targets: Vec<String>,
    /// (328) Its variable declarations (`@var RESERVE = 3000`, `loadout::declared`): name and start value.
    pub variables: Vec<(String, VarValue)>,
    /// Statement lines (no notes, blanks or directives): the length the score reports.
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
                for x in p.variables.iter_mut().filter(|x| x.0 == *n) {
                    x.1 = loadout::value(x.1.kind(), v).map_err(|e| format!("--vars: {n}: {e}"))?;
                    hit = true;
                }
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

    /// Every program's statement lines.
    pub fn length(&self) -> usize {
        self.programs.iter().map(|p| p.lines).sum()
    }
}

/// Reads one program file. Lines are the game's text form (`hh_core::program_text`, as a
/// loadout file's); a `#` opening the line or after a space starts a note; `@startup` marks the startup program; `@cortex a, b,
/// ...` is a talent setup named after it in the Talents library (360), in order (`node`,
/// `node#part`, a Theorem id);
/// `@targets a, b, ...` names the achievement entries the set is for, by id (440);
/// (328, 487) `@var NAME = <number>` or `@var NAME: <type> = <name>` is a program variable and its
/// start value (`loadout::declared`; the set's table is every file's, one value a name).
pub fn parse_program(name: &str, text: &str) -> Result<(Program, bool), String> {
    let mut p = Program {
        name: name.to_string(),
        entries: Vec::new(),
        cortex: None,
        targets: Vec::new(),
        variables: Vec::new(),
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
        if let Some(var) = loadout::declared(t) {
            p.variables.push(var.map_err(at)?);
            continue;
        }
        if let Some(d) = t.trim().strip_prefix('@') {
            match d.split_once(' ').map_or((d, ""), |(a, b)| (a, b.trim())) {
                ("startup", "") => startup = true,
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
        p.entries.push(Entry { var, ..Entry::at(op, depth) });
        p.lines += 1;
        from.push(n + 1);
    }
    // 496: a list is checked against the whole program.
    if let Some((i, why)) = Lists::of(&p.entries).first_error(&p.entries) {
        return Err(format!("{name} line {}: {why}", from[i]));
    }
    Ok((p, startup))
}

/// `text` with each `@include NAME` line replaced by the text of `NAME.txt` in the folder
/// above the set's (440: lines several sets share, `configs/sim/achievements/opening.txt`).
/// A line number in a later error counts the included lines too.
fn expand(dir: &str, text: &str) -> Result<String, String> {
    let dir = crate::files::key(dir);
    let above = dir.trim_end_matches('/').rsplit_once('/').map_or(".", |(a, _)| a);
    let mut out = String::new();
    for l in text.lines() {
        match l.strip_prefix("@include ") {
            Some(name) => {
                out.push_str(crate::files::read(&format!("{above}/{}.txt", name.trim()))?.trim_end_matches('\n'))
            }
            None => out.push_str(l),
        }
        out.push('\n');
    }
    Ok(out)
}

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
    // 328: one start value a variable across the set.
    let mut seen: std::collections::BTreeMap<&str, (&VarValue, &str)> = Default::default();
    for p in &programs {
        for (n, v) in &p.variables {
            match seen.get(n.as_str()) {
                Some((w, other)) if *w != v => {
                    return Err(format!("{dir}: {n} is {w:?} in {other} but {v:?} in {}", p.name));
                }
                _ => {
                    seen.insert(n, (v, &p.name));
                }
            }
        }
    }
    let s = programs.remove(i);
    programs.insert(0, s);
    Ok(Set { programs })
}
