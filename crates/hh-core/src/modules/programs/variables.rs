//! (328, 487) Program variables (docs/rules/programs-variables.md): named values shared by every
//! program, each a number, the name of an ideology, resource or project, or (616) a text. (524) A `var` line
//! declares one and gives its start value: the variables there are come from the programs' lines
//! alone ([`walk`]), and `Run.declared` holds what they say, read again whenever they could change
//! ([`refresh`]). The current values (`Run.variables`) start from them; an `X = value` line changes
//! one. (527) A value lasts as its line says (`VarLife`), whether or not the line is still there, and
//! while it does every program may name it ([`known`]). Opened by Metaprogramming (452,
//! `programs::meta_open`).
//!
//! A line may name a variable where it names a thing: its target then holds the variable's name
//! ([`is_name`]), and [`named`] puts the current value in when the line runs, so the line does
//! what the same line with that name typed in does. (616) A `load` line's text variable likewise.

use std::borrow::Cow;
use std::collections::{BTreeMap, BTreeSet};

use crate::content::{content, AXES};
use crate::fx::Fx;
use crate::modules::{economy, ideology};
use crate::rules::Rules;
use crate::state::{
    quoted, slot_letter, Clause, Cmp, Declared, Entry, GameState, Kept, ListKey, Op, ProgramAt, Reading, Run, Saved,
    SetValue, Slot, VarLife, VarType, VarValue, Verb, FUND,
};

impl From<Fx> for VarValue {
    fn from(v: Fx) -> VarValue {
        VarValue::Number(v)
    }
}

/// A name a variable may take: ALL CAPS, digits, and underscores, a capital first, at least
/// two characters (one capital letter is a program tab's), at most `variable_name_max`.
pub fn name_ok(r: &Rules, name: &str) -> Result<(), String> {
    name_allowed(r, name, "variable")
}

/// [`name_ok`] for a `what` ("variable", 496 "list"): one rule for both.
pub(super) fn name_allowed(r: &Rules, name: &str, what: &str) -> Result<(), String> {
    let max = r.p.programs.variable_name_max;
    if !well_formed(name) {
        return Err(name_form(name, what));
    }
    if name.chars().count() > max {
        return Err(format!("{name:?}: a {what}'s name is at most {max} characters"));
    }
    // 446: `max` ends a `fund` line.
    if !not_a_game_word(name) || name == "MAX" {
        return Err(format!("{name:?} is already a name in the game"));
    }
    Ok(())
}

/// The form alone (the text form's reader, with no rules at hand): `[A-Z][A-Z0-9_]+`.
pub fn well_formed(name: &str) -> bool {
    let mut chars = name.chars();
    matches!(chars.next(), Some(c) if c.is_ascii_uppercase())
        && name.len() >= 2
        && chars.all(|c| c.is_ascii_uppercase() || c.is_ascii_digit() || c == '_')
}

/// A character a word of a line can hold (a name, a number, an id).
pub(crate) fn word_char(c: char) -> bool {
    c.is_ascii_alphanumeric() || c == '_'
}

/// The name a repeat count's `x` follows (`BATCHx`), else the word whole.
pub fn count_stem(word: &str) -> &str {
    word.strip_suffix('x').filter(|s| well_formed(s)).unwrap_or(word)
}

/// (487) What a line's target holds is a variable's name, not a content id (ids are lowercase:
/// a test holds content to it).
pub fn is_name(id: &str) -> bool {
    well_formed(id)
}

/// Why `name`, not [`well_formed`], can't name a `what` ("variable" or "list").
pub(crate) fn name_form(name: &str, what: &str) -> String {
    format!(
        "{name:?}: a {what}'s name is capital letters, digits, and underscores, starting with a letter, \
         at least two characters"
    )
}

/// Neither a content row's name ([`names_content`]) nor a word the text form reads in a
/// number's place: a reading (`DAY`, `YEAR`) or `ALL`. A variable must be one, so a line
/// naming it never reads two ways. (664) But `CORES` is free: an older program's variable of that
/// name still reads, and refusing it would name what the player may not have met. (666) So is every name
/// with `CIPHER` in it.
pub fn not_a_game_word(name: &str) -> bool {
    let lower = name.to_lowercase().replace('_', " ");
    if matches!(lower.as_str(), "cores" | "free cores") || lower.split(' ').any(|w| w == "cipher") {
        return true;
    }
    !names_content(name) && lower != "all" && !crate::program_text::reads_as_reading(&lower)
}

/// A content row's id or name, any case (`AEGIS`), or an ideology's, its plural too (`fund
/// HUMANISTS`): a variable may not take it, so a line naming the row never reads as a variable.
pub fn names_content(name: &str) -> bool {
    let c = content();
    let lower = name.to_lowercase();
    let hit = |id: &str, n: &str| id.to_lowercase() == lower || n.to_lowercase() == lower;
    c.commands.iter().any(|x| hit(&x.id, &x.name))
        || c.buildings.iter().any(|x| hit(&x.id, &x.name))
        || c.resources.iter().any(|x| hit(&x.id, &x.name))
        || c.research.iter().any(|x| hit(&x.id, &x.name))
        || c.projects.iter().any(|x| hit(&x.id, &x.name))
        || c.earth_tech_tracks.iter().any(|x| hit(&x.id, &x.name))
        || AXES.contains(&lower.strip_suffix('s').unwrap_or(&lower))
}

/// (524) What a program's `var` line says, and where it stands.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VarLine {
    pub line: usize,
    pub name: String,
    pub value: VarValue,
    pub life: VarLife,
}

/// (524) A program's `var` lines. A name's later lines are left out, and so is any line below another
/// instruction. One kept as text counts where its words read, so what is declared is the text's
/// alone, never what else reads.
pub fn var_lines(entries: &[Entry]) -> Vec<VarLine> {
    let mut out: Vec<VarLine> = Vec::new();
    for (line, e) in entries.iter().enumerate() {
        let read = match &e.op {
            Op::Note { .. } => continue,
            Op::Var { .. } => Some(e.op.clone()),
            Op::Unparsed { text } if crate::program_text::var_text(text).is_some() => {
                // A kept indent is an error of its own.
                let read = (!text.starts_with(' ')).then(|| crate::program_text::parse_line(text));
                read.and_then(Result::ok).map(|(op, _)| op)
            }
            _ => break,
        };
        if let (Some(Op::Var { name, value, life }), 0) = (read, e.depth) {
            if out.iter().all(|v| v.name != name) {
                out.push(VarLine { line, name, value, life });
            }
        }
    }
    out
}

/// (524) What the programs declare ([`walk`]).
#[derive(Debug, Default)]
pub struct Walk<'a> {
    /// The programs read, in load order.
    pub programs: Vec<ProgramAt>,
    pub declared: BTreeMap<String, Declared>,
    /// (616) Their lines, the draft's too.
    lines: Vec<&'a [Entry]>,
    /// (617) The saved lines of each program a `load` line names that a tab holds with unsaved edits:
    /// the tab's stand for it in what is declared, but these are the ones the line loads.
    saved: Vec<&'a [Entry]>,
    /// (616) The variables their `load` lines name a saved program by, in the order met.
    loads: Vec<String>,
    /// (616) A draft's lines, read in place of its tab's.
    stands: Option<(u32, &'a [Entry])>,
}

/// (524) Reads the programs in load order: the tabs in order, each one's lines from the top, each
/// saved program a `load "<program>"` line names (in a `load {...}` line's braces too) as it is
/// met, once. The first `var` line of a name gives its start value, type and lifetime. A tab that holds a
/// Library program, edits and all, stands for it ([`standing`]). `draft`: more lines, read last (a
/// text in no tab). (616) Then each saved program a `load VARIABLE` line could load: one for every text
/// the variable could hold ([`Texts`]), again until the programs read name no more.
pub fn walk<'a>(r: &Rules, g: &'a GameState, draft: &'a [Entry]) -> Walk<'a> {
    Walk::default().over(r, g, draft)
}

/// (616) [`walk`] with `lines` standing in tab `program` in place of its own.
pub fn walk_draft<'a>(r: &Rules, g: &'a GameState, program: u32, lines: &'a [Entry]) -> Walk<'a> {
    Walk { stands: Some((program, lines)), ..Walk::default() }.over(r, g, &[])
}

impl<'a> Walk<'a> {
    fn over(mut self, r: &Rules, g: &'a GameState, draft: &'a [Entry]) -> Walk<'a> {
        let tabs = g.run.programs.len() as u32;
        for t in 0..tabs {
            self.visit(r, g, ProgramAt::Tab(t));
        }
        self.read(r, g, ProgramAt::Tab(tabs), draft);
        // Each pass reads a program not read before, or is the last.
        while !self.loads.is_empty() {
            let (texts, seen) = (Texts::of_lines(&self.lines), self.lines.len());
            for name in self.loads.clone() {
                for text in texts.of(g, &name) {
                    if let Some(i) = super::loadout_named(g, Some(&text)) {
                        self.load(r, g, i);
                    }
                }
            }
            if self.lines.len() == seen {
                break;
            }
        }
        self
    }

    /// Reads the program Library slot `i` means ([`standing`]).
    fn load(&mut self, r: &Rules, g: &'a GameState, i: u32) {
        let at = standing(g, i);
        let saved = lines_of(g, ProgramAt::Library(i));
        if lines_of(g, at) != saved && !self.saved.contains(&saved) {
            self.saved.push(saved);
        }
        self.visit(r, g, at);
    }

    fn visit(&mut self, r: &Rules, g: &'a GameState, at: ProgramAt) {
        let lines = match self.stands {
            Some((t, lines)) if at == ProgramAt::Tab(t) => lines,
            _ => lines_of(g, at),
        };
        if !lines.is_empty() && !self.programs.contains(&at) {
            self.programs.push(at);
            self.read(r, g, at, lines);
        }
    }

    fn read(&mut self, r: &Rules, g: &'a GameState, by: ProgramAt, lines: &'a [Entry]) {
        self.lines.push(lines);
        for VarLine { name, value: start, life, .. } in var_lines(lines) {
            if name_ok(r, &name).is_ok() {
                self.declared.entry(name).or_insert(Declared { start, by, life });
            }
        }
        for load in lines.iter().flat_map(loaded) {
            match load {
                Loads::Named(name) => {
                    if let Some(i) = super::loadout_named(g, Some(&name)) {
                        self.load(r, g, i);
                    }
                }
                Loads::By(name) if !self.loads.contains(&name) => self.loads.push(name),
                Loads::By(_) => {}
            }
        }
    }

    /// (616) What the lines read give each text variable, (617) and the saved ones a `load` line loads.
    pub fn texts(&self) -> Texts {
        Texts::of_lines(self.lines.iter().chain(&self.saved))
    }
}

/// (616) The texts the programs' lines give each variable. No line joins texts, so every one a variable
/// could hold is written out in some line, or is what it holds now.
#[derive(Debug, Default)]
pub struct Texts {
    /// By variable: its `var` lines' texts, its `X = "..."` lines', and the entries of a list it is
    /// set from.
    written: BTreeMap<String, BTreeSet<String>>,
    /// By variable: those it is set from (`X = Y`).
    from: BTreeMap<String, BTreeSet<String>>,
}

impl Texts {
    fn of_lines<'a>(programs: impl IntoIterator<Item = &'a &'a [Entry]>) -> Texts {
        let mut out = Texts::default();
        programs.into_iter().for_each(|lines| out.read(lines));
        out
    }

    /// Adds one program's lines, a line kept as text by its words.
    fn read(&mut self, lines: &[Entry]) {
        let ops: Vec<Cow<Op>> = lines.iter().flat_map(giving).collect();
        for op in &ops {
            match &**op {
                Op::Var { name, value: VarValue::Text { text }, .. }
                | Op::Set { var: name, value: SetValue::Text(text) } => self.write(name, text),
                Op::Set { var, value: SetValue::Reading(Reading::Variable { name }) } => {
                    self.from.entry(var.clone()).or_default().insert(name.clone());
                }
                // The program's own list, wherever it stands there.
                Op::Lookup { var, list, .. } => {
                    for list in ops.iter().filter_map(|x| match &**x {
                        Op::List { name, entries } if name == list => Some(entries),
                        _ => None,
                    }) {
                        for v in list {
                            if let VarValue::Text { text } = v {
                                self.write(var, text);
                            }
                        }
                    }
                }
                _ => {}
            }
        }
    }

    fn write(&mut self, name: &str, text: &str) {
        self.written.entry(name.to_string()).or_default().insert(text.to_string());
    }

    /// Every text variable `name` could hold: what the lines give it or a variable it is set from, and
    /// what each of them holds now (kept, perhaps, from a program no longer loaded).
    pub fn of(&self, g: &GameState, name: &str) -> BTreeSet<String> {
        let mut out = BTreeSet::new();
        let (mut names, mut at) = (vec![name], 0);
        while let Some(&n) = names.get(at) {
            at += 1;
            out.extend(self.written.get(n).into_iter().flatten().cloned());
            out.extend(text(g, n).map(str::to_string));
            for from in self.from.get(n).into_iter().flatten() {
                if !names.contains(&from.as_str()) {
                    names.push(from);
                }
            }
        }
        out
    }
}

/// (616) What a line may give variables, as [`Texts`] reads it: itself, a kept one's words, or the lines
/// in a `load {...}` line's braces.
fn giving(e: &Entry) -> Vec<Cow<'_, Op>> {
    match &e.op {
        Op::Unparsed { text } if text.contains('=') => {
            let read = crate::program_text::parse_line(text.trim());
            read.map_or(Vec::new(), |(op, _)| match op {
                Op::Act { verb: Verb::LoadInline, .. } => {
                    giving(&Entry::new(op)).into_iter().map(|x| Cow::Owned(x.into_owned())).collect()
                }
                op => vec![Cow::Owned(op)],
            })
        }
        Op::Act { verb: Verb::LoadInline, target: Some(code), .. } if code.contains('=') => {
            let lines = crate::program_text::inline_lines(code).unwrap_or_default();
            lines.into_iter().map(|x| Cow::Owned(x.op)).collect()
        }
        Op::Var { .. } | Op::Set { .. } | Op::List { .. } | Op::Lookup { .. } => vec![Cow::Borrowed(&e.op)],
        _ => Vec::new(),
    }
}

/// (524) The program Library slot `i` means now: the first tab that holds it, its unsaved edits
/// counted, or the saved one.
fn standing(g: &GameState, i: u32) -> ProgramAt {
    let held = g.run.programs.iter().position(|p| p.source == Some(i) && !p.entries.is_empty());
    held.map_or(ProgramAt::Library(i), |t| ProgramAt::Tab(t as u32))
}

/// A program's lines (none for one that isn't there).
fn lines_of(g: &GameState, at: ProgramAt) -> &[Entry] {
    match at {
        ProgramAt::Tab(t) => g.run.programs.get(t as usize).map_or(&[], |p| &p.entries),
        ProgramAt::Library(i) => g.career.library.get(i as usize).map_or(&[], |l| &l.entries),
    }
}

/// What a line loads a saved program by.
enum Loads {
    /// Its name.
    Named(String),
    /// (616) The text variable that names it.
    By(String),
}

/// The saved programs a line loads, by name or (616) by variable. One kept as text (it stands under an `if` that
/// doesn't read) counts by its words: the program it loads may declare what that `if` lacks.
fn loaded(e: &Entry) -> Vec<Loads> {
    let is_load = |text: &str| {
        let word = text.trim_start().split(|c: char| !c.is_alphabetic()).next();
        word.is_some_and(|w| w.eq_ignore_ascii_case("load"))
    };
    match &e.op {
        Op::Act { verb: Verb::LoadProgram, target: Some(name), .. } => vec![Loads::Named(name.clone())],
        Op::Act { verb: Verb::LoadProgram, .. } => e.var.iter().map(|v| Loads::By(v.clone())).collect(),
        // A `load` in the braces: `into` stands on no other line of theirs.
        Op::Act { verb: Verb::LoadInline, target: Some(code), .. } if code.contains("into") => {
            crate::program_text::inline_lines(code).unwrap_or_default().iter().flat_map(loaded).collect()
        }
        Op::Unparsed { text } if is_load(text) => crate::program_text::parse_line(text.trim())
            .map_or(Vec::new(), |(op, var)| loaded(&Entry { var, ..Entry::new(op) })),
        _ => Vec::new(),
    }
}

/// (524) A program as the player knows it: `Program A`, with its Library name, or a saved one's
/// name.
pub fn program_name(g: &GameState, at: ProgramAt) -> String {
    let saved = |i: u32| g.career.library.get(i as usize).map(|l| l.name.clone());
    match at {
        ProgramAt::Library(i) => saved(i).unwrap_or_default(),
        ProgramAt::Tab(t) => match g.run.programs.get(t as usize) {
            None => "this program".to_string(),
            Some(p) => match p.source.and_then(saved) {
                Some(name) => format!("Program {} ({name})", slot_letter(t)),
                None => format!("Program {}", slot_letter(t)),
            },
        },
    }
}

/// (524) Reads the variables again from the programs' lines, once any of them could have changed:
/// one the game holds no value of, or one of another type, takes its start value; every other keeps
/// its current one, (527) which lasts as its line says now. Then every tab's red lines are read again, a saved tab staying saved: a line that
/// waited for a variable runs, one a variable's new type doesn't fit is kept as text.
pub fn refresh(r: &Rules, g: &mut GameState) {
    declare(r, g);
    for i in 0..g.run.programs.len() {
        let p = &g.run.programs[i];
        let owned = |lines: &[Entry]| match fitted(r, g, lines) {
            Cow::Owned(now) => Some(now),
            Cow::Borrowed(_) => None,
        };
        let entries = owned(&p.entries);
        let base = if let Saved::Was(base) = &p.saved { owned(base) } else { None };
        let p = &mut g.run.programs[i];
        if let Some(now) = base {
            p.saved = Saved::Was(now);
        }
        if let Some(now) = entries {
            p.entries = now;
            // Its `var` lines may be more now, or (one gone red) fewer.
            p.entry = p.wrap((p.entry as usize).max(p.top())) as u32;
        }
    }
}

/// The variables the programs' lines declare now, each new one started ([`start_new`]), (527) and what
/// each line says noted for when it is gone.
pub(crate) fn declare(r: &Rules, g: &mut GameState) {
    g.run.declared = walk(r, g, &[]).declared;
    start_new(g);
    for (name, d) in &g.run.declared {
        let saved = match d.by {
            ProgramAt::Library(i) => Some(i),
            ProgramAt::Tab(t) => g.run.programs.get(t as usize).and_then(|p| p.source),
        };
        let saved = saved.and_then(|i| g.career.library.get(i as usize)).map(|l| l.name.clone());
        let by = saved.unwrap_or_else(|| program_name(g, d.by));
        g.run.kept.insert(name.clone(), Kept { start: d.start.clone(), life: d.life, by });
    }
}

/// (616) A running line, or the Variables panel, gives variable `name` its new value. Where that lets go of a text no line writes
/// (one kept from a program no longer loaded), the programs a `load` line could load by it may be fewer, so
/// what they declare is read again.
pub(super) fn put(r: &Rules, g: &mut GameState, name: &str, value: VarValue) {
    let was = g.run.variables.insert(name.to_string(), value);
    let text = matches!(was, Some(VarValue::Text { .. })) && was.as_ref() != g.run.variables.get(name);
    if text && walk(r, g, &[]).declared != g.run.declared {
        refresh(r, g);
    }
}

/// (527) Lets go of the values that last no longer than `life`, which has ended.
pub(crate) fn end(run: &mut Run, life: VarLife) {
    run.kept.retain(|_, k| k.life != life);
    let kept = &run.kept;
    run.variables.retain(|name, _| kept.contains_key(name));
}

/// Gives each variable the game holds no value of, or one of another type, its start value.
fn start_new(g: &mut GameState) {
    for (name, d) in &g.run.declared {
        if g.run.variables.get(name).is_none_or(|v| v.kind() != d.start.kind()) {
            g.run.variables.insert(name.clone(), d.start.clone());
        }
    }
}

/// (524) An edit of tab `program` has been read (`Run.declared`): the variables it brings start,
/// and those whose `var` line it changed (`edited`, where that line is the one that counts) take
/// the new start value now, as the Variables panel's edit gives it.
pub(super) fn start(g: &mut GameState, program: u32, edited: &[String]) {
    start_new(g);
    for name in edited {
        if let Some(d) = g.run.declared.get(name).filter(|d| d.by == ProgramAt::Tab(program)) {
            g.run.variables.insert(name.clone(), d.start.clone());
        }
    }
}

/// (524) The variables whose `var` line in `was` has another value in `now`, one half typed in
/// `was` (`var RESERVE =`) included, (527) where its value is not the one last declared (`Run.kept`):
/// finishing the line as it stood keeps the current value. Another lifetime alone is no such change.
pub(super) fn edited(g: &GameState, was: &[Entry], now: &[Entry]) -> Vec<String> {
    let old = var_lines(was);
    let half = |name: &str| {
        was.iter().any(|e| match &e.op {
            Op::Unparsed { text } => {
                crate::program_text::var_text(text).is_some_and(|x| x.split(['=', ' ']).next() == Some(name))
                    && crate::program_text::parse_line(text).is_err()
            }
            _ => false,
        })
    };
    let changed = |now: &VarLine| match old.iter().find(|v| v.name == now.name) {
        Some(v) => v.value != now.value,
        None => half(&now.name) && g.run.kept.get(&now.name).is_none_or(|k| k.start != now.value),
    };
    var_lines(now).into_iter().filter(changed).map(|v| v.name).collect()
}

/// A line may name the variable: a program declares it (`Run.declared`), (527) or did, and its value
/// lasts.
pub fn known(g: &GameState, name: &str) -> bool {
    g.run.declared.contains_key(name) || g.run.variables.contains_key(name)
}

/// (487) A variable's type, by the line that declares it, (527) else by the value it left; `None` for
/// one not [`known`].
pub fn kind(g: &GameState, name: &str) -> Option<VarType> {
    let declared = g.run.declared.get(name).map(|d| &d.start);
    declared.or_else(|| g.run.variables.get(name)).map(VarValue::kind)
}

/// Every variable a line may name ([`known`]), by name: each declared one has a value ([`start_new`]).
pub fn names(g: &GameState) -> impl Iterator<Item = &String> {
    g.run.variables.keys()
}

/// (527) A Library program renamed is named so where it last declared a variable.
pub(super) fn renamed(g: &mut GameState, from: &str, to: &str) {
    for k in g.run.kept.values_mut().filter(|k| k.by == from) {
        k.by = to.to_string();
    }
}

/// (524) The first variable the line names, in its braces too, that is not [`known`].
pub(super) fn unknown(g: &GameState, e: &Entry) -> Option<String> {
    e.variables_within().into_iter().find(|n| !known(g, n))
}

/// A number variable's current value (0 for one not in the run's table, or of another type).
pub fn value(g: &GameState, name: &str) -> Fx {
    match g.run.variables.get(name) {
        Some(VarValue::Number(v)) => *v,
        _ => Fx::ZERO,
    }
}

/// (487) The id an ideology, resource or project variable holds now.
pub fn id<'a>(g: &'a GameState, name: &str) -> Option<&'a str> {
    match g.run.variables.get(name) {
        Some(VarValue::Named(n)) => Some(n.id()),
        _ => None,
    }
}

/// (616) The text a text variable holds now.
pub fn text<'a>(g: &'a GameState, name: &str) -> Option<&'a str> {
    match g.run.variables.get(name) {
        Some(VarValue::Text { text }) => Some(text),
        _ => None,
    }
}

/// (619) Which of `names` a `load` line's `name` means: the first that is it, else the first that is
/// it but for capitals.
pub(crate) fn name_among<'a>(names: impl Iterator<Item = &'a str> + Clone, name: &str) -> Option<u32> {
    let at = |same: &dyn Fn(&str) -> bool| names.clone().position(same);
    at(&|n| n == name).or_else(|| at(&|n| same_text(n, name))).map(|i| i as u32)
}

/// (616) Whether two texts are the same: capitals don't count.
fn same_text(a: &str, b: &str) -> bool {
    a.to_lowercase() == b.to_lowercase()
}

/// (616) The variable and the quoted text of a comparison that can never hold as the programs stand:
/// none of the texts the variable could hold (`texts`). `None` for any other clause.
pub fn never_holds<'a>(g: &GameState, texts: &Texts, c: &'a Clause) -> Option<(&'a str, &'a str)> {
    let (Reading::Variable { name }, Some(with)) = (&c.reading, &c.text) else {
        return None;
    };
    let held = texts.of(g, name);
    (kind(g, name) == Some(VarType::Text) && !held.iter().any(|t| same_text(t, with))).then_some((name, with))
}

/// A variable's current value as a count: whole, at least 0.
pub fn count(g: &GameState, name: &str) -> u32 {
    u32::try_from(value(g, name).floor_int().max(0)).unwrap_or(u32::MAX)
}

/// (487) A resource a program line can name: every one but land and processors, which have lines
/// and readings of their own.
fn resource_ok(id: &str) -> bool {
    id != economy::LAND && id != super::PROCESSORS && content().resource(id).is_some()
}

/// (487) The type of thing an id names, among those a variable holds. No two of them share an
/// id (a test holds content to it).
pub fn kind_of(id: &str) -> Option<VarType> {
    if AXES.contains(&id) {
        Some(VarType::Ideology)
    } else if resource_ok(id) {
        Some(VarType::Resource)
    } else {
        content().project(id).map(|_| VarType::Project)
    }
}

/// (487) A thing's name as the game writes it (its id for one this build lacks).
pub fn thing_name(id: &str) -> String {
    let c = content();
    if AXES.contains(&id) {
        return crate::view::numbers::capitalize(id);
    }
    let resource = c.resource(id).map(|x| x.name.as_str());
    resource.or_else(|| c.project(id).map(|x| x.name.as_str())).unwrap_or(id).to_string()
}

/// (487) What a variable of `kind` can hold, as the panel offers it: (id, name). Resources and
/// projects are the ones the player has seen this career, so none is given away. Empty for a
/// number and (616) a text.
pub fn choices(r: &Rules, g: &GameState, kind: VarType) -> Vec<(String, String)> {
    let c = content();
    let seen = &g.career.unlocked;
    match kind {
        VarType::Number | VarType::Text => Vec::new(),
        VarType::Ideology => AXES.iter().map(|a| (a.to_string(), thing_name(a))).collect(),
        VarType::Resource => c
            .resources
            .iter()
            .filter(|x| resource_ok(&x.id) && (economy::shown(g, x) || seen.resources.contains(&x.id)))
            .map(|x| (x.id.clone(), x.name.clone()))
            .collect(),
        VarType::Project => c
            .projects
            .iter()
            .filter(|p| crate::modules::career::project_met(r, g, p))
            .map(|p| (p.id.clone(), p.name.clone()))
            .collect(),
    }
}

/// (487) The start value a variable takes when its type is changed: 0, (616) an empty text, or the
/// first choice.
fn default_value(r: &Rules, g: &GameState, kind: VarType) -> Result<VarValue, String> {
    match kind {
        VarType::Number => return Ok(VarValue::Number(Fx::ZERO)),
        VarType::Text => return Ok(VarValue::text("")),
        VarType::Ideology | VarType::Resource | VarType::Project => {}
    }
    let first = choices(r, g, kind).into_iter().next();
    first.and_then(|(id, _)| VarValue::named(kind, &id)).ok_or_else(|| format!("no {} to hold yet", kind.word()))
}

/// The value is a number, a thing of its type, or (616) a text a line can write.
pub(super) fn value_ok(r: &Rules, value: &VarValue) -> Result<(), String> {
    match value {
        VarValue::Named(n) if kind_of(n.id()) != Some(value.kind()) => {
            Err(format!("no {} {:?}", value.kind().word(), n.id()))
        }
        VarValue::Text { text } => text_ok(r, text),
        _ => Ok(()),
    }
}

/// (616) A text a line can hold between its quotes: no double quote in it, one line, no longer than a
/// line's text may be.
pub(super) fn text_ok(r: &Rules, text: &str) -> Result<(), String> {
    let max = r.p.programs.line_text_max;
    if text.contains(crate::program_text::QUOTES) {
        Err("a text can't have a double quote in it".to_string())
    } else if text.contains(char::is_control) {
        Err("a text is one line, with no tabs".to_string())
    } else if text.chars().count() > max {
        Err(format!("a text is at most {max} characters"))
    } else {
        Ok(())
    }
}

/// (524) The Variables panel's Add: `var <NAME> = <value>` at the top of tab `program`, after the
/// `var` lines it has. (527) A value of that type the name still holds stays, as for any line that
/// comes back.
pub fn add_variable(
    r: &Rules,
    g: &mut GameState,
    program: u32,
    name: &str,
    value: &VarValue,
    life: VarLife,
) -> Result<(), String> {
    name_ok(r, name)?;
    value_ok(r, value)?;
    if let Some(d) = g.run.declared.get(name) {
        return Err(format!("there is a variable {name} already: {} declares it", program_name(g, d.by)));
    }
    // 496: a name is a list's or a variable's, never both.
    for (i, p) in g.run.programs.iter().enumerate() {
        let list = |e: &Entry| matches!(&e.op, Op::List { name: n, .. } if n == name);
        if let Some(l) = p.entries.iter().position(list) {
            return Err(format!("{name} is a list in Program {}, line {}", slot_letter(i as u32), l + 1));
        }
    }
    let p = super::program_mut(g, program)?;
    let (mut lines, at) = (p.entries.clone(), p.top());
    let mut from: Vec<Option<u32>> = (0..lines.len() as u32).map(Some).collect();
    lines.insert(at, Entry::new(Op::Var { name: name.to_string(), value: value.clone(), life }));
    from.insert(at, None);
    super::edit_program(r, g, program, &lines, &from)
}

/// Sets a variable's start value (the Variables panel's edit), its current value with it: (524)
/// rewrites the `var` line that gives it. Its type stays ([`set_type`] changes it).
pub fn set_variable(r: &Rules, g: &mut GameState, name: &str, value: &VarValue) -> Result<(), String> {
    value_ok(r, value)?;
    match kind(g, name) {
        Some(k) if k != value.kind() => Err(format!("{name} is {}, not {}", k.a(), value.kind().a())),
        _ => rewrite(r, g, name, Change::Value(value)),
    }
}

/// (527) Sets how long a variable's value lasts: rewrites the `var` line that gives it. The current
/// value stays, and lines may use the variable.
pub fn set_life(r: &Rules, g: &mut GameState, name: &str, life: VarLife) -> Result<(), String> {
    if g.run.declared.get(name).is_some_and(|d| d.life == life) {
        return Ok(());
    }
    rewrite(r, g, name, Change::Life(life))
}

/// What [`rewrite`] does to a `var` line.
enum Change<'a> {
    /// Another start value, the current one with it.
    Value(&'a VarValue),
    Life(VarLife),
    Gone,
}

/// (524) Changes the `var` line that gives a variable: in its tab as an edit there, the pointer left
/// on its line, or in its Library program at once.
fn rewrite(r: &Rules, g: &mut GameState, name: &str, to: Change) -> Result<(), String> {
    let by = g.run.declared.get(name).map(|d| d.by).ok_or_else(|| {
        if known(g, name) {
            format!("no loaded program declares {name}")
        } else {
            format!("no variable {name}")
        }
    })?;
    let mut lines = lines_of(g, by).to_vec();
    let was = var_lines(&lines).into_iter().find(|v| v.name == name).ok_or_else(|| format!("no variable {name}"))?;
    let VarLine { line, value, life, .. } = was;
    let mut from: Vec<Option<u32>> = (0..lines.len() as u32).map(Some).collect();
    let name = name.to_string();
    match to {
        Change::Value(value) => lines[line].op = Op::Var { name: name.clone(), value: value.clone(), life },
        Change::Life(life) => lines[line].op = Op::Var { name: name.clone(), value, life },
        Change::Gone => {
            lines.remove(line);
            from.remove(line);
        }
    }
    match by {
        ProgramAt::Tab(t) => super::edit_program(r, g, t, &lines, &from)?,
        ProgramAt::Library(i) => {
            g.career.library[i as usize].entries = lines;
            refresh(r, g);
        }
    }
    if let Change::Value(value) = to {
        // 616: the text let go of may have been the only one to name a program.
        put(r, g, &name, value.clone());
    }
    Ok(())
}

/// (524) A line that names a variable besides the one that gives it ([`mentions`]): another `var`
/// line that declares it, with what it says, or a line that uses it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Mention {
    pub program: ProgramAt,
    pub line: usize,
    pub declares: Option<(VarValue, VarLife)>,
}

/// What the programs say of each variable besides the line that gives it, in load order. A line kept
/// as text uses none, but a `var` line's words still declare.
pub fn mentions(r: &Rules, g: &GameState) -> BTreeMap<String, Vec<Mention>> {
    let mut out: BTreeMap<String, Vec<Mention>> = BTreeMap::new();
    for program in walk(r, g, &[]).programs {
        // A saved program's lines as they would load.
        let lines = fitted(r, g, lines_of(g, program));
        for VarLine { line, name, value, life } in var_lines(&lines) {
            if g.run.declared.get(&name).is_some_and(|d| d.by != program) {
                out.entry(name).or_default().push(Mention { program, line, declares: Some((value, life)) });
            }
        }
        for (line, e) in lines.iter().enumerate() {
            let mut names = e.variables_within();
            names.sort();
            names.dedup();
            for name in names {
                out.entry(name).or_default().push(Mention { program, line, declares: None });
            }
        }
    }
    out
}

/// Refused while a line uses the variable (`declared`: while another `var` line declares it too),
/// saying which.
fn unused(r: &Rules, g: &GameState, name: &str, declared: bool) -> Result<(), String> {
    if !known(g, name) {
        return Err(format!("no variable {name}"));
    }
    let all = mentions(r, g).remove(name).unwrap_or_default();
    match all.into_iter().find(|m| declared || m.declares.is_none()) {
        Some(m) => {
            let what = if m.declares.is_some() { "declared" } else { "used" };
            let too = if m.declares.is_some() { "too, " } else { "" };
            Err(format!("{name} is {what} {too}by {}, line {}", program_name(g, m.program), m.line + 1))
        }
        None => Ok(()),
    }
}

/// (487) Changes a variable's type: refused while another line names it. Its `var` line takes the new
/// type's default.
pub fn set_type(r: &Rules, g: &mut GameState, name: &str, to: VarType) -> Result<(), String> {
    if kind(g, name) == Some(to) {
        return Ok(());
    }
    unused(r, g, name, true)?;
    let value = default_value(r, g, to)?;
    rewrite(r, g, name, Change::Value(&value))
}

/// Takes away the `var` line that gives a variable: refused while a program line uses it. (527) Its
/// value goes too, unless another program declares it.
pub fn remove_variable(r: &Rules, g: &mut GameState, name: &str) -> Result<(), String> {
    unused(r, g, name, false)?;
    rewrite(r, g, name, Change::Gone)?;
    if !g.run.declared.contains_key(name) {
        g.run.variables.remove(name);
        g.run.kept.remove(name);
        refresh(r, g);
    }
    Ok(())
}

/// (487) Lines as they read here, with the variables there are: one naming a variable not
/// [`known`], or one of a type that doesn't fit, is kept as text, red with its
/// reason, as a line typed so would be; so is one its program's other lines refuse
/// ([`super::lists::Lists`]). (493) One kept as text is read again. (494) One still text keeps all
/// its words: only a typed line is cut to `line_text_max`.
pub fn fitted<'a>(r: &Rules, g: &GameState, entries: &'a [Entry]) -> Cow<'a, [Entry]> {
    // 619: a note's kept indent is read again too.
    let kept = |e: &Entry| match &e.op {
        Op::Unparsed { .. } => true,
        Op::Note { text } => !crate::program_text::note_parts(text).0.is_empty(),
        _ => false,
    };
    let read = entries.iter().any(kept).then(|| {
        let text = crate::program_text::to_text(entries);
        crate::program_text::read_text(r, g, &text).entries
    });
    let lines = match read.filter(|now| now.len() == entries.len()) {
        Some(mut now) => {
            for (e, was) in now.iter_mut().zip(entries) {
                if let (Op::Unparsed { text }, Op::Unparsed { text: whole }) = (&mut e.op, &was.op) {
                    if e.depth == was.depth && whole.starts_with(text.as_str()) {
                        text.clone_from(whole);
                    }
                }
            }
            Cow::Owned(now)
        }
        None => Cow::Borrowed(entries),
    };
    let bad = |e: &Entry| type_error(g, e).is_some() || unknown(g, e).is_some();
    let lines = if !lines.iter().any(bad) && !super::var_below(&lines) {
        lines
    } else {
        let mut out = lines.into_owned();
        for e in &mut out {
            if bad(e) {
                let op = Op::Unparsed { text: crate::program_text::entry_text(e) };
                *e = Entry { gap: e.gap, ..Entry::at(op, e.depth) };
            }
        }
        super::settle(&mut out);
        Cow::Owned(out)
    };
    // 496: then what its lists refuse, a list whose name is a variable's here among them.
    match super::lists::settled(r, g, &lines) {
        Cow::Owned(out) => Cow::Owned(out),
        Cow::Borrowed(_) => lines,
    }
}

/// (487) Why the type of a variable a line names doesn't fit where the line names it, naming the
/// type (`promote AXIS`, `AXIS = 5`); `None` when each fits, or isn't [`known`]. (503) A line
/// in a `load {...}` line's braces likewise, named. (524) A `var` line of another type than the one
/// that gives the variable likewise.
pub fn type_error(g: &GameState, e: &Entry) -> Option<String> {
    let braced = e.braced();
    let inner = braced.iter().enumerate().find_map(|(k, x)| Some((k, type_error(g, x)?)));
    if let Some((k, why)) = inner {
        return Some(crate::program_text::in_braces(k, braced.len(), &why));
    }
    for (n, slot) in e.uses() {
        let Some(k) = kind(g, n).filter(|k| !slot.takes(*k)) else { continue };
        if let (VarType::Ideology, Op::Act { verb: Verb::Fund, up_to: Some(_), .. }, Slot::Project) = (k, &e.op, slot) {
            return Some(format!("{n} is an ideology, which is funded up to a rank: fund {n} up to rank K"));
        }
        return Some(format!("{n} is {}: {} goes there", k.a(), slot.words()));
    }
    match &e.op {
        Op::If { when } | Op::ElseIf { when } | Op::While { when } => when.clauses().find_map(|c| compare_error(g, c)),
        Op::Set { var, value } => assign_error(g, var, value),
        Op::Var { name, value, .. } => {
            let d = g.run.declared.get(name).filter(|d| d.start.kind() != value.kind())?;
            Some(format!("{name} is {}: {} declares it first", d.start.kind().a(), program_name(g, d.by)))
        }
        // 496: a name is a list's or a variable's, never both. 527: a value no program declares any more
        // keeps no list from its name.
        Op::List { name, .. } if g.run.declared.contains_key(name) => {
            Some(format!("{name} is a variable: give the list another name"))
        }
        _ => None,
    }
}

/// (487) [`type_error`] for a clause with a variable alone on its left: a number compares with a
/// number, a resource with a number (its stock) or a resource, any other with its own type; names
/// and (616) texts by `=` alone.
fn compare_error(g: &GameState, c: &Clause) -> Option<String> {
    let Reading::Variable { name: a } = &c.reading else {
        return None;
    };
    let ka = kind(g, a)?;
    // The other side: what it is called and its type.
    let (b, kb) = match (&c.name, &c.var, &c.text) {
        (Some(id), ..) => (thing_name(id), kind_of(id)?),
        (None, Some(v), _) => (v.clone(), kind(g, v)?),
        (None, None, Some(text)) => (quoted(text), VarType::Text),
        (None, None, None) => (c.value.to_string(), VarType::Number),
    };
    match (ka, kb) {
        (VarType::Number | VarType::Resource, VarType::Number) => None,
        (VarType::Number, _) => Some(format!("{a} is a number, and {b} is {}", kb.a())),
        (_, VarType::Number) if c.var.is_none() => Some(format!("{a} is {}, not a number: {}", ka.a(), instead(a, ka))),
        (VarType::Text, _) if c.name.is_some() => Some(unquoted_text(a, &b)),
        _ if ka != kb => Some(format!("{a} is {}, and {b} is {}", ka.a(), kb.a())),
        _ if c.cmp != Cmp::Eq => {
            let what = if ka == VarType::Text { "texts" } else { "names" };
            Some(format!("{a} is {}: {what} compare with = alone", ka.a()))
        }
        _ => None,
    }
}

/// (616) Why a thing's name with no quotes doesn't go with a text variable.
fn unquoted_text(var: &str, name: &str) -> String {
    format!("{var} is a text, which goes in quotes: {var} = {}", quoted(&name.to_lowercase()))
}

/// What to write in place of a number beside a variable of type `k`.
fn instead(name: &str, k: VarType) -> String {
    match k {
        VarType::Ideology => format!("{name} = <ideology>, or {name} rank for its rank"),
        VarType::Project => format!("{name} = <project>, or {name} completed for its count"),
        VarType::Text => format!("{name} = {}", quoted("<text>")),
        VarType::Number | VarType::Resource => format!("{name} = <{}>", k.word()),
    }
}

/// (487) [`type_error`] for an `X = value` line: the variable's type decides what the right side
/// means, so a resource's name is its amount for a number and itself for a resource.
fn assign_error(g: &GameState, var: &str, value: &SetValue) -> Option<String> {
    let k = kind(g, var)?;
    let needs = || {
        let what = format!("<{}>", k.word());
        Some(format!("{var} is {}: {var} = {}", k.a(), if k == VarType::Text { quoted(&what) } else { what }))
    };
    let mixed = |b: String, kb: VarType| Some(format!("{var} is {}, and {b} is {}", k.a(), kb.a()));
    match value {
        SetValue::Number(_) | SetValue::Add(_) | SetValue::Sub(_) | SetValue::Mul(_) | SetValue::Div(_)
            if k != VarType::Number =>
        {
            needs()
        }
        SetValue::Reading(Reading::Variable { name }) => match kind(g, name)? {
            kb if kb == k || (k, kb) == (VarType::Number, VarType::Resource) => None,
            kb => mixed(name.clone(), kb),
        },
        SetValue::Text(text) if k != VarType::Text => mixed(quoted(text), VarType::Text),
        SetValue::Reading(Reading::Amount { resource: id }) | SetValue::Name(id)
            if k == VarType::Text && !is_name(id) =>
        {
            Some(unquoted_text(var, &thing_name(id)))
        }
        SetValue::Reading(Reading::Amount { resource }) if k != VarType::Number && !is_name(resource) => {
            match kind_of(resource) {
                Some(VarType::Resource) if k == VarType::Resource => None,
                _ if k == VarType::Resource => Some(format!("{var} can't hold {}", thing_name(resource))),
                _ => mixed(thing_name(resource), VarType::Resource),
            }
        }
        SetValue::Reading(_) if k != VarType::Number => needs(),
        SetValue::Name(id) => match kind_of(id) {
            Some(kb) if kb == k => None,
            Some(kb) => mixed(thing_name(id), kb),
            None => needs(),
        },
        _ => None,
    }
}

/// (487) Whether a line's target names an ideology, resource or project variable, or (616) a `load`
/// line a text one: what it runs changes with the variable's value ([`named`]).
pub fn names_things(e: &Entry) -> bool {
    e.op.things().iter().any(|(t, _)| is_name(t)) || loads_by(e).is_some()
}

/// (616) The text variable a `load` or `load talents` line names what it loads by.
pub fn loads_by(e: &Entry) -> Option<&str> {
    e.var.as_deref().filter(|_| e.op.loads_name())
}

/// (487) The line with each variable its target names replaced by its value now, as if that name
/// were typed in: `fund AXIS` becomes its ideology's Fund command. A number's variable stays
/// ([`super::resolved`] puts it in), and so does one a reading names ([`reading_now`]). A value
/// the line can't take is put in all the same ([`value_error`] says why it fails).
pub fn named<'a>(g: &GameState, e: &'a Entry) -> Cow<'a, Entry> {
    if !names_things(e) {
        return Cow::Borrowed(e);
    }
    let mut out = e.clone();
    // 616: what it loads, by the text the variable holds.
    if let (Some(v), Op::Act { target, .. }) = (loads_by(e), &mut out.op) {
        *target = Some(text(g, v).unwrap_or_default().to_string());
        out.var = None;
        return Cow::Owned(out);
    }
    // An ideology's Fund line is a command's.
    let funds = match &e.op {
        Op::Command { command, target: Some(t), count, up_to_rank, .. } if command == FUND => {
            Some((t, *count, *up_to_rank))
        }
        Op::Act { verb: Verb::Fund, target: Some(t), .. } if kind(g, t) == Some(VarType::Ideology) => {
            Some((t, 1, None))
        }
        _ => None,
    };
    if let Some((t, count, up_to_rank)) = funds {
        if let Some(c) = id(g, t).and_then(ideology::fund_command) {
            out.op = Op::fund_to(&c.id, None, count, up_to_rank);
        }
        return Cow::Owned(out);
    }
    out.op.map_things(|t| id(g, t).map(str::to_string));
    // 560: a variable holding a good the line names already is ignored: the first place stands.
    if let Op::Act { verb: Verb::Prioritize, target: Some(t), .. } = &mut out.op {
        let mut once: Vec<String> = Vec::new();
        for x in crate::state::target_names(t) {
            if !once.iter().any(|o| o == x) {
                once.push(x.to_string());
            }
        }
        *t = crate::state::join_target(once);
    }
    Cow::Owned(out)
}

/// (487) A reading of a variable's thing as it reads now, the thing in it: `Err`, why the value
/// doesn't fit there (the demand of a resource that isn't traded). `None` for a reading that names
/// no variable, or one alone.
pub fn reading_now(r: &Rules, g: &GameState, w: &Reading) -> Option<Result<Reading, String>> {
    let (name, _) = w.thing().filter(|(t, _)| is_name(t))?;
    let mut now = w.clone();
    *now.thing_mut()? = id(g, name)?.to_string();
    Some(super::check_reading(r, &now).map(|()| now))
}

/// (487) Whether a comparison of names holds (`if GOOD = titanium`, `if AXIS = OTHER`), or (616) of
/// texts (`if GOAL = "build ships"`), capitals aside; `None` for any other clause.
pub fn names_match(g: &GameState, c: &Clause) -> Option<bool> {
    let Reading::Variable { name } = &c.reading else {
        return None;
    };
    if let Some(left) = text(g, name) {
        let right = match (&c.text, &c.var) {
            (Some(right), _) => right.as_str(),
            (None, Some(v)) => text(g, v)?,
            (None, None) => return None,
        };
        return Some(same_text(left, right));
    }
    let left = id(g, name)?;
    let right = match (&c.name, &c.var) {
        (Some(right), _) => right.as_str(),
        (None, Some(v)) => id(g, v)?,
        (None, None) => return None,
    };
    Some(left == right)
}

/// (487) What an `X = value` line gives a variable that holds a name or (616) a text; `None` for a
/// number's, or a right side its type doesn't take (`check_line` refuses those).
pub fn name_given(g: &GameState, var: &str, value: &SetValue) -> Option<VarValue> {
    let k = kind(g, var)?;
    if k == VarType::Text {
        return match value {
            SetValue::Text(text) => Some(VarValue::text(text)),
            SetValue::Reading(Reading::Variable { name }) => text(g, name).map(VarValue::text),
            _ => None,
        };
    }
    let id = match value {
        SetValue::Name(id) => id,
        SetValue::Reading(Reading::Amount { resource }) => resource,
        SetValue::Reading(Reading::Variable { name }) => id(g, name)?,
        _ => return None,
    };
    (kind_of(id) == Some(k)).then(|| VarValue::named(k, id)).flatten()
}

/// (607) The variable an `X = X / N` line divides by, while it holds 0: the line fails, and X keeps its
/// value.
pub fn zero_divisor<'a>(g: &GameState, e: &'a Entry) -> Option<&'a str> {
    let (Op::Set { value: SetValue::Div(_), .. }, Some(v)) = (&e.op, &e.var) else {
        return None;
    };
    (value(g, v) == Fx::ZERO).then_some(v)
}

/// (487) Why a line can't run on its variables' values now, right in type but wrong for the line
/// (`promote GOOD` while GOOD is energy): what the same line with the name typed in is red for.
/// The line fails with it. `None` for a line that can, and for a condition: its clause is false
/// ([`reading_now`]). (616) A `load` line's text that names nothing saved is such a value.
pub fn value_error(r: &Rules, g: &GameState, e: &Entry) -> Option<String> {
    if let Op::Set { value: SetValue::Reading(w), .. } | Op::Lookup { key: ListKey::Reading(w), .. } = &e.op {
        return reading_now(r, g, w)?.err();
    }
    let Cow::Owned(mut now) = named(g, e) else {
        return None;
    };
    if loads_by(e).is_some() {
        return super::nothing_saved(g, &now.op).map(|(what, name)| format!("no {what} named {}", quoted(name)));
    }
    now.depth = 0;
    // 493: without the verb's or command's name before the reason, which the note gives too.
    let own = match &now.op {
        Op::Act { verb, .. } => super::verb_words(*verb),
        Op::Command { command, target, .. } => {
            content().line_command(command, target.as_deref()).map_or(String::new(), |c| c.name.clone())
        }
        _ => String::new(),
    };
    let why = super::check_line(r, g, &now, &super::Block::default()).err()?;
    match why.split_once(": ") {
        Some((lead, reason)) if lead.eq_ignore_ascii_case(&own) => Some(reason.to_string()),
        _ => Some(why),
    }
}
