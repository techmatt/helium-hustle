//! (615) The Text mode's click-to-fix (docs/rules/programs-text-help.md, *Fixes*): for a red line the
//! game knows exactly one replacement for, that replacement; nothing for any other. Three kinds,
//! in order: a word misspelled by one letter, a variable with no `var` line, and an error whose
//! message gives the exact line. (616) And for a line warned that nothing sets a variable to its text, the one
//! text it could hold that is a letter away; (620) for one warned that nothing is saved under its name, the one
//! saved name that is. Display only: no rule reads it, and nothing changes without a
//! click.
//!
//! Whatever the kind, a fix is offered only when the draft, read again with it in, has the line
//! no longer red and no other line newly red ([`Draft::reads`]).

use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet};
use std::ops::Range;

use serde::Serialize;

use super::*;
use crate::modules::programs::variables::{self, count_stem, kind_of, well_formed};
use crate::state::{Slot, VarLife, VarType};

/// What a click does.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum FixKind {
    /// `text` goes in place of the line (a red one, or one warned of).
    Line,
    /// `text`, a `var` line, goes in above text line `at`.
    Var,
}

/// One red line's fix, or (616) a warned one's.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Fix {
    /// The text line it puts right.
    pub line: usize,
    pub kind: FixKind,
    /// The text line replaced, or the one the new line goes above.
    pub at: usize,
    /// The whole line, its indent too.
    pub text: String,
    /// The part of `text` selected after the click, for the player to type over: the 0 of a start
    /// value nothing gives.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub select: Option<(usize, usize)>,
}

/// The fixes of the red lines in `text`, a draft of program `program`, and (616) of the lines whose text
/// nothing sets, (620) or that load by a name nothing is saved under: at most one a line, in order.
pub fn fixes(r: &Rules, g: &GameState, text: &str, program: u32) -> Vec<Fix> {
    let h = drafted(r, g, text, program);
    let read = warned(r, &h, read_text(r, &h, text), Some(program));
    let warns = |l: &TextLine| l.status == "ok" && l.warning.is_some();
    if !read.lines.iter().any(|l| l.status == "red" || warns(l)) {
        return Vec::new();
    }
    let red = read.lines.iter().any(|l| l.status == "red");
    let offered = red.then(|| Offered::of(r, &h, text));
    let texts = read.lines.iter().any(warns).then(|| texts_with(r, &h, &read.entries, Some(program)));
    let (entries, before) = (read.entries, read.lines);
    let d = Draft { r, g, h, program, lines: text.split('\n').collect(), before, read: RefCell::default() };
    let fix = |k: usize| match &d.before[k] {
        l if l.status == "red" => d.fix(k, offered.as_ref()?),
        l if warns(l) && programs::is_load_line(&entries[l.entry?]) => d.saved_as(k),
        l if warns(l) => d.respelled(k, &entries[l.entry?].op, texts.as_ref()?),
        _ => None,
    };
    (0..d.lines.len()).filter_map(fix).collect()
}

/// The draft as it stands.
struct Draft<'a> {
    r: &'a Rules,
    g: &'a GameState,
    /// The game with the draft's own `var` lines ([`drafted`]).
    h: GameState,
    program: u32,
    lines: Vec<&'a str>,
    before: Vec<TextLine>,
    /// What each line's words read as, kept: a long draft is read again for every way tried.
    read: RefCell<BTreeMap<String, LineRead>>,
}

type LineRead = Result<(Op, Option<String>), String>;

/// What the lines that read one way come to: none, one, or several.
enum Found {
    None,
    One(String),
    Several,
}

impl Draft<'_> {
    /// [`parse_line`], each line's words read once.
    fn words(&self, body: &str) -> LineRead {
        if let Some(read) = self.read.borrow().get(body) {
            return read.clone();
        }
        let read = parse_line(body);
        self.read.borrow_mut().insert(body.to_string(), read.clone());
        read
    }

    fn fix(&self, line: usize, offered: &Offered) -> Option<Fix> {
        let raw = self.lines[line];
        let body = raw.trim();
        let indent = &raw[..raw.len() - raw.trim_start().len()];
        let put = |new: String| Fix { line, kind: FixKind::Line, at: line, text: new, select: None };
        // Code in braces has its variables put right, and no other word.
        let braces = body.contains(['{', '}']);
        match self.one(line, indent, misspelled(body, offered, &self.h, braces)) {
            Found::One(new) => return Some(put(new)),
            Found::Several => return None,
            Found::None => {}
        }
        if let Some(fix) = self.missing(line, body) {
            return Some(fix);
        }
        let why = self.before[line].reason.as_deref().filter(|_| !braces)?;
        match self.one(line, indent, spelled_out(body, why)) {
            Found::One(new) => Some(put(new)),
            _ => None,
        }
    }

    /// (616) Line `line`, whose condition `op` compares a variable with a text nothing sets, with the one
    /// text the variable could hold that is a letter away, capitals aside.
    fn respelled(&self, line: usize, op: &Op, texts: &variables::Texts) -> Option<Fix> {
        let (Op::If { when } | Op::ElseIf { when } | Op::While { when }) = op else {
            return None;
        };
        let typed = when.clauses().filter(|c| c.text.is_some());
        let mut wrong = typed.enumerate().filter_map(|(k, c)| Some((k, variables::never_holds(&self.h, texts, c)?)));
        let (k, (name, with)) = wrong.next()?;
        let low = with.to_lowercase();
        // One text written with other capitals elsewhere is one text.
        let close: BTreeMap<String, String> =
            texts.of(&self.h, name).into_iter().map(|t| (t.to_lowercase(), t)).filter(|(t, _)| near(&low, t)).collect();
        let mut close = close.into_values();
        let (Some(right), None) = (close.next(), close.next()) else {
            return None;
        };
        let raw = self.lines[line];
        let indent = &raw[..raw.len() - raw.trim_start().len()];
        // The k-th text of the line stands after its (2k + 1)-th quote.
        let quotes: Vec<(usize, &str)> = raw.trim().match_indices(QUOTES).collect();
        let ((from, open), (to, _)) = (quotes.get(2 * k)?, quotes.get(2 * k + 1)?);
        let new = format!("{}{right}{}", &raw.trim()[..from + open.len()], &raw.trim()[*to..]);
        match self.one(line, indent, vec![new]) {
            Found::One(text) => Some(Fix { line, kind: FixKind::Line, at: line, text, select: None }),
            _ => None,
        }
    }

    /// (620) Line `line`, a `load` by a name nothing is saved under, with the one saved name a letter away,
    /// capitals aside. Two names that differ in capitals alone are two.
    fn saved_as(&self, line: usize) -> Option<Fix> {
        let raw = self.lines[line];
        // The first name in the line, its braces too, that nothing is saved under.
        let wrong = RefCell::new(None);
        with_names(raw, &|verb, name| {
            let op = Op::act(verb, Some(name), None, None);
            if wrong.borrow().is_none() && programs::nothing_saved(&self.h, &op).is_some() {
                *wrong.borrow_mut() = Some((verb, name.to_string()));
            }
            None
        });
        let (verb, name) = wrong.into_inner()?;
        let career = &self.h.career;
        let saved: BTreeSet<&str> = if verb == Verb::LoadTalents {
            career.talents.iter().map(|t| t.name.as_str()).collect()
        } else {
            career.library.iter().map(|l| l.name.as_str()).collect()
        };
        let low = name.to_lowercase();
        let mut close = saved.into_iter().filter(|n| near(&low, &n.to_lowercase()));
        let (Some(right), None) = (close.next(), close.next()) else {
            return None;
        };
        let new = with_names(raw, &|v, n| (v == verb && n == name).then(|| right.to_string()))?;
        let indent = &raw[..raw.len() - raw.trim_start().len()];
        match self.one(line, indent, vec![new.trim().to_string()]) {
            Found::One(text) => Some(Fix { line, kind: FixKind::Line, at: line, text, select: None }),
            _ => None,
        }
    }

    /// The one of `ways` (each the line's words) that reads in place of text line `line`.
    fn one(&self, line: usize, indent: &str, ways: Vec<String>) -> Found {
        let mut found = Found::None;
        for way in ways.into_iter().collect::<BTreeSet<_>>() {
            // As the game writes a line that opens a block: so the click is one step to undo.
            let opens = !way.ends_with(':') && parse_line(&way).is_ok_and(|(op, _)| op.opens_block());
            let new = format!("{indent}{way}{}", if opens { ":" } else { "" });
            let mut with = self.lines.clone();
            with[line] = &new;
            if self.reads(&with, line, None).is_some() {
                match found {
                    Found::None => found = Found::One(new),
                    _ => return Found::Several,
                }
            }
        }
        found
    }

    /// Whether, with the draft as `with`, its line `line` (as numbered before) is no longer red and
    /// no other line is newly red: then the game with `with`'s own `var` lines. `put_in`: where `with` has a
    /// line more, which reads too.
    fn reads(&self, with: &[&str], line: usize, put_in: Option<usize>) -> Option<GameState> {
        let (text, read) = (with.join("\n"), |body: &str| self.words(body));
        let h = drafted_by(self.r, self.g, &text, self.program, &read);
        let after = read_text_by(self.r, &h, &text, &read).lines;
        let now = |k: usize| &after[k + usize::from(put_in.is_some_and(|at| at <= k))];
        let reads = now(line).status != "red"
            && put_in.is_none_or(|at| after[at].status != "red")
            && self.before.iter().enumerate().all(|(k, was)| was.status == "red" || now(k).status != "red");
        reads.then_some(h)
    }

    /// The `var` line that the one variable line `line` lacks needs, at the top of the program.
    fn missing(&self, line: usize, body: &str) -> Option<Fix> {
        if !programs::meta_open(self.g) {
            return None;
        }
        let entry = |body: &str| self.words(body).ok().map(|(op, var)| Entry { var, ..Entry::new(op) });
        let clicked = entry(body)?;
        let unknown = clicked.variables_within().into_iter().filter(|n| !variables::known(&self.h, n));
        let mut unknown = unknown.collect::<BTreeSet<_>>().into_iter();
        let (Some(name), None) = (unknown.next(), unknown.next()) else {
            return None;
        };
        // Every line that names it, those in a `load {...}` line's braces too.
        let within = |e: Entry| {
            let mut out = e.braced();
            out.push(e);
            out
        };
        let named = |e: &Entry| e.variables().contains(&name.as_str());
        let clicked: Vec<Entry> = within(clicked).into_iter().filter(named).collect();
        let bodies = self.lines.iter().map(|l| l.trim()).filter(|l| !l.is_empty() && !l.starts_with('#'));
        let all: Vec<Entry> = bodies.filter_map(entry).flat_map(within).filter(named).collect();
        let (value, typed_over) = self.start(&name, &clicked, &all)?;
        let text = op_text(&Op::Var { name, value, life: VarLife::Run });
        let at = self.top();
        let mut with = self.lines.clone();
        with.insert(at, &text);
        // Another line that wants another type would stay red: which of the two is right isn't known.
        let h = self.reads(&with, line, Some(at))?;
        if all.iter().any(|e| variables::type_error(&h, e).is_some()) {
            return None;
        }
        let select = typed_over.then(|| (text.len() - 1, text.len()));
        Some(Fix { line, kind: FixKind::Var, at, text, select })
    }

    /// The start value of variable `name`, and whether it is a 0 to type over: what the clicked line
    /// (`clicked`) gives it, else the first line of the program (`all`) that gives it a number, a
    /// name or (616) a text; with none, 0 where it stands only for a number.
    fn start(&self, name: &str, clicked: &[Entry], all: &[Entry]) -> Option<(VarValue, bool)> {
        let entries = || clicked.iter().chain(all);
        let given = entries().find_map(|e| match &e.op {
            Op::Set { var, value: SetValue::Number(n) } if var == name => Some(VarValue::Number(*n)),
            Op::Set { var, value: SetValue::Name(id) } if var == name => VarValue::named(kind_of(id)?, id),
            Op::Set { var, value: SetValue::Text(text) } if var == name => Some(VarValue::text(text)),
            _ => None,
        });
        if let Some(v) = given {
            return Some((v, false));
        }
        let uses: Vec<Use> = all.iter().flat_map(|e| self.uses(e, name)).collect();
        if uses.contains(&Use::Resource) {
            // `X = titanium` is the resource only beside a line that says so: alone it may be its amount.
            return entries().find_map(|e| match &e.op {
                Op::Set { var, value: SetValue::Reading(Reading::Amount { resource }) } if var == name => {
                    Some((VarValue::named(VarType::Resource, resource).filter(|_| kind_of(resource).is_some())?, false))
                }
                _ => None,
            });
        }
        (uses.contains(&Use::Number) && !uses.contains(&Use::Name)).then_some((VarValue::Number(Fx::ZERO), true))
    }

    /// What each place line `e` names `name` in says it holds.
    fn uses(&self, e: &Entry, name: &str) -> Vec<Use> {
        let of = |k: Option<VarType>| match k {
            Some(VarType::Number) => Use::Number,
            Some(VarType::Resource) => Use::Resource,
            Some(_) => Use::Name,
            None => Use::Unknown,
        };
        let holds = |other: &str| of(variables::kind(&self.h, other));
        let alone = |w: &Reading| matches!(w, Reading::Variable { name: n } if n == name);
        let mut out: Vec<Use> = Vec::new();
        for (_, slot) in e.uses().into_iter().filter(|(n, _)| *n == name) {
            out.push(match slot {
                Slot::Number => Use::Number,
                Slot::Resource => Use::Resource,
                Slot::Ideology | Slot::Project | Slot::Fund | Slot::Text => Use::Name,
                Slot::Any => continue,
            });
        }
        match &e.op {
            Op::If { when } | Op::ElseIf { when } | Op::While { when } => {
                for c in when.clauses() {
                    if alone(&c.reading) {
                        out.push(match (&c.name, &c.var) {
                            _ if c.text.is_some() => Use::Name,
                            (Some(id), _) => of(kind_of(id)),
                            (None, Some(v)) => holds(v),
                            (None, None) => Use::Number,
                        });
                    } else if let (Reading::Variable { name: left }, true) =
                        (&c.reading, c.var.as_deref() == Some(name))
                    {
                        out.push(holds(left));
                    }
                }
            }
            Op::Set { var, value } if var == name => out.push(match value {
                SetValue::Name(id) => of(kind_of(id)),
                SetValue::Text(_) => Use::Name,
                // The resource, or its amount.
                SetValue::Reading(Reading::Amount { .. }) => Use::Unknown,
                SetValue::Reading(Reading::Variable { name: from }) => holds(from),
                _ => Use::Number,
            }),
            Op::Set { var, value: SetValue::Reading(w) } if alone(w) => out.push(holds(var)),
            Op::Lookup { var, list, .. } if var == name => {
                let entries = self.lines.iter().find_map(|l| match parse_line(l.trim()) {
                    Ok((Op::List { name, entries }, _)) if name == *list => Some(entries),
                    _ => None,
                });
                out.push(of(entries.and_then(|e| e.first().map(VarValue::kind))));
            }
            _ => {}
        }
        out
    }

    /// Where a new `var` line goes: below those at the top (notes may stand among them), else first.
    fn top(&self) -> usize {
        let mut at = 0;
        for (k, raw) in self.lines.iter().enumerate() {
            let body = raw.trim();
            if var_text(body).is_some() {
                at = k + 1;
            } else if !body.is_empty() && !body.starts_with('#') {
                break;
            }
        }
        at
    }
}

/// What a place in a line says the variable there holds.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Use {
    Number,
    Resource,
    /// An ideology, a project or (616) a text.
    Name,
    Unknown,
}

/// What the instruction panel and completion offer now: a misspelled word is matched with nothing else, so
/// nothing the player hasn't met is ever named.
struct Offered {
    /// The small words of its lines.
    words: BTreeSet<String>,
    /// The player's variables, and the draft's lists.
    names: BTreeSet<String>,
    /// The things and readings its lines name ([`keys`]).
    keys: BTreeSet<String>,
}

impl Offered {
    fn of(r: &Rules, g: &GameState, text: &str) -> Offered {
        let mut o = Offered { words: BTreeSet::new(), names: BTreeSet::new(), keys: BTreeSet::new() };
        for i in instructions(r, g, "", 0).iter().flat_map(InstructionGroup::all) {
            o.words(&i.label);
            for line in std::iter::once(&i.text).chain(i.choices.iter().map(|c| &c.text)) {
                o.words(line);
                if let Ok((op, _)) = parse_line(line.trim()) {
                    o.keys.extend(keys(&op));
                }
            }
            if i.label.starts_with("if ") {
                // What the panel lists only where it fits, and what a condition goes on with.
                o.words("else if and or not break");
            }
        }
        if programs::meta_open(g) {
            for (id, _) in VarType::ALL.iter().flat_map(|k| variables::choices(r, g, *k)) {
                o.words(&name_of(&id));
                o.keys.insert(format!("thing {id}"));
            }
        }
        o.names.extend(variables::names(g).cloned());
        o.names.extend(text.split('\n').filter_map(|l| list_name(l.trim())).map(str::to_string));
        o
    }

    /// Adds the small words of `line`, a saved program's name in quotes aside.
    fn words(&mut self, line: &str) {
        let line = line.split('"').step_by(2).collect::<Vec<_>>().join(" ");
        let small = |w: &&str| w.len() > 1 && !w.contains(|c: char| c.is_ascii_uppercase());
        self.words.extend(words_at(&line).into_iter().map(|at| &line[at]).filter(small).map(str::to_string));
    }
}

/// The things and readings a line names, each as one word for [`Offered`]; a variable's name is none.
fn keys(op: &Op) -> Vec<String> {
    let thing = |id: &str| (!variables::is_name(id)).then(|| format!("thing {id}"));
    let reading = |w: &Reading| w.variable().is_none().then(|| format!("reading {}", reading_text(w)));
    let held = |v: &VarValue| match v {
        VarValue::Named(n) => thing(n.id()),
        VarValue::Number(_) | VarValue::Text { .. } => None,
    };
    match op {
        Op::If { when } | Op::ElseIf { when } | Op::While { when } => {
            when.clauses().flat_map(|c| [reading(&c.reading), c.name.as_deref().and_then(thing)]).flatten().collect()
        }
        // On a variable (`promote GOOD`): its words are offered ones already, and it names nothing else.
        Op::Command { target: Some(t), .. } if variables::is_name(t) => Vec::new(),
        Op::Command { command, target, .. } => vec![format!("command {command} {}", target.as_deref().unwrap_or(""))],
        Op::Build { building, .. } => vec![format!("build {building}")],
        // A saved program's name is the player's own.
        Op::Act { verb: Verb::LoadProgram | Verb::LoadInline | Verb::LoadTalents, .. } => Vec::new(),
        Op::Act { verb, target: Some(t), .. } => crate::state::target_names(t)
            .filter(|t| !variables::is_name(t))
            .map(|t| format!("{} {t}", programs::verb_words(*verb)))
            .collect(),
        Op::Set { value: SetValue::Name(id), .. } => thing(id).into_iter().collect(),
        // The resource itself, for a variable that holds one, is met where its amount reads.
        Op::Set { value: SetValue::Reading(w), .. } | Op::Lookup { key: ListKey::Reading(w), .. } => {
            reading(w).into_iter().collect()
        }
        Op::Var { value, .. } => held(value).into_iter().collect(),
        Op::List { entries, .. } => entries.iter().filter_map(held).collect(),
        _ => Vec::new(),
    }
}

/// The words of `line`, each its bytes: letters, digits, `_`, and a `-` inside a name (`helium-3`).
fn words_at(line: &str) -> Vec<Range<usize>> {
    let mut out: Vec<Range<usize>> = Vec::new();
    let word = |c: char| c.is_alphanumeric() || c == '_';
    let mut open = false;
    for (i, c) in line.char_indices() {
        let end = i + c.len_utf8();
        // A name in capitals ends at a minus sign (`X-1`).
        let joins = c == '-'
            && open
            && line[end..].starts_with(word)
            && out.last().is_some_and(|w| line[w.clone()].contains(|c: char| c.is_lowercase()));
        if word(c) || joins {
            match out.last_mut().filter(|_| open) {
                Some(w) => w.end = end,
                None => out.push(i..end),
            }
            open = true;
        } else {
            open = false;
        }
    }
    out
}

/// Whether `a` is `b` but for one letter wrong, missing or extra, or two neighbors swapped. A digit
/// is no letter: `STAGE_2` is no misspelled `STAGE_1`.
fn near(a: &str, b: &str) -> bool {
    let (mut a, mut b): (Vec<char>, Vec<char>) = (a.chars().collect(), b.chars().collect());
    if a.len() > b.len() {
        std::mem::swap(&mut a, &mut b);
    }
    let letter = |c: &char| !c.is_ascii_digit();
    let Some(at) = (0..b.len()).find(|&i| a.get(i) != Some(&b[i])) else {
        return false;
    };
    if a.len() + 1 == b.len() {
        return letter(&b[at]) && a[at..] == b[at + 1..];
    }
    if a.len() != b.len() || !letter(&a[at]) || !letter(&b[at]) {
        return false;
    }
    let swapped = at + 1 < a.len() && a[at] == b[at + 1] && a[at + 1] == b[at] && a[at + 2..] == b[at + 2..];
    a[at + 1..] == b[at + 1..] || swapped
}

/// `body` with one of its words, misspelled, as an offered one, wherever the line has it: every way whose
/// words read alone and name only what is offered. A word in capitals may be a variable's, a list's or the
/// game's (`IF CREDTS < 5`), any other the game's; in braces (`names`) only a variable's is put right.
fn misspelled(body: &str, offered: &Offered, g: &GameState, names: bool) -> Vec<String> {
    let mut out: Vec<(Op, Option<String>, String)> = Vec::new();
    // A saved program's name is not the game's to spell.
    let quoted = |at: &Range<usize>| body[..at.start].matches(QUOTES).count() % 2 == 1;
    // `BATCHx`: the name, and its count's sign.
    let stem = |at: Range<usize>| at.start..at.start + count_stem(&body[at]).len();
    let words: Vec<Range<usize>> = words_at(body).into_iter().filter(|at| !quoted(at)).map(stem).collect();
    for (k, at) in words.iter().enumerate() {
        let word = &body[at.clone()];
        let caps = well_formed(word);
        // What declares a variable names it, whatever others are called; a variable there is no slip.
        if caps && (var_text(body).is_some() || variables::known(g, word)) || names && !caps {
            continue;
        }
        let small = word.to_lowercase();
        // A slip made more than once is put right everywhere, by its first; a word the game has may be meant elsewhere.
        let slip = !offered.words.contains(&small);
        if slip && words[..k].iter().any(|w| body[w.clone()] == *word) {
            continue;
        }
        let named = offered.names.iter().filter(|w| caps && near(word, w));
        let game = offered.words.iter().filter(|w| !names && near(&small, w));
        for right in named.chain(game) {
            let mut new = String::new();
            let mut from = 0;
            for w in words.iter().filter(|w| *w == at || slip && body[(*w).clone()] == *word) {
                new += &body[from..w.start];
                new += right;
                from = w.end;
            }
            new += &body[from..];
            let Ok((op, var)) = parse_line(&new) else { continue };
            if !keys(&op).iter().all(|k| offered.keys.contains(k)) {
                continue;
            }
            // Two spellings of one line (`fund humanist`, `fund humanists`) are one match, as the game writes it.
            match out.iter_mut().find(|(o, v, _)| *o == op && *v == var) {
                Some((_, _, was)) => {
                    if norm(&new).trim_end_matches(':') == norm(&op_text(&op)).trim_end_matches(':') {
                        *was = new;
                    }
                }
                None => out.push((op, var, new)),
            }
        }
    }
    out.into_iter().map(|(_, _, new)| new).collect()
}

/// The lines that an error's own words, `why`, give in place of `body` (tests hold each form to its message). One
/// that names no exact line, or two of them, gives none that reads.
fn spelled_out(body: &str, why: &str) -> Vec<String> {
    let words = words_at(body);
    let swap = |at: &Range<usize>, new: &str| format!("{}{new}{}", &body[..at.start], &body[at.end..]);
    let is = |at: &Range<usize>, w: &str| body[at.clone()].eq_ignore_ascii_case(w);
    // `no SET: write X = 1`.
    if let Some(line) = why.strip_prefix("no SET: write ") {
        return vec![line.to_string()];
    }
    // `load pads 100`: the reserve, whose line has its repeat count in front still.
    if let Some(rest) = why.strip_prefix("a number to keep in reserve goes after above: ") {
        let line = rest.split("; ").next().unwrap_or(rest);
        // As typed, a variable's name or a number (617).
        let count = words.iter().find(|at| is(at, "load")).map_or("", |at| &body[..at.start]);
        return vec![format!("{count}{line}")];
    }
    // `idle 3`.
    if let Some(line) = why.strip_prefix("a repeat count goes first: ") {
        return vec![line.to_string()];
    }
    // `"reserve": a variable's name is in capitals (RESERVE)`.
    if let Some((quoted, upper)) = why.split_once("name is in capitals (") {
        let (small, upper) = (quoted.split('"').nth(1).unwrap_or(""), upper.trim_end_matches(')'));
        return words.iter().find(|at| body[(*at).clone()] == *small).map(|at| swap(at, upper)).into_iter().collect();
    }
    // `var LIST = [a, b]`.
    if why.starts_with("a list takes no var: ") {
        return var_text(body).map(str::to_string).into_iter().collect();
    }
    // `fund humanists up to 2`, `fund AXIS 5 up to 2`.
    if why.contains("funded up to a rank: ") {
        let to = words.windows(2).rfind(|w| is(&w[0], "up") && is(&w[1], "to"));
        return to.map(|w| swap(&w[1], "to rank")).into_iter().collect();
    }
    // `if land < 5`.
    if why == "land reads as free land" {
        return words.iter().filter(|at| is(at, "land")).map(|at| swap(at, "free land")).collect();
    }
    // `<name> [not] complete` or `researched`, the other's word or `not` in the wrong place: the clause
    // that says so. One with a comparison isn't the same words over.
    let given = why.split_once("write ").or_else(|| why.split_once("not goes after the name: "));
    let Some((_, form)) = given.filter(|(_, f)| f.ends_with(" complete") || f.ends_with(" researched")) else {
        return Vec::new();
    };
    let ends = |at: &&Range<usize>| ["if", "while", "and", "or"].iter().any(|w| is(at, w));
    let cuts: Vec<&Range<usize>> = words.iter().filter(ends).collect();
    let mut out = Vec::new();
    for (k, cut) in cuts.iter().enumerate() {
        let to = cuts.get(k + 1).map_or(body.trim_end_matches(':').len(), |next| next.start);
        let clause = &body[cut.end..to];
        if clause.contains(['<', '>', '=', '≤', '≥']) {
            continue;
        }
        let lead = clause.len() - clause.trim_start().len();
        out.push(swap(&(cut.end + lead..cut.end + clause.trim_end().len().max(lead)), form));
    }
    out
}
