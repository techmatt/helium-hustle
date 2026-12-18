//! A hands-free set (split from `handsfree.rs`, 397): its saved programs as files, their
//! header lines (`@startup`, `@cortex`, variables) and reading a set's folder.

use super::*;

/// One saved program of the set: its name (the file's stem), lines and Cortex setup.
#[derive(Debug, Clone)]
pub struct Program {
    pub name: String,
    pub entries: Vec<Entry>,
    pub cortex: Option<Vec<String>>,
    /// (328) Its variable header lines (`RESERVE = 3000`): name and initial value.
    pub variables: Vec<(String, Fx)>,
    /// Statement lines (no notes, blanks or directives): the length the score reports.
    pub lines: usize,
}

/// The set: its programs, the startup one first.
#[derive(Debug, Clone)]
pub struct Set {
    pub programs: Vec<Program>,
}

impl Set {
    /// (328) `--vars`: each named variable's initial value, wherever the set's header lines
    /// give one; a name no program gives is an error.
    pub fn override_vars(&mut self, vars: &[(String, Fx)]) -> Result<(), String> {
        for (n, v) in vars {
            let mut hit = false;
            for p in &mut self.programs {
                for x in p.variables.iter_mut().filter(|x| x.0 == *n) {
                    x.1 = *v;
                    hit = true;
                }
            }
            if !hit {
                return Err(format!("--vars: no program in the set gives {n} a header line"));
            }
        }
        Ok(())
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
/// (328) `NAME = <number>` is a program variable and its initial value (the set's table is
/// every file's, one value a name).
pub fn parse_program(name: &str, text: &str) -> Result<(Program, bool), String> {
    let mut p = Program { name: name.to_string(), entries: Vec::new(), cortex: None, variables: Vec::new(), lines: 0 };
    let mut startup = false;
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
                ("cortex", list) => {
                    p.cortex = Some(list.split(',').map(|e| e.trim().to_string()).filter(|e| !e.is_empty()).collect())
                }
                _ => return Err(at(format!("unknown directive {t:?}"))),
            }
            continue;
        }
        if let Some(v) = hh_core::program_text::header(t) {
            p.variables.push(v);
            continue;
        }
        let (op, var) = hh_core::program_text::parse_line(t.trim()).map_err(at)?;
        let depth = levels.depth(t).min(u8::MAX as usize) as u8;
        p.entries.push(Entry { op, depth, var });
        p.lines += 1;
    }
    Ok((p, startup))
}

/// Reads a set's folder: every `*.txt`, exactly one marked `@startup` (from the farm's
/// tree in a farm run, `files.rs`).
pub fn read_set(dir: &str) -> Result<Set, String> {
    let files = crate::files::texts_in(dir)?;
    let mut programs = Vec::new();
    let mut first = None;
    for (name, text) in files {
        let (p, startup) = parse_program(&name, &text)?;
        if startup {
            if first.is_some() {
                return Err(format!("{dir}: two @startup programs"));
            }
            first = Some(programs.len());
        }
        programs.push(p);
    }
    let i = first.ok_or_else(|| format!("{dir}: no program marked @startup"))?;
    // 328: one initial value a variable across the set.
    let mut seen: std::collections::BTreeMap<&str, (Fx, &str)> = Default::default();
    for p in &programs {
        for (n, v) in &p.variables {
            match seen.get(n.as_str()) {
                Some((w, other)) if w != v => {
                    return Err(format!("{dir}: {n} is {w} in {other} but {v} in {}", p.name));
                }
                _ => {
                    seen.insert(n, (*v, &p.name));
                }
            }
        }
    }
    let s = programs.remove(i);
    programs.insert(0, s);
    Ok(Set { programs })
}
