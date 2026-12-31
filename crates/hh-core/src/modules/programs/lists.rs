//! (496) A program's lists (docs/rules/programs-lists.md): `NAME = [a, b, c]`, a free line that
//! belongs to the program it is written in, and `X = NAME[key]`, the only line that reads one. The
//! entries are looked up in the program's own lines as the lookup runs: nothing else holds them.
//! And (524) which of a program's `var` lines first declares each name.

use std::borrow::Cow;
use std::collections::BTreeMap;

use super::*;
use crate::program_text::{entry_text, given_text, list_name, number, parse_line};
use crate::state::{ListKey, VarType, VarValue};

/// The first line that writes a name's list.
struct Def {
    line: usize,
    /// The entries' type; `None` while the line has an error (it is kept as text).
    kind: Option<VarType>,
}

/// The lists `entries` define and (524) the variables they declare (the line of each), by name: what
/// a line's place in its program is checked against ([`check_line`] sees the line alone).
pub struct Lists(BTreeMap<String, Def>, BTreeMap<String, usize>);

impl Lists {
    pub fn of(entries: &[Entry]) -> Lists {
        let mut out: BTreeMap<String, Def> = BTreeMap::new();
        for (line, e) in entries.iter().enumerate() {
            let (name, kind) = match &e.op {
                Op::List { name, entries } => (name.as_str(), entries.first().map(VarValue::kind)),
                Op::Unparsed { text } => match list_name(text) {
                    Some(name) => (name, None),
                    None => continue,
                },
                _ => continue,
            };
            // The first line that reads stands; one in error only while no line reads.
            if out.get(name).is_none_or(|d| d.kind.is_none() && kind.is_some()) {
                out.insert(name.to_string(), Def { line, kind });
            }
        }
        Lists(out, variables::var_lines(entries).into_iter().map(|v| (v.name, v.line)).collect())
    }

    /// The names of the lists that read, with their entries' type.
    pub fn named(&self) -> impl Iterator<Item = (&str, VarType)> {
        self.0.iter().filter_map(|(n, d)| Some((n.as_str(), d.kind?)))
    }

    /// The first of `entries` that [`Lists::form_error`] refuses, and why (a sim's program files).
    pub fn first_error(&self, entries: &[Entry]) -> Option<(usize, String)> {
        entries.iter().enumerate().find_map(|(i, e)| Some((i, self.form_error(i, e)?)))
    }

    /// Why line `line`, `e`, can't stand in the program for its lists, whatever the variables: a
    /// name defined twice (the later line), a list the program doesn't write, a list's name where
    /// a variable's goes, (524) a variable declared twice (the later line).
    pub fn form_error(&self, line: usize, e: &Entry) -> Option<String> {
        match &e.op {
            Op::Var { name, .. } => {
                let first = self.1.get(name).filter(|l| **l < line)?;
                Some(format!("this program already declares {name}, on line {}", first + 1))
            }
            Op::List { name, .. } => {
                let first = self.0.get(name).filter(|d| d.kind.is_some() && d.line != line)?;
                Some(format!("this program already has a list {name}, on line {}", first.line + 1))
            }
            _ => {
                if let Some(n) = e.variables().into_iter().find(|n| self.0.get(*n).is_some_and(|d| d.kind.is_some())) {
                    // 560: an order of goods is what a player may try a list for.
                    if matches!(e.op, Op::Act { verb: Verb::Prioritize, .. }) {
                        return Some(format!("{n} is a list: {}", crate::program_text::WRITE_GOODS));
                    }
                    return Some(format!("{n} is a list: only a line VARIABLE = {n}[key] reads one"));
                }
                // 503: in a `load {...}` line's braces too.
                let braced = e.braced();
                let inner = braced.iter().enumerate().find_map(|(k, x)| Some((k, self.form_error(line, x)?)));
                if let Some((k, why)) = inner {
                    return Some(crate::program_text::in_braces(k, braced.len(), &why));
                }
                let Op::Lookup { list, .. } = &e.op else {
                    return None;
                };
                match self.0.get(list) {
                    None => Some(format!(
                        "no list {list} in this program: write {list} = [...] here (a program sees only its own lists)"
                    )),
                    Some(Def { line, kind: None }) => {
                        Some(format!("the list {list} on line {} doesn't read: fix that line first", line + 1))
                    }
                    Some(_) => None,
                }
            }
        }
    }

    /// [`Lists::form_error`], and a lookup whose variable's type isn't its list's.
    pub fn error(&self, g: &GameState, line: usize, e: &Entry) -> Option<String> {
        if let Op::Lookup { list, .. } = &e.op {
            if self.0.get(list).is_none_or(|d| d.kind.is_none()) && variables::known(g, list) {
                return Some(format!("{list} is a variable, not a list"));
            }
        }
        if let Some(why) = self.form_error(line, e) {
            return Some(why);
        }
        let Op::Lookup { var, list, .. } = &e.op else {
            return None;
        };
        let (have, want) = (variables::kind(g, var)?, self.0.get(list)?.kind?);
        (have != want).then(|| format!("{var} is {}, and the entries of {list} are {}", have.a(), plural(want)))
    }
}

/// A type's things, several of them.
fn plural(k: VarType) -> &'static str {
    match k {
        VarType::Number => "numbers",
        VarType::Ideology => "ideologies",
        VarType::Resource => "resources",
        VarType::Project => "projects",
        VarType::Text => "texts",
    }
}

/// An entry as text: its number, its thing's name, or (616) its text in quotes.
pub(crate) fn shown(v: &VarValue) -> String {
    match v {
        VarValue::Number(n) => number(*n),
        VarValue::Named(n) => variables::thing_name(n.id()),
        VarValue::Text { text } => crate::state::quoted(text),
    }
}

/// Why a `NAME = [...]` line can't stand anywhere: its name, no entries, an entry no variable
/// could hold, or entries of two types (naming the odd one: of the type fewer entries have).
pub(super) fn check_list(r: &Rules, name: &str, entries: &[VarValue]) -> Result<(), String> {
    variables::name_allowed(r, name, "list")?;
    let first = entries.first().ok_or_else(|| format!("{name} needs at least one entry"))?;
    for v in entries {
        if let VarValue::Named(n) = v {
            if variables::kind_of(n.id()) != Some(v.kind()) {
                return Err(format!("a list can't hold {}", shown(v)));
            }
        }
        variables::value_ok(r, v)?;
    }
    let count = |k: VarType| entries.iter().filter(|v| v.kind() == k).count();
    // The type most entries have, the first entry's on a tie.
    let main = entries.iter().fold(first, |m, v| if count(v.kind()) > count(m.kind()) { v } else { m });
    match entries.iter().find(|v| v.kind() != main.kind()) {
        Some(odd) => Err(format!(
            "{} is {}, and {} is {}: a list's entries are all of one type",
            shown(odd),
            odd.kind().a(),
            shown(main),
            main.kind().a()
        )),
        None => Ok(()),
    }
}

/// `entries` with each line its program's lists refuse ([`Lists::error`]) kept as text, red with
/// that reason, as the text form keeps one: an edit that takes a list away (Blocks' ×) leaves the
/// lines that read it in place, for the player to mend. One already kept so is read again first: the
/// edit may have taken away what was wrong with it (the other list of its name).
pub fn settled<'a>(r: &Rules, g: &GameState, entries: &'a [Entry]) -> Cow<'a, [Entry]> {
    let mut out = Cow::Borrowed(entries);
    for ((i, e), block) in entries.iter().enumerate().zip(blocks(entries)) {
        if let Some(now) = read_again(r, g, e, &block) {
            out.to_mut()[i] = now;
        }
    }
    let lists = Lists::of(&out);
    let bad: Vec<usize> = (0..out.len()).filter(|&i| lists.error(g, i, &out[i]).is_some()).collect();
    for i in bad {
        let was = &entries[i];
        out.to_mut()[i] = match was.op {
            Op::Unparsed { .. } => was.clone(),
            _ => Entry { gap: was.gap, ..Entry::at(Op::Unparsed { text: entry_text(was) }, was.depth) },
        };
    }
    out
}

/// A list's line, or one that reads a list, kept as text and reading now but for its program's lists.
fn read_again(r: &Rules, g: &GameState, e: &Entry, block: &Block) -> Option<Entry> {
    let Op::Unparsed { text } = &e.op else {
        return None;
    };
    // Kept words with an indent stand too deep: their reason is no list's.
    if text.starts_with(' ') || !text.contains('[') {
        return None;
    }
    let (op, var) = parse_line(text).ok()?;
    let now = Entry { gap: e.gap, var, ..Entry::at(op, e.depth) };
    let of_lists = matches!(now.op, Op::List { .. } | Op::Lookup { .. }) && variables::unknown(g, &now).is_none();
    (of_lists && variables::type_error(g, &now).is_none() && check_line(r, g, &now, block).is_ok()).then_some(now)
}

/// The list error of a line's text at `line`, if it reads but for its program's lists.
pub fn text_error(g: &GameState, lists: &Lists, line: usize, text: &str) -> Option<String> {
    let (op, var) = parse_line(text.trim()).ok()?;
    lists.error(g, line, &Entry { var, ..Entry::new(op) })
}

/// `X = LIST[key]` on program `i`: the variable takes the entry the key counts to, from 1, the key
/// rounded down. No such entry, or a key that reads nothing now, leaves it as it was: failed.
pub(super) fn lookup(
    r: &Rules,
    g: &mut GameState,
    i: usize,
    (var, list, key): (&str, &str, &ListKey),
    why: &mut Option<Said>,
) -> LineOutcome {
    let given = match key {
        ListKey::Number(n) => *n,
        ListKey::Reading(w) => match reading(r, g, w) {
            Some(v) => v,
            None => return failed(why, no_value(given_text(w))),
        },
    };
    let at = given.floor_int();
    let entries = g.run.programs[i].entries.iter().find_map(|e| match &e.op {
        Op::List { name, entries } if name == list => Some(entries),
        _ => None,
    });
    // `check_entries` holds a lookup to a list its program has.
    let Some(entries) = entries else {
        return failed(why, say("line.no_list", [("list", text(list))]));
    };
    let entry = at.checked_sub(1).and_then(|k| usize::try_from(k).ok()).and_then(|k| entries.get(k));
    let Some(value) = entry.cloned() else {
        // As a list's hover counts them: no "1 entries".
        let n = ("n", text(if entries.len() == 1 { "1 entry".into() } else { format!("{} entries", entries.len()) }));
        let (list, at_n) = (("list", text(list)), ("at", whole(at)));
        let named = |w| ("key", text(given_text(w)));
        return failed(
            why,
            match key {
                ListKey::Number(_) => say("line.list_ends", [list, n, at_n]),
                ListKey::Reading(w) if given == Fx::from_int(at) => {
                    say("line.list_ends_key", [list, n, at_n, named(w)])
                }
                ListKey::Reading(w) => say("line.list_ends_round", [list, n, at_n, named(w)]),
            },
        );
    };
    variables::put(r, g, var, value);
    LineOutcome::Ran
}
