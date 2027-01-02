//! A program as text, the text editor's form and its copy/paste import and
//! export (docs/rules/programs-text.md): one line a program line,
//! the words the block editor shows, an indented line in the body of the `if`, `else if`,
//! `else`, `while` or `until done` above (311: two spaces a level, blocks nest), `#` a note line. A line that
//! opens a block ends in a colon (492: always written, read with or without it). Reading is case-insensitive with flexible spacing,
//! and takes the shorter forms listed there; writing gives one canonical form, so
//! text read from `to_text` reads back to the same lines.

use std::cell::OnceCell;
use std::ops::Range;
use std::rc::Rc;

use serde::Serialize;

use crate::content::content;
use crate::fx::Fx;
use crate::modules::programs;
use crate::rules::Rules;
use crate::state::{
    quoted, same_lines, Amount, Clause, Cmp, Condition, Entry, GameState, Join, Joined, ListKey, Op, Reading, SetValue,
    Share, ShareAmount, Tab, UpTo, VarValue, Verb, FUND, THIS_TAB,
};
use crate::view::LineSays;

mod complete;
mod fix;
mod instructions;
mod names;
mod numerals;
mod saved_names;
mod write;
pub use complete::{complete, complete_draft, Completion};
pub use fix::{fixes, Fix, FixKind};
pub use instructions::{instructions, Instruction, InstructionChoice, InstructionGroup};
use names::*;
pub(crate) use names::{list_name, list_pieces, var_parts, var_text, QUOTES, TEXT_BESIDE};
pub(crate) use numerals::{bad_count, is_short, SHORT_PERCENT};
pub use numerals::{number, numeral, whole_number, written, written_count};
pub(crate) use saved_names::{rename_lines, with_names};
pub use write::*;

/// (328) A variable's stand-in while a line naming some is read: the k-th name
/// marked reads as this number plus k, then goes back to its name ([`parse_line`]). (487) It
/// passes where a number goes and as the name of any ideology, resource or project. (663) None is a
/// number that is written short.
const MARK: u32 = 4_000_000_001;

/// Every "Pick one" row's parts: (id, name).
pub(crate) fn parts() -> impl Iterator<Item = (&'static String, &'static String)> {
    content().earth_tech.iter().flat_map(|t| t.parts.iter().flatten()).map(|p| (&p.id, &p.name))
}

/// (664) The pick of Chorus Tech's `words` name, as a `pick` line's target: its name or id, then the
/// track where it takes one (`leap ahead fringe`, a comma between allowed).
fn chorus_pick(words: &str) -> Result<Option<String>, String> {
    let all: Vec<&str> = words.split([' ', ',']).filter(|w| !w.is_empty()).collect();
    for n in (1..=all.len()).rev() {
        let Some(id) = lookup(content().chorus_tech.iter().map(|p| (&p.id, &p.name)), &all[..n].join(" ")) else {
            continue;
        };
        let (rest, name) = (all[n..].join(" "), all[..n].join(" "));
        let takes = content().chorus_pick(&id).is_some_and(|p| p.takes_track());
        if !takes && rest.is_empty() {
            return Ok(Some(id));
        }
        if !takes {
            return Err(format!("nothing goes after pick {name}"));
        }
        if rest.is_empty() {
            return Err(format!("pick {name} <track>"));
        }
        let track = lookup(content().earth_tech_tracks.iter().map(|x| (&x.id, &x.name)), &rest);
        let track = track.ok_or_else(|| format!("no Earth Tech track {rest:?}"))?;
        return Ok(Some(crate::modules::chorus::line_target(&id, Some(&track))));
    }
    Ok(None)
}

/// "1st", "2nd", "11th".
pub(crate) fn ordinal(n: u32) -> String {
    let end = match (n % 10, n % 100) {
        (_, 11..=13) => "th",
        (1, _) => "st",
        (2, _) => "nd",
        (3, _) => "rd",
        _ => "th",
    };
    format!("{n}{end}")
}

/// (311) Reading indents as depths: a tab counts two spaces; a line indented more than
/// the one above is one level deeper, one back at a width seen above is at that level,
/// and one between two levels is at the deeper of them.
#[derive(Default)]
pub struct Levels {
    /// The indent widths of the open levels, depth 1 first.
    widths: Vec<usize>,
}

impl Levels {
    /// The depth `raw`'s indent writes, after the lines read before it.
    pub fn depth(&mut self, raw: &str) -> usize {
        let width = width(raw);
        if width == 0 {
            self.widths.clear();
            return 0;
        }
        match self.widths.iter().position(|&w| w >= width) {
            Some(k) => {
                self.widths.truncate(k + 1);
                self.widths[k] = width;
                k + 1
            }
            None => {
                self.widths.push(width);
                self.widths.len()
            }
        }
    }
}

/// Lowercase, one space between words.
pub(crate) fn norm(s: &str) -> String {
    // A typed `-` matches a name's minus sign ("Fund −10%", 293's `pick`).
    s.replace('\u{2212}', "-").split_whitespace().collect::<Vec<_>>().join(" ").to_lowercase()
}

/// The id a name means among `rows` (id, display name): the display name or
/// the id itself, case-insensitive.
fn lookup<'a>(rows: impl Iterator<Item = (&'a String, &'a String)>, words: &str) -> Option<String> {
    let w = norm(words);
    if w.is_empty() {
        return None;
    }
    rows.into_iter().find(|(id, name)| norm(name) == w || id.to_lowercase() == w).map(|(id, _)| id.clone())
}

/// The command (and its target, 351) a line's words name: a command's name or id
/// (`sell cloud compute`), for a parameterized command (Buy, Promote) one target's row by
/// name or id (`buy ice`, `promote helium-3`, `promote_he3`) or the group's name then the
/// target resource's (`promote he3`, `buy energy`); (393) for a pad command its name
/// or its id, then a good or `all` (`load pads helium-3`).
/// `Err` for a group named with no target or a pad command with no such good;
/// `Ok(None)` for a group and a target it doesn't take (`buy land` is a verb line; the
/// parser's last word on it is [`group_error`]).
fn command(words: &str) -> Result<Option<(String, Option<String>)>, String> {
    let c = content();
    let w = norm(words);
    if let Some(id) = lookup(c.commands.iter().map(|x| (&x.id, &x.name)), &w) {
        return Ok(Some(match crate::content::line_form(&id) {
            Some((g, t)) => (g.to_string(), Some(t.to_string())),
            None => (id, None),
        }));
    }
    // 393: a pad command, its good after it (`load pads helium-3`; `all` or none: every
    // pad); `launch` alone is short for Launch Pads.
    if w == "launch" {
        if let Some(x) = c.pad_command(true) {
            return Ok(Some((x.id.clone(), None)));
        }
    }
    for x in c.commands.iter().filter(|x| x.pads()) {
        for name in [norm(&x.name), x.id.to_lowercase()] {
            if let Some(rest) = w.strip_prefix(&format!("{name} ")) {
                return good(rest).map(|g| Some((x.id.clone(), g)));
            }
        }
    }
    for g in &c.command_groups {
        let (name, id) = (norm(&g.name), g.id.to_lowercase());
        if w == name || w == id {
            return Err(format!("{} names its {}: {} <{}>", g.name, g.slot, name, target_names(&g.id).join(" | ")));
        }
        let Some(rest) = w.strip_prefix(&format!("{name} ")).or_else(|| w.strip_prefix(&format!("{id} "))) else {
            continue;
        };
        let rows = || c.commands.iter().filter(|x| x.group.as_deref() == Some(g.id.as_str()));
        let targets: Vec<&String> = rows().filter_map(|x| x.target.as_ref()).collect();
        let named = || lookup(c.resources.iter().filter(|r| targets.contains(&&r.id)).map(|r| (&r.id, &r.name)), rest);
        // 487: or a variable.
        if let Some(t) = mark_word(rest).or_else(named) {
            return Ok(Some((g.id.clone(), Some(t))));
        }
    }
    Ok(None)
}

/// (351) Why a line starting with a parameterized command's name doesn't read: the target
/// it names isn't one of its own (`promote ice`). `None` for any other line.
fn group_error(w: &[&str]) -> Option<String> {
    let c = content();
    let words = norm(&w.join(" "));
    c.command_groups.iter().find_map(|g| {
        let rest = words.strip_prefix(&format!("{} ", norm(&g.name)))?;
        Some(format!("{} can't target {rest:?}: {}", g.name, target_names(&g.id).join(", ")))
    })
}

/// (351) A group's targets as a line names them, lowercase: each row's name past the
/// group's (`ice`, `energy`).
fn target_names(group: &str) -> Vec<String> {
    let c = content();
    let head = c.command_group(group).map_or(String::new(), |g| format!("{} ", norm(&g.name)));
    c.commands
        .iter()
        .filter(|x| x.group.as_deref() == Some(group))
        .map(|x| {
            let n = norm(&x.name);
            n.strip_prefix(&head).map_or(n.clone(), str::to_string)
        })
        .collect()
}

/// A command line's command as text: its row's name, lowercase (351: a grouped command's
/// target's row, `buy ice`; 393: a pad command's with its good, `load pads helium-3`).
fn command_name(command: &str, target: Option<&str>) -> String {
    match content().line_command(command, target) {
        // 393: a pad command's good after its name; none named, every pad.
        Some(x) if x.pads() => match target {
            Some(t) => format!("{} {}", x.name.to_lowercase(), name_of(t)),
            None => x.name.to_lowercase(),
        },
        Some(x) => x.name.to_lowercase(),
        None => match target {
            Some(t) => format!("{} {}", name_of(command), name_of(t)),
            None => name_of(command),
        },
    }
}

fn building(words: &str) -> Result<String, String> {
    lookup(content().buildings.iter().map(|x| (&x.id, &x.name)), words)
        .ok_or_else(|| format!("no building {:?}", words.trim()))
}

fn resource(words: &str) -> Result<String, String> {
    resource_named(words).ok_or_else(|| format!("no reading or resource {:?}", words.trim()))
}

/// The resource a name or id means, or (487) the variable a mark stands for.
fn resource_named(words: &str) -> Option<String> {
    mark_word(words).or_else(|| lookup(content().resources.iter().map(|x| (&x.id, &x.name)), words))
}

/// (487) The ideology a name means (`humanist`, or `humanists` as a Fund line writes it).
fn axis_named(words: &str) -> Option<String> {
    let w = norm(words);
    crate::content::AXES.iter().find(|x| **x == w || w.strip_suffix('s') == Some(**x)).map(|x| x.to_string())
}

/// (487) The ideology, project or resource `words` name, its id: what a variable may hold.
pub fn thing_named(words: &str) -> Option<String> {
    axis_named(words).or_else(|| project(words)).or_else(|| resource_named(words))
}

/// (569) A `set pads` line's two forms, the reason one written another way is red.
pub(crate) const SET_PADS: &str = "write set pads <good> N, or set pads all N";

/// A good of a pad line (`all`: none named).
fn good(words: &str) -> Result<Option<String>, String> {
    if ALL_WORDS.contains(&norm(words).as_str()) || words.trim().is_empty() {
        return Ok(None);
    }
    resource_named(words).map(Some).ok_or_else(|| format!("no good {:?}", words.trim()))
}

/// A percent written out, whole, its `%` taken off.
fn percent(s: &str) -> Result<u32, String> {
    if is_short(s) {
        return Err(SHORT_PERCENT.to_string());
    }
    whole_number(s)
}

/// A command line's leading repeat count, `Nx` (or `N×`, `N*`, `N x`), and
/// the words after it; `None` when the line doesn't start with one.
fn lead_count<'a, 'b>(w: &'a [&'b str]) -> Option<(u32, &'a [&'b str])> {
    let first = w.first()?;
    if let Some(n) = first.strip_suffix(['x', '×', '*']).and_then(|n| whole_number(n).ok()) {
        return Some((n, &w[1..]));
    }
    match w {
        [n, "x" | "×" | "*", rest @ ..] => whole_number(n).ok().map(|n| (n, rest)),
        _ => None,
    }
}

/// A count typed after its command (`idle 3`), which goes first: the command (and target) as
/// text, for the hint.
fn trailing_count(w: &[&str]) -> Option<String> {
    let (last, rest) = w.split_last()?;
    let last = last.trim_start_matches('(').trim_end_matches(')');
    let bare = last.strip_prefix(['x', '×', '*']).unwrap_or(last);
    if whole_number(bare).is_err() {
        return None;
    }
    let mut rest = rest.to_vec();
    if matches!(rest.last(), Some(&("x" | "×" | "*"))) {
        rest.pop();
    }
    let (c, target) = command(&rest.join(" ")).ok().flatten()?;
    Some(command_name(&c, target.as_deref()))
}

/// (561) The pad command `w` (its repeat count aside) names and its words after: `true` for Launch
/// Pads.
fn pad_words<'a, 'b>(w: &'a [&'b str]) -> Option<(bool, &'a [&'b str])> {
    let w = lead_count(w).map_or(w, |(_, rest)| rest);
    [false, true].into_iter().find_map(|launch| {
        let x = content().pad_command(launch)?;
        let name = norm(&x.name);
        let at = [name.as_str(), x.id.as_str()]
            .iter()
            .map(|n| n.split(' ').count())
            .find(|n| w.get(..*n).is_some_and(|head| head.join(" ") == name || head.join(" ") == x.id))?;
        Some((launch, &w[at..]))
    })
}

/// (663) Why a `load pads` line with a number at its end, or the words `above <N | N%>` before one,
/// doesn't read: what is kept of a good is a `reserve` line's.
fn load_keeps_none(w: &[&str]) -> Result<(), String> {
    let Some((false, rest)) = pad_words(w) else { return Ok(()) };
    let above = rest.iter().position(|x| *x == "above");
    let (head, last) = match (above, rest) {
        (Some(at), _) => (&rest[..at], rest[at + 1..].concat()),
        (None, [head @ .., n, "%"]) => (head, format!("{n}%")),
        (None, [head @ .., n]) => (head, n.to_string()),
        (None, []) => return Ok(()),
    };
    let n = last.strip_suffix('%').unwrap_or(&last);
    let counts = whole_number(n).is_ok();
    // A variable's mark alone is the good it holds.
    let named = head.is_empty() && mark_word(&last).is_some();
    if above.is_none() && (!counts || named) {
        return Ok(());
    }
    let good = match good(&head.join(" ")) {
        Ok(g) => g,
        Err(_) if above.is_none() => return Ok(()),
        Err(why) => return Err(why),
    };
    let what = good.as_deref().map_or("<resource>".to_string(), name_of);
    let keep = format!("reserve {what} {}", if counts { last.as_str() } else { "<N | N%>" });
    if above.is_some() {
        return Err(format!(
            "write {keep} on its own line instead, which holds for projects too: load pads takes no above"
        ));
    }
    let repeat = if n == last && lead_count(w).is_none() {
        let line = command_name(&content().pad_command(false).expect("just read").id, good.as_deref());
        format!("; a repeat count goes first: {n}x {line}")
    } else {
        String::new()
    };
    Err(format!("a number to keep in reserve goes on its own line: {keep}{repeat}"))
}

/// (509) The words for "as many as there are": `all` for what the player has and could count,
/// `max` for the highest setting the game allows. A line is written with its one right word
/// (`op_text`) and reads with either.
const ALL_WORDS: [&str; 2] = ["all", "max"];

/// Splits a trailing amount (`N`, `all` or `max`) off `words`.
fn tail_amount(words: &[&str]) -> (Vec<String>, Option<Amount>) {
    match words.split_last() {
        Some((last, rest)) if ALL_WORDS.contains(last) => {
            (rest.iter().map(|s| s.to_string()).collect(), Some(Amount::All))
        }
        Some((last, rest)) => match whole_number(last) {
            Ok(n) => (rest.iter().map(|s| s.to_string()).collect(), Some(Amount::N(n))),
            Err(_) => (words.iter().map(|s| s.to_string()).collect(), None),
        },
        None => (Vec::new(), None),
    }
}

/// A program tab as the whole of `words` ([`tab_words`]).
fn only_tab(words: &[&str]) -> Result<Tab, String> {
    match tab_words(words)? {
        (t, used) if used == words.len() => Ok(t),
        _ => Err("words after the program tab".to_string()),
    }
}

/// A program tab as written: `b` or `tab b` (its letter, any
/// case), or by 1-based number: `2`, `p2`; (442) `this`, the tab the line runs in.
fn tab_words(words: &[&str]) -> Result<(Tab, usize), String> {
    let (n, used) = match words {
        ["tab", n, ..] => (*n, 2),
        [n, ..] => (*n, 1),
        [] => return Err("which tab? (a letter, A, B, ..., or this)".to_string()),
    };
    if n.eq_ignore_ascii_case(THIS_TAB) {
        return Ok((Tab::This, used));
    }
    let mut chars = n.chars();
    if let (Some(c), None) = (chars.next(), chars.next()) {
        if c.is_ascii_alphabetic() {
            return Ok((Tab::At(c.to_ascii_lowercase() as u32 - 'a' as u32), used));
        }
    }
    match n.strip_prefix('p').unwrap_or(n).parse::<u32>() {
        Ok(t) if t >= 1 => Ok((Tab::At(t - 1), used)),
        _ => Err(format!("{n:?} isn't a program letter or this")),
    }
}

/// (509) What a line that assigns processors looks like, one tab or several.
const ASSIGN_FORM: &str =
    "assign processors <tab letter | this> <count | all>, or several tabs with a comma between: assign processors E 1, C all";

/// `assign processors`' words after it: one tab and its count, or (509) several, a comma between.
fn assign_processors(rest: &[&str]) -> Result<Op, String> {
    let list = rest.join(" ");
    let one = |piece: &str| -> Result<(Tab, Amount), String> {
        let words: Vec<&str> = piece.split_whitespace().collect();
        if words.is_empty() {
            return Err(ASSIGN_FORM.to_string());
        }
        let (t, used) = tab_words(&words)?;
        // `all - 1`: the comma form leaves a processor for another tab.
        let amount = words[used..].join(" ");
        let less =
            |w: &&str| amount.strip_prefix(*w).is_some_and(|x| x.trim_start().starts_with(['-', '\u{2212}', '+']));
        if ALL_WORDS.iter().any(less) {
            return Err(format!(
                "{amount:?} doesn't read: to leave some for another tab, name both: assign processors E 1, C all"
            ));
        }
        match tail_amount(&words[used..]) {
            (left, Some(a)) if left.is_empty() => Ok((t, a)),
            _ => Err(ASSIGN_FORM.to_string()),
        }
    };
    let mut read = list.split(',').map(one).collect::<Result<Vec<_>, _>>()?;
    if read.len() == 1 {
        let (t, a) = read.remove(0);
        return Ok(Op::act(Verb::AssignProcessors, None, Some(t), Some(a)));
    }
    let share = |(tab, a)| Share {
        tab,
        amount: match a {
            Amount::N(n) | Amount::Percent(n) => ShareAmount::N(n),
            Amount::All => ShareAmount::All,
        },
    };
    Ok(Op::Assign { shares: read.into_iter().map(share).collect() })
}

/// (431) Why a line ending `up to rank K` that is no Fund command's doesn't read.
const RANK_LINE: &str = "only a Fund line takes up to rank: fund <ideology> up to rank K";

/// (663) A `reserve` line's forms, the reason one written another way is red.
pub(crate) const RESERVE_LINE: &str = "write reserve <resource> <N | N%>, reserve on, or reserve off";

/// (663) `reserve`'s words after it.
fn reserve_line(rest: &[&str]) -> Result<Op, String> {
    use crate::modules::reserves::{OFF, ON};
    if let [word] = rest {
        if [ON, OFF].contains(word) {
            return Ok(Op::act(Verb::Reserve, Some(word), None, None));
        }
    }
    let (name, amount) = match rest {
        [head @ .., n, "%"] if !head.is_empty() => (head, Amount::Percent(percent(n)?)),
        [head @ .., n] if !head.is_empty() => match n.strip_suffix('%') {
            Some(n) => (head, Amount::Percent(percent(n)?)),
            None => match whole_number(n) {
                Ok(n) => (head, Amount::N(n)),
                Err(_) => return Err(bad_count(n).unwrap_or(RESERVE_LINE.to_string())),
            },
        },
        _ => return Err(RESERVE_LINE.to_string()),
    };
    let name = name.join(" ");
    if [ON, OFF].contains(&name.as_str()) {
        return Err(RESERVE_LINE.to_string());
    }
    let resource = resource_named(&name).ok_or_else(|| format!("no resource {name:?}"))?;
    Ok(Op::act(Verb::Reserve, Some(&resource), None, Some(amount)))
}

/// `pay atlas`'s offered amount: all of new Insight (477).
const ATLAS_PERCENT: u32 = crate::modules::atlas::WHOLE;

const COUNTED: [(&str, Reading); 19] = [
    ("free processors", Reading::FreeProcessors),
    ("total processors", Reading::TotalProcessors),
    ("cipher processors", Reading::CipherProcessors),
    ("cipher ask", Reading::CipherAsk),
    ("free land", Reading::FreeLand),
    ("cores", Reading::Cores),
    ("free cores", Reading::Cores),
    ("idle pads", Reading::IdlePads),
    ("returning pads", Reading::ReturningPads),
    ("run day", Reading::RunDay),
    ("day", Reading::RunDay),
    ("run number", Reading::RunNumber),
    ("run", Reading::RunNumber),
    ("timeline", Reading::Timeline),
    ("timeline number", Reading::Timeline),
    ("year", Reading::Year),
    ("years to the arrival", Reading::YearsToArrival),
    ("years to arrival", Reading::YearsToArrival),
    ("atlas ask", Reading::AtlasAsk),
];

/// A reading named by a suffix or prefix (290): `<resource> per day`, `<building> owned`
/// (or `owned <building>`), `<axis> rank`, `<good> demand`,
/// `<good> speculators`; `None` for none of these forms.
fn named_reading(what: &str) -> Option<Result<Reading, String>> {
    if let Some(res) = what.strip_suffix(" per day") {
        return Some(resource(res).map(|resource| Reading::PerDay { resource }));
    }
    if let Some(b) = what.strip_suffix(" owned").or_else(|| what.strip_prefix("owned ")) {
        return Some(building(b).map(|building| Reading::Owned { building }));
    }
    if let Some(a) = what.strip_suffix(" rank") {
        let axis = mark_word(a).or_else(|| crate::content::AXES.iter().find(|x| **x == norm(a)).map(|x| x.to_string()));
        return Some(axis.map(|axis| Reading::IdeologyRank { axis }).ok_or(format!("no ideology {a:?}")));
    }
    // 431: `<track> tech level`.
    if let Some(t) = what.strip_suffix(" tech level") {
        let track = lookup(content().earth_tech_tracks.iter().map(|x| (&x.id, &x.name)), t);
        return Some(track.map(|track| Reading::TechLevel { track }).ok_or(format!("no Earth Tech track {t:?}")));
    }
    if let Some(good) = what.strip_suffix(" demand") {
        return Some(resource(good).map(|good| Reading::Demand { good }));
    }
    if let Some(good) = what.strip_suffix(" speculators") {
        return Some(resource(good).map(|good| Reading::Speculators { good }));
    }
    // 306: `<adversary> countdown`, `atlas next <action>`, `wave target <good>`.
    if let Some(a) = what.strip_suffix(" countdown") {
        let id = crate::modules::adversaries::ADVERSARIES.iter().find(|x| **x == norm(a));
        return Some(id.map(|x| Reading::Countdown { adversary: x.to_string() }).ok_or(format!("no adversary {a:?}")));
    }
    if let Some(a) = what.strip_prefix("atlas next ") {
        let id = crate::modules::atlas::ACTIONS.iter().find(|x| x.replace('_', " ") == norm(a));
        return Some(
            id.map(|x| Reading::AtlasNext { action: x.to_string() }).ok_or(format!("ATLAS has no action {a:?}")),
        );
    }
    if let Some(good) = what.strip_prefix("wave target ") {
        return Some(resource(good).map(|good| Reading::WaveTarget { good }));
    }
    // 472: `<project> completed`; its yes-or-no words are no reading on their own.
    if let Some(p) = what.strip_suffix(" completed") {
        // 478: `picket not completed` (or `not picket completed`) means the plain words.
        if let Some(n) = p.strip_suffix(" not").or(p.strip_prefix("not ")) {
            let word = if project(n).is_none() && research_named(n).is_some() { "researched" } else { "complete" };
            return Some(Err(match yes_no(&format!("{n} not {word}")) {
                Some(Err(e)) => e,
                _ => format!("write {n} not {word}"),
            }));
        }
        return Some(match (project(p), research_named(p)) {
            (Some(id), _) => match content().project(&id) {
                Some(x) if x.repeat.is_none() => Err(crate::modules::programs::built_once(&x.name)),
                _ => Ok(Reading::Completed { project: id }),
            },
            (None, Some(_)) => Err(format!("{p} is research: write {p} researched")),
            (None, None) => Err(format!("no project {p:?}")),
        });
    }
    if let Some(y) = yes_no(what) {
        return Some(Err(y.err().unwrap_or(crate::modules::programs::YES_NO.to_string())));
    }
    None
}

/// The project a name or id means, or (487) the variable a mark stands for.
fn project(words: &str) -> Option<String> {
    mark_word(words).or_else(|| lookup(content().projects.iter().map(|x| (&x.id, &x.name)), words))
}

/// The research item a name or id means.
fn research_named(words: &str) -> Option<String> {
    lookup(content().research.iter().map(|x| (&x.id, &x.name)), words)
}

/// (472) A clause of plain words: `<research> [not] researched`, `<project> [not] complete`;
/// `None` for words that end in neither.
fn yes_no(what: &str) -> Option<Result<Clause, String>> {
    let (rest, word) = what.rsplit_once(' ').filter(|(_, w)| matches!(*w, "researched" | "complete"))?;
    let (name, is) = rest.strip_suffix(" not").map_or((rest, true), |n| (n, false));
    if let Some(n) = name.strip_prefix("not ") {
        return Some(Err(format!("not goes after the name: {n} not {word}")));
    }
    let not = if is { "" } else { "not " };
    Some(match (word, research_named(name), project(name)) {
        ("researched", Some(research), _) => Ok(Clause::yes_no(Reading::Researched { research }, is)),
        ("complete", _, Some(project)) => Ok(Clause::yes_no(Reading::Complete { project }, is)),
        // 493: whether there is such a variable isn't known here.
        ("researched", None, _) if mark_word(name).is_some() => Err(format!(
            "no research {name}, and no variable holds one: name the research, or for a project write {name} {not}complete"
        )),
        ("researched", None, Some(_)) => Err(format!("{name} is a project: write {name} {not}complete")),
        ("complete", Some(_), None) => Err(format!("{name} is research: write {name} {not}researched")),
        ("researched", ..) => Err(format!("no research {name:?}")),
        _ => Err(format!("no project {name:?}")),
    })
}

/// One clause: `<reading> [% N] <op> <number>[%]`, `op` one of `>`, `<`, `>=`,
/// `<=`, `=` (`≥` and `≤` read as `>=` and `<=`, `==` as `=`); or (472) plain words ([`yes_no`]).
fn clause(words: &[&str]) -> Result<Clause, String> {
    let cmp_of = |w: &str| match w {
        ">" => Some(Cmp::Gt),
        "<" => Some(Cmp::Lt),
        ">=" | "≥" => Some(Cmp::Ge),
        "<=" | "≤" => Some(Cmp::Le),
        "=" | "==" => Some(Cmp::Eq),
        _ => None,
    };
    let Some(at) = words.iter().position(|w| cmp_of(w).is_some()) else {
        // 472: plain words, before any `%` is looked for (`ice extractors +25% researched`).
        let all = words.join(" ");
        if let Some(c) = yes_no(&all) {
            return c;
        }
        if all.ends_with(" completed") {
            named_reading(&all).transpose()?;
            return Err("completed counts: completed < 3, say (complete asks whether it is built at all)".to_string());
        }
        return Err("no comparison (>, <, >=, <=, or =)".to_string());
    };
    let cmp = cmp_of(words[at]).unwrap_or(Cmp::Gt);
    let mut what = words[..at].join(" ");
    if let Some(y) = yes_no(&what) {
        return Err(y.err().unwrap_or(crate::modules::programs::YES_NO.to_string()));
    }
    // `% N` on the reading (293): its remainder by N.
    let mut modulo = None;
    if let Some((left, m)) = what.split_once('%') {
        let m = m.trim();
        if m.is_empty() {
            return Err(format!("no number after % in {what:?}"));
        }
        modulo = Some(whole_number(m)?);
        what = left.trim().to_string();
    }
    let mut c = clause_rest(words, at, cmp, &what)?;
    if modulo.is_some() {
        if !c.reading.takes_modulo() {
            return Err("% goes only on run day, run number, and timeline".to_string());
        }
        c.modulo = modulo;
    }
    Ok(c)
}

/// A clause's reading and number, its comparison at `at` and its reading's words `what`.
fn clause_rest(words: &[&str], at: usize, cmp: Cmp, what: &str) -> Result<Clause, String> {
    let what = what.to_string();
    let mut raw = words[at + 1..].join("");
    if raw.is_empty() {
        return Err(format!("no number after {}", words[at]));
    }
    let pct = raw.ends_with('%');
    if pct {
        raw.pop();
    }
    if what.is_empty() {
        return Err(format!("no reading before {}", words[at]));
    }
    if pct && is_short(&raw) {
        return Err(SHORT_PERCENT.to_string());
    }
    let value = match numeral(&raw) {
        Ok(v) => v,
        Err(why) if why.ends_with(numerals::TOO_LARGE) => return Err(why),
        // 616: beside a variable alone, a text.
        Err(_) if is_text_sign(&raw) && pct => return Err("nothing goes after a text's closing quote".to_string()),
        Err(_) if is_text_sign(&raw) => {
            let reading = reading_of(&what, false)?;
            if !matches!(reading, Reading::Variable { .. }) {
                return Err(TEXT_BESIDE.to_string());
            }
            return Ok(Clause { text: Some(raw), ..Clause::new(reading, cmp, Fx::ZERO) });
        }
        // 487: or a name.
        Err(_) if mark_word(&what).is_some() && !pct => {
            let right = words[at + 1..].join(" ");
            let name = thing_named(&right).ok_or_else(|| {
                format!("{right:?} isn't a number, or an ideology, resource, or project (a text goes in quotes)")
            })?;
            return Ok(Clause { name: Some(name), ..Clause::new(Reading::Variable { name: what }, cmp, Fx::ZERO) });
        }
        Err(why) => return Err(why),
    };
    Ok(Clause::new(reading_of(&what, pct)?, cmp, value))
}

/// (328) `words` (lowercase) read as a reading on a condition's left: a variable may not
/// take such a name (`variables::not_a_game_word`).
pub(crate) fn reads_as_reading(words: &str) -> bool {
    reading_of(words, false).is_ok()
}

/// A reading from its words (lowercase, one space apart) and whether a `%` followed the
/// number (or, on an `X = value` line, the reading).
fn reading_of(what: &str, pct: bool) -> Result<Reading, String> {
    if what == "alert level" {
        return Ok(Reading::AlertLevel);
    }
    // 328: a variable's mark (`parse_line`): its name comes back after. 487: with a `%`, its
    // resource's fill.
    if let Some(name) = mark_word(what).filter(|_| !pct) {
        return Ok(Reading::Variable { name });
    }
    Ok(match COUNTED.iter().find(|(w, _)| *w == what) {
        Some((w, _)) if pct => return Err(format!("{w} is a count, not a percent")),
        Some((_, r)) => r.clone(),
        None => match named_reading(what) {
            // A good's demand is a percent, its `%` optional (292).
            Some(Ok(r @ Reading::Demand { .. })) => r,
            // 617: what is wrong with its name first (`foo demand > 60%`).
            Some(Ok(_)) if pct => return Err(format!("{what} is not a percent")),
            Some(r) => r?,
            None if pct => Reading::Percent { resource: resource(what)? },
            None => Reading::Amount { resource: resource(what)? },
        },
    })
}

/// The words of a line, lowercase, with comparison signs spaced out.
fn words_of(s: &str) -> Vec<String> {
    let mut t = String::new();
    let mut chars = s.chars().peekable();
    while let Some(ch) = chars.next() {
        match ch {
            '>' | '<' => {
                t.push(' ');
                t.push(ch);
                if chars.peek() == Some(&'=') {
                    t.push('=');
                    chars.next();
                }
                t.push(' ');
            }
            '≥' | '≤' => {
                t.push(' ');
                t.push(ch);
                t.push(' ');
            }
            // `=` (293), `==` read as it.
            '=' => {
                t.push_str(" = ");
                if chars.peek() == Some(&'=') {
                    chars.next();
                }
            }
            _ => t.extend(ch.to_lowercase()),
        }
    }
    t.split_whitespace().map(str::to_string).collect()
}

/// (359) A saved program's or talent setup's name as a line writes it, in quotes (straight or
/// curly: `"Program A, run 1"`); `None` for words not in quotes.
fn unquote(name: &str) -> Option<&str> {
    [('"', '"'), ('\u{201c}', '\u{201d}')]
        .into_iter()
        .find_map(|(open, close)| name.strip_prefix(open)?.strip_suffix(close))
        .map(str::trim)
}

/// `code`'s characters outside quotes, each with its place (a quoted program name may hold a `;`
/// or a brace).
fn unquoted(code: &str) -> impl Iterator<Item = (usize, char)> + '_ {
    let mut quoted = false;
    code.char_indices().filter(move |(_, ch)| {
        let quote = QUOTES.contains(ch);
        quoted ^= quote;
        !quoted && !quote
    })
}

/// (410) Where each piece of inline code stands: split at every `;` outside quotes, as typed, empty
/// ones kept.
pub(crate) fn inline_spans(code: &str) -> Vec<Range<usize>> {
    let mut out = Vec::new();
    let mut start = 0;
    for (i, _) in unquoted(code).filter(|(_, ch)| *ch == ';') {
        out.push(start..i);
        start = i + 1;
    }
    out.push(start..code.len());
    out
}

/// Inline code's pieces ([`inline_spans`]), each trimmed, empty ones (a trailing `;`) dropped.
fn inline_pieces(code: &str) -> Vec<&str> {
    inline_spans(code).into_iter().map(|s| code[s].trim()).filter(|s| !s.is_empty()).collect()
}

/// (410) What is wrong with line `k` (from 0) of the `n` in a `load {...}` line's braces, as the
/// `load` line says it: the line named when there are several.
pub(crate) fn in_braces(k: usize, n: usize, why: &str) -> String {
    if n == 1 {
        format!("in the braces: {why}")
    } else {
        format!("in the braces, line {}: {why}", k + 1)
    }
}

/// (410) Inline code's lines (`introspect; fund nationalists`), each read as a program line
/// at depth 0 ([`parse_line`]), its variables too (503): plain lines only, never a block line
/// (`if`, `while`, `else`, `until done`), a `continue` or `break` (463: they act on one), a note,
/// (496) a list or a line reading one, (524) a `var` line, or another inline load.
/// `Err` says why not, naming the line when there are several. (491) Empty or all spaces: no
/// lines, which clears the tab; a `;` alone is an error.
pub fn inline_lines(code: &str) -> Result<Vec<Entry>, String> {
    let pieces = inline_pieces(code);
    if pieces.is_empty() && !code.trim().is_empty() {
        return Err("no lines in the braces".to_string());
    }
    let at = |k: usize, e: &str| in_braces(k, pieces.len(), e);
    pieces
        .iter()
        .enumerate()
        .map(|(k, line)| {
            if unquoted(line).any(|(_, ch)| matches!(ch, '{' | '}')) {
                return Err(at(k, "braces don't nest"));
            }
            if line.starts_with('#') {
                return Err(at(k, "no notes in braces"));
            }
            let (op, var) = parse_line(line).map_err(|e| at(k, &e))?;
            if op.opens_block() {
                return Err(at(k, "plain lines only: no if, while, else, or until done"));
            }
            if matches!(op, Op::Continue {} | Op::Break {}) {
                return Err(at(k, "plain lines only: no continue or break (breakpoint pauses the game)"));
            }
            let e = Entry { var, ..Entry::new(op) };
            if matches!(e.op, Op::Var { .. }) {
                return Err(at(k, "no var lines in braces: put them at the top of a program"));
            }
            if matches!(e.op, Op::List { .. } | Op::Lookup { .. }) {
                return Err(at(k, "no lists in braces: save the lines as a Library program"));
            }
            Ok(e)
        })
        .collect()
}

/// (410) Inline lines as a `load {...}` line stores and writes them: each line's text, `; `
/// between.
pub fn inline_text(entries: &[Entry]) -> String {
    entries.iter().map(entry_text).collect::<Vec<_>>().join("; ")
}

/// (410) `load {<line>; <line>} into <tab>`, its lines read and written back as
/// [`inline_text`]; `None` for a line of another form (no `{` after `load`).
fn load_inline(line: &str) -> Result<Option<Op>, String> {
    let body = line.trim();
    let Some(rest) = body.get(..4).filter(|w| w.eq_ignore_ascii_case("load")).map(|_| body[4..].trim_start()) else {
        return Ok(None);
    };
    let Some(inner) = rest.strip_prefix('{') else {
        return Ok(None);
    };
    let Some(close) = inner.rfind('}') else {
        return Err("load {...}: no closing brace".to_string());
    };
    let lines = inline_lines(&inner[..close])?;
    let tail = words_of(&inner[close + 1..]);
    let tail: Vec<&str> = tail.iter().map(String::as_str).collect();
    let t = match tail.split_first() {
        Some((&"into", tab)) if !tab.is_empty() => only_tab(tab)?,
        _ => return Err("load {...} into <tab letter | this>: which tab?".to_string()),
    };
    Ok(Some(Op::act(Verb::LoadInline, Some(&inline_text(&lines)), Some(t), None)))
}

/// `load "<saved program>" into <tab>` or (360) `load talents "<setup>"`, the name taken
/// exactly as written (free text: any case, spacing, `#` or sign); `None` for a line of
/// another form (`load pads`).
fn load_named(line: &str) -> Result<Option<Op>, String> {
    let Some((first, rest)) = line.trim().split_once(char::is_whitespace) else {
        return Ok(None);
    };
    if !first.eq_ignore_ascii_case("load") {
        return Ok(None);
    }
    let rest = rest.trim_start();
    // ASCII lowercase keeps byte offsets.
    let lower = rest.to_ascii_lowercase();
    if lower.strip_prefix("talents").is_some_and(|a| a.is_empty() || a.starts_with([' ', '\t', '"', '\u{201c}'])) {
        return match unquote(rest["talents".len()..].trim()).filter(|n| !n.is_empty()) {
            Some(name) => Ok(Some(Op::act(Verb::LoadTalents, Some(name), None, None))),
            None => Err("load talents \"<setup>\": the setup's name in quotes, or a text variable".to_string()),
        };
    }
    // The last `into` standing as a word, any spacing (478: none needed after the closing quote).
    let word = |at: usize| {
        rest[..at].ends_with(|c: char| c.is_whitespace() || matches!(c, '"' | '\u{201d}'))
            && rest[at + "into".len()..].starts_with(char::is_whitespace)
    };
    let Some(at) = lower.rmatch_indices("into").map(|(at, _)| at).find(|at| word(*at)) else {
        return Ok(None);
    };
    let Some(name) = unquote(rest[..at].trim()) else {
        return Err(
            "load \"<program>\" into <tab letter | this>: the program's name in quotes, or a text variable".to_string()
        );
    };
    if name.is_empty() {
        return Err("load which saved program?".to_string());
    }
    let tail = words_of(&rest[at + "into".len()..]);
    let tail: Vec<&str> = tail.iter().map(String::as_str).collect();
    Ok(Some(Op::act(Verb::LoadProgram, Some(name), Some(only_tab(&tail)?), None)))
}

/// One line (its text without indent, not blank, not a `#` note) as an instruction with
/// no variable for its own number (a condition's variables are in the `Op`); `Err` says why
/// it doesn't read. The tests' own; the engine reads a line with [`parse_line`].
#[cfg(test)]
pub(crate) fn parse_op(line: &str) -> Result<Op, String> {
    match parse_line(line)? {
        (op, None) => Ok(op),
        (_, Some(v)) => Err(format!("{v} stands for the line's number: read it with its variable (parse_line)")),
    }
}

/// (328, 487) One line as an instruction and the variable standing in its own number, if one
/// does (`Entry.var`). A name in ALL CAPS (`variables::well_formed`, not a game name) reads
/// as a variable where a number goes, where an ideology, resource or project does, or as a
/// condition's reading, (616) or a `load` line's quoted name; `<NAME> = ...` sets one, (496) or writes a list; (524) `var <NAME> = ...` declares
/// one. Whether a program declares the name, and with a
/// type that fits there, is `programs::check_line`'s to say. (492) A line that opens a block may
/// end in a colon, no other line.
pub fn parse_line(line: &str) -> Result<(Op, Option<String>), String> {
    // 616: a text's stand-in ([`lift_texts`]), typed.
    if unquoted(line).any(|(_, c)| c == '⟦') {
        return Err("a line has no ⟦ outside quotes".to_string());
    }
    let Some(body) = line.trim_end().strip_suffix(':') else {
        return read_line(line);
    };
    if body.trim().is_empty() {
        return Err(COLON.to_string());
    }
    let read = read_line(body)?;
    if read.0.opens_block() {
        Ok(read)
    } else {
        Err(COLON.to_string())
    }
}

/// (492) Why a colon ends no other line.
const COLON: &str = "only a line that opens a block (if, else if, else, while, until done) ends in a colon";

/// (560) Why a `prioritize` line takes no list.
pub(crate) const WRITE_GOODS: &str =
    "a prioritize line reads no list, so write the goods out: prioritize titanium, propellant";

/// [`parse_line`], but for a block line's colon.
fn read_line(line: &str) -> Result<(Op, Option<String>), String> {
    // 616: a condition's quoted texts aside, so none of their words is the line's.
    if let Some((bare, texts)) = lift_texts(line)? {
        let mut read = read_line(&bare).map_err(|why| with_texts(&why, &texts))?;
        put_texts(&mut read.0, &texts);
        return Ok(read);
    }
    // 410: inline code first, its own lines read, and their variables marked, one by one.
    if let Some(op) = load_inline(line)? {
        return Ok((op, None));
    }
    if let Some(op) = var_line(line)? {
        return Ok((op, None));
    }
    if let Some(set) = assign_line(line)? {
        return Ok(set);
    }
    if let Some(load) = load_by(line)? {
        return Ok(load);
    }
    let plain = parse_plain(line);
    if plain.is_ok() {
        return plain.map(|op| (op, None));
    }
    // 496: a list anywhere else (`fund LIST[1]`, `if X = [a, b]`).
    if names_a_list(line) {
        if line.split_whitespace().next().is_some_and(|w| w.eq_ignore_ascii_case("prioritize")) {
            return Err(WRITE_GOODS.to_string());
        }
        return Err(LIST_LINES.to_string());
    }
    // An ALL-CAPS game name (PROVING_GROUNDS) never reads as a variable: say so, rather
    // than the parser's complaint about the word it met there.
    let plain = plain.map_err(|e| match game_name_in_caps(line) {
        Some(n) if !KEYWORDS.contains(&n.to_lowercase().as_str()) && !names_a_done_thing(line, &n) => {
            format!("{e} ({n} is a name in the game, so it can't be a variable)")
        }
        _ => e,
    });
    let mut candidates = caps_names(line);
    if candidates.is_empty() {
        return plain.map(|op| (op, None));
    }
    // 478: a number typed where the marks count from would come back as a variable.
    let taken = |w: &&str| {
        whole_number(w.trim_end_matches(['x', 'X'])).is_ok_and(|n| n.checked_sub(MARK).is_some_and(|k| k < 32))
    };
    if let Some(n) = line.split(|c: char| c != '.' && !programs::variables::word_char(c)).find(taken) {
        let less = written_count(MARK - 1);
        return Err(format!("{n} can't be read on a line with a variable: write {less} instead"));
    }
    // Every capital name marked first; failing that, fewer of them, most first, so a word
    // the parser knows written in capitals (IF, ATLAS) reads as itself (at most 2^6 tries). A line
    // with more (478: a whole condition typed in capitals) leaves its keywords out, and past that
    // tries each name alone and each two.
    let keyword = |c: &str| KEYWORDS.contains(&c.to_lowercase().as_str());
    if candidates.len() > 6 {
        candidates.retain(|c| !keyword(c));
        candidates.truncate(32);
    }
    let n = candidates.len();
    let mut masks: Vec<u32> = if n <= 6 {
        (1..1u32 << n).collect()
    } else {
        let two = (0..n).flat_map(|i| (i..n).map(move |k| 1u32 << i | 1u32 << k));
        two.chain([u32::MAX]).collect()
    };
    // 487: a keyword as itself first (`fund SHIP MAX`), wherever the line reads so.
    let keywords = |m: &u32| candidates.iter().enumerate().any(|(k, c)| m >> k & 1 == 1 && keyword(c));
    masks.sort_by_key(|m| (keywords(m), std::cmp::Reverse(m.count_ones()), std::cmp::Reverse(*m)));
    let mut first_err = None;
    // 446: a mark in a keyword's place (`ELSE IF credts < 5`) says nothing of the mistake: the
    // reason shown is the first reading's that marks no word of the grammar, else the plain one's.
    for mask in masks {
        let only: Vec<&str> =
            candidates.iter().enumerate().filter(|(k, _)| mask >> k & 1 == 1).map(|(_, c)| c.as_str()).collect();
        let (text, names) = mark_names(line, &only);
        match parse_plain(&text).and_then(|op| unmark(op, &names)) {
            Ok(read) => return Ok(read),
            Err(e) if !names.iter().any(|n| keyword(n) || GRAMMAR.contains(&n.to_lowercase().as_str())) => {
                first_err.get_or_insert_with(|| named(&e, &names));
            }
            Err(_) => {}
        }
    }
    match first_err {
        Some(e) if game_name_in_caps(line).is_none_or(|n| names_a_done_thing(line, &n)) => Err(e),
        _ => plain.map(|op| (op, None)),
    }
}

/// One line with no variables marked: the instruction it reads as.
fn parse_plain(line: &str) -> Result<Op, String> {
    if let Some(op) = load_named(line)? {
        return Ok(op);
    }
    let owned = words_of(line);
    let w: Vec<&str> = owned.iter().map(String::as_str).collect();
    if w.iter().any(|x| x.starts_with('#')) {
        return Err("a comment goes on its own line".to_string());
    }
    // 438: `else if <condition>` reads below, as an `if`'s.
    let else_if = w.len() > 1 && w[0] == "else" && w[1] == "if";
    if w.first() == Some(&"else") && !else_if {
        return match w.len() {
            1 => Ok(Op::Else {}),
            _ => Err("else stands alone: its lines go indented under it, or else if <condition>".to_string()),
        };
    }
    // 416, 463: `continue`, `break` and `breakpoint` stand alone.
    if let Some(&head @ ("continue" | "break" | "breakpoint")) = w.first() {
        return match (w.len(), head) {
            (1, "continue") => Ok(Op::Continue {}),
            (1, "break") => Ok(Op::Break {}),
            (1, _) => Ok(Op::Breakpoint {}),
            _ => Err(format!("{head} stands alone")),
        };
    }
    // 374: `until done`.
    if w.first() == Some(&"until") {
        return match w.as_slice() {
            ["until", "done"] => Ok(Op::UntilDone {}),
            _ => Err("until done stands alone: its lines go indented under it".to_string()),
        };
    }
    if let Some(&head @ ("if" | "while" | "else")) = w.first() {
        let rest = if else_if { &w[2..] } else { &w[1..] };
        let joins: Vec<usize> =
            rest.iter().enumerate().filter(|(_, x)| **x == "and" || **x == "or").map(|(i, _)| i).collect();
        let when = match joins.as_slice() {
            [] => Condition { first: clause(rest)?, rest: None },
            [j] => Condition {
                first: clause(&rest[..*j])?,
                rest: Some(Joined {
                    join: if rest[*j] == "and" { Join::And } else { Join::Or },
                    clause: clause(&rest[j + 1..])?,
                }),
            },
            _ => return Err("at most one and/or".to_string()),
        };
        return Ok(match head {
            "while" => Op::While { when },
            "else" => Op::ElseIf { when },
            _ => Op::If { when },
        });
    }
    load_keeps_none(&w)?;
    // A command's name (or id), its repeat count first: `4x sell cloud compute`; one with
    // targets, its target after it (351): `promote titanium`.
    // 431: a Fund command's line may end `up to rank K` (`fund humanists up to rank 2`).
    let (cw, up_to_rank): (&[&str], Option<i32>) = match w.as_slice() {
        [head @ .., "up", "to", "rank", k] => {
            let k = k.replace('\u{2212}', "-");
            // 663: a short one, which may be under 0 as a plain one may.
            let short = || numeral(&k).ok().filter(|n| n.is_whole()).and_then(|n| i32::try_from(n.floor_int()).ok());
            let rank = k.parse::<i32>().ok().or_else(short);
            (head, Some(rank.ok_or_else(|| format!("{k:?} isn't a whole number for a rank"))?))
        }
        all => (all, None),
    };
    // Only a Fund command takes it.
    let ranked = |c: String, target: Option<String>, count: u32| -> Result<Op, String> {
        let fund = content()
            .line_command(&c, target.as_deref())
            .is_some_and(|x| crate::modules::ideology::fund_axis(x).is_some());
        if up_to_rank.is_some() && !fund {
            return Err(RANK_LINE.to_string());
        }
        Ok(Op::Command { command: c, target, count, up_to_rank })
    };
    // 487: `fund AXIS` with a count or a rank is an ideology variable's; run once with no rank
    // (`1x` typed or not), it is the line a project's variable makes too.
    let fund = |w: &[&str], count: u32| match w {
        ["fund", v] => mark_word(v).map(|v| match (count, up_to_rank) {
            (1, None) => {
                Op::Act { verb: Verb::Fund, target: Some(v), resource: None, tab: None, amount: None, up_to: None }
            }
            _ => Op::fund_to(FUND, Some(&v), count, up_to_rank),
        }),
        _ => None,
    };
    if let Some(op) = fund(cw, 1) {
        return Ok(op);
    }
    match command(&cw.join(" ")) {
        Ok(Some((c, target))) => return ranked(c, target, 1),
        Ok(None) => {}
        // `load pads 3`: the count's hint, below, says more than "no good".
        Err(_) if trailing_count(cw).is_some() => {}
        Err(why) => return Err(why),
    }
    if let Some((n, rest)) = lead_count(cw) {
        if let Some(op) = fund(rest, n).filter(|_| n > 0) {
            return Ok(op);
        }
        let (c, target) =
            command(&rest.join(" "))?.ok_or_else(|| format!("no command {:?} to repeat", rest.join(" ")))?;
        if n == 0 {
            return Err("a command runs at least once".to_string());
        }
        return ranked(c, target, n);
    }
    if up_to_rank.is_some() {
        // 446: a Fund line it is; its ideology is what doesn't read.
        return Err(match cw {
            ["fund", who @ ..] if !who.is_empty() => format!("no ideology {:?}", who.join(" ")),
            _ => RANK_LINE.to_string(),
        });
    }
    // A trailing number is an argument, and a command takes none.
    if let Some(c) = trailing_count(&w) {
        return Err(format!(
            "a repeat count goes first: {}x {}",
            w.last().map_or("", |s| s.trim_matches(['(', ')', 'x', '×', '*'])),
            c
        ));
    }
    let act = |verb, target: Option<String>, tab: Option<Tab>, amount: Option<Amount>| {
        Op::act(verb, target.as_deref(), tab, amount)
    };
    let up_to = |rest: &[&str]| -> Result<(String, Option<u32>), String> {
        match rest {
            [b @ .., "up", "to", n] => Ok((b.join(" "), Some(whole_number(n)?))),
            b => Ok((b.join(" "), None)),
        }
    };
    let op = match w.as_slice() {
        ["build", rest @ ..] => {
            let (b, n) = up_to(rest)?;
            Op::Build { building: building(&b)?, up_to: n }
        }
        ["buy", "land"] => Op::BuyLand { up_to: None },
        ["buy", "land", "up", "to", n] => Op::BuyLand { up_to: Some(whole_number(n)?) },
        ["set", "pads", rest @ ..] => {
            // 569: exactly N, no `up to`.
            match tail_amount(rest) {
                (g, Some(Amount::N(n))) if !g.is_empty() && !g.ends_with(&["up".to_string(), "to".to_string()]) => {
                    act(Verb::SetPads, good(&g.join(" "))?, None, Some(Amount::N(n)))
                }
                _ => return Err(SET_PADS.to_string()),
            }
        }
        ["prioritize", rest @ ..] => {
            // 560: in the order written, commas between.
            let mut ids = Vec::new();
            for piece in rest.join(" ").split(',') {
                ids.push(good(piece.trim())?.ok_or("prioritize <good>[, <good>...]")?);
            }
            act(Verb::Prioritize, Some(crate::state::join_target(ids)), None, None)
        }
        ["run", rest @ ..] => {
            let (b, a) = tail_amount(rest);
            if a.is_none() {
                let odd = rest.last().and_then(|n| bad_count(n));
                return Err(odd.unwrap_or("run <building> <N | all>".to_string()));
            }
            act(Verb::Run, Some(building(&b.join(" "))?), None, a)
        }
        ["set", "mass", "driver", rest @ ..] => {
            let words = rest.join(" ");
            let to = if norm(&words) == norm(programs::NO_CARGO) {
                programs::NO_CARGO.to_string()
            } else {
                good(&words)?.ok_or("set mass driver <good | no cargo>")?
            };
            act(Verb::SetMassDriver, Some(to), None, None)
        }
        ["focus", rest @ ..] => {
            // 420: several tracks, a comma between (`+` reads as one); written back in the
            // tracks' own order, each once.
            let list = rest.join(" ").replace('+', ",");
            let mut ids = Vec::new();
            for piece in list.split(',') {
                let piece = piece.trim();
                if piece.is_empty() {
                    return Err("focus <track>[, <track>...]".to_string());
                }
                let t = lookup(content().earth_tech_tracks.iter().map(|x| (&x.id, &x.name)), piece);
                ids.push(t.ok_or_else(|| format!("no Earth Tech track {piece:?}"))?);
            }
            let target = crate::modules::earth_tech::focus_target(ids.iter().map(String::as_str));
            act(Verb::Focus, Some(target.ok_or("focus <track>[, <track>...]")?), None, None)
        }
        ["pick", rest @ ..] => {
            let words = rest.join(" ");
            let p = match lookup(parts(), &words) {
                Some(part) => Some(part),
                None => chorus_pick(&words)?,
            };
            act(Verb::Pick, Some(p.ok_or_else(|| format!("no \"Pick one\" option {words:?}"))?), None, None)
        }
        ["send", "science", rest @ ..] => {
            let n = match rest {
                [n] => n.strip_suffix('%').unwrap_or(n),
                [n, "%"] => n,
                _ => return Err("send science <N>%".to_string()),
            };
            act(Verb::SendScience, None, None, Some(Amount::N(percent(n)?)))
        }
        ["reserve", rest @ ..] => reserve_line(rest)?,
        ["pay", "cipher"] => act(Verb::PayCipher, None, None, None),
        ["pay", "atlas"] => act(Verb::PayAtlas, None, None, None),
        ["pay", "atlas", rest @ ..] => {
            let n = match rest {
                [n] => n.strip_suffix('%').unwrap_or(n),
                [n, "%"] => n,
                _ => return Err("pay atlas [N%]".to_string()),
            };
            act(Verb::PayAtlas, None, None, Some(Amount::N(percent(n)?)))
        }
        ["research", "cheapest"] => {
            act(Verb::Research, Some(crate::modules::programs::CHEAPEST.to_string()), None, None)
        }
        // 523: only one that costs less than N science.
        ["research", "cheapest", "below", n] => {
            let n = Some(Amount::N(whole_number(n)?));
            act(Verb::Research, Some(crate::modules::programs::CHEAPEST.to_string()), None, n)
        }
        ["research", "cheapest", ..] => return Err("research cheapest [below N]".to_string()),
        ["research", rest @ ..] => {
            let name = rest.join(" ");
            let item = research_named(&name);
            act(Verb::Research, Some(item.ok_or_else(|| format!("no research {name:?}"))?), None, None)
        }
        ["load", ..] => {
            return Err("load \"<program>\" into <tab letter | this> (or load pads, load talents)".to_string())
        }
        ["launch", ..] => return Err("launch pads [good]".to_string()),
        ["assign", "processors", rest @ ..] => assign_processors(rest)?,
        ["retire"] => act(Verb::Retire, None, None, None),
        // 359: `set speed 10x` (or `10`), `set speed pause`.
        ["set", "speed", rest @ ..] => {
            let n = match rest {
                ["pause"] => 0,
                [n, "x"] => whole_number(n)?,
                [n] => whole_number(n.strip_suffix(['x', '\u{d7}']).unwrap_or(n))?,
                _ => return Err("set speed <speed | pause>".to_string()),
            };
            act(Verb::SetGameSpeed, None, None, Some(Amount::N(n)))
        }
        // 446: `fund humanists up to 2`, the word `rank` missing.
        ["fund", who @ .., "up", "to", _] if matches!(command(&format!("fund {}", who.join(" "))), Ok(Some(_))) => {
            return Err("an ideology is funded up to a rank: fund <ideology> up to rank K".to_string());
        }
        ["fund", rest @ ..] => {
            // 466: how many to complete, after the amount.
            let (rest, up_to) = match rest {
                [head @ .., "up", "to", n] => (head, Some(UpTo::N(whole_number(n)?))),
                all => (all, None),
            };
            // 405: `max` the most a day.
            let (p, a) = match rest.split_last() {
                // 487: a variable alone is what it funds.
                Some((v, [])) if mark_word(v).is_some() => (vec![v.to_string()], None),
                _ => tail_amount(rest),
            };
            if let Some(why) = rest.last().filter(|_| a.is_none()).and_then(|n| bad_count(n)) {
                return Err(why);
            }
            let project = |w: &[String]| project(&w.join(" "));
            let (target, resource) = match project(&p) {
                Some(id) => (id, None),
                // 470: a project's name (the longest that reads), then one of its costs.
                None => {
                    let (id, tail) = (1..p.len())
                        .rev()
                        .find_map(|k| project(&p[..k]).map(|id| (id, p[k..].join(" "))))
                        .ok_or_else(|| format!("no project {:?}", rest.join(" ")))?;
                    let res = resource_named(&tail).ok_or_else(|| {
                        let p = content().project(&id);
                        let (name, costs) = p.map_or((id.as_str(), String::new()), |p| {
                            (p.name.as_str(), crate::modules::programs::costs_words(p))
                        });
                        // 493: a project variable's costs aren't known here.
                        format!("no resource {tail:?} after {name}. {costs}").trim_end_matches(". ").to_string()
                    })?;
                    (id, Some(res))
                }
            };
            Op::Act { verb: Verb::Fund, target: Some(target), resource, tab: None, amount: a, up_to }
        }
        [first, ..] => return Err(group_error(&w).unwrap_or_else(|| format!("no command or verb {first:?}"))),
        [] => return Err("an empty line".to_string()),
    };
    Ok(op)
}

/// How a text line stands: `ok`, `amber` (reads, but not unlocked yet this
/// run: kept, skipped free when run), `red` (doesn't read: kept as
/// an `unparsed` line), `note` or `blank` (492: no entry, counted on the next line's).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct TextLine {
    /// Its line in `entries` (none for a blank line).
    pub entry: Option<usize>,
    pub status: &'static str,
    pub reason: Option<String>,
    /// (401) An amber line's thing's own wait (`programs::thing_locked`, "requires 4
    /// shipments"), while the thing it names is locked: its name token's card's Locked line.
    /// 437: a `fund` line's project's too, whatever the line's status (405: it waits).
    pub requires: Option<String>,
    /// (466) What to warn of on a line that reads and runs (`programs::warning`).
    pub warning: Option<programs::Warning>,
    /// (581) What it says until a program runs it, as a program's line does
    /// (`view::line_reason`): why it doesn't read or is locked, or that it hasn't run.
    pub says: Option<LineSays>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Parsed {
    /// The program the text makes: always one `set_program` takes on form
    /// (red lines are `unparsed`), unless it has too many lines.
    pub entries: Vec<Entry>,
    /// One per line of the text.
    pub lines: Vec<TextLine>,
}

fn clip(s: &str, max: usize) -> String {
    s.chars().take(max).collect()
}

/// Reads a program's text, each line checked as `set_program` would and
/// for what this run has unlocked. (524) What the text itself declares, or a saved program it loads,
/// counts beside what the game's programs do; a tab's draft is read as [`parse_draft`] does.
pub fn parse(r: &Rules, g: &GameState, text: &str) -> Parsed {
    let declared = programs::variables::walk(r, g, &outline(text, &parse_line)).declared;
    if declared == g.run.declared {
        return warned(r, g, read_text(r, g, text), None);
    }
    let mut h = g.clone();
    h.run.declared = declared;
    warned(r, &h, read_text(r, &h, text), None)
}

/// (616) Every text the variables could hold ([`programs::variables::Texts`]) with `lines` standing in tab
/// `program`, or beside every program where that is `None`.
fn texts_with(r: &Rules, g: &GameState, lines: &[Entry], program: Option<u32>) -> programs::variables::Texts {
    match program {
        Some(t) => programs::variables::walk_draft(r, g, t, lines).texts(),
        None => programs::variables::walk(r, g, lines).texts(),
    }
}

/// A text read ([`read_text`]) with what the editors warn of on each line ([`programs::warning`]): it
/// stands in tab `program`, if in one.
fn warned(r: &Rules, g: &GameState, mut read: Parsed, program: Option<u32>) -> Parsed {
    let given = OnceCell::new();
    let texts = || given.get_or_init(|| Rc::new(texts_with(r, g, &read.entries, program))).clone();
    for l in read.lines.iter_mut().filter(|l| l.status != "red") {
        l.warning = l.entry.and_then(|e| programs::warning(g, &read.entries, e, &texts));
    }
    read
}

/// (524) The game with `text` standing in tab `program` in place of its lines, as far as the
/// variables go: what they are, and the start value of each one new to the run. What a draft of
/// that tab is read, completed and explained in.
pub fn drafted(r: &Rules, g: &GameState, text: &str, program: u32) -> GameState {
    drafted_by(r, g, text, program, &parse_line)
}

/// How a line's words are read: [`parse_line`], or one that remembers what it read (`fix.rs`).
type ReadLine<'a> = &'a dyn Fn(&str) -> Result<(Op, Option<String>), String>;

fn drafted_by(r: &Rules, g: &GameState, text: &str, program: u32, read: ReadLine) -> GameState {
    let mut h = g.clone();
    if let Some(p) = h.run.programs.get_mut(program as usize) {
        p.entries = outline(text, read);
        programs::variables::declare(r, &mut h);
        h.run.programs[program as usize].entries.clone_from(&g.run.programs[program as usize].entries);
    }
    h
}

/// (524) [`parse`] for a draft of tab `program`, standing in place of its lines.
pub fn parse_draft(r: &Rules, g: &GameState, text: &str, program: u32) -> Parsed {
    let h = drafted(r, g, text, program);
    warned(r, &h, read_text(r, &h, text), Some(program))
}

/// A text's lines as their words alone read, no variable, place or lock looked at: enough to say
/// what they declare and load.
fn outline(text: &str, read: ReadLine) -> Vec<Entry> {
    let mut levels = Levels::default();
    let lines = text.split('\n').filter(|l| !l.trim().is_empty());
    let line = |raw: &str| {
        let depth = levels.depth(raw).min(u8::MAX as usize) as u8;
        let body = raw.trim();
        let (op, var) = match body.strip_prefix('#') {
            Some(_) => (Op::Note { text: String::new() }, None),
            None => read(body).unwrap_or_else(|_| (Op::Unparsed { text: body.to_string() }, None)),
        };
        Entry { var, ..Entry::at(op, depth) }
    };
    lines.map(line).collect()
}

/// [`parse`] with the variables the game holds (`programs::variables::known`), whatever the text declares,
/// and no line's warning ([`warned`]).
pub fn read_text(r: &Rules, g: &GameState, text: &str) -> Parsed {
    read_text_by(r, g, text, &parse_line)
}

fn read_text_by(r: &Rules, g: &GameState, text: &str, read_line: ReadLine) -> Parsed {
    let max = r.p.programs.line_text_max;
    // 496: a list may be any length, so one in error keeps all its words.
    let kept = |s: &str| if list_name(s).is_some() { s.to_string() } else { clip(s, max) };
    let mut entries: Vec<Entry> = Vec::new();
    let mut lines = Vec::new();
    // The block the last line leaves open.
    let mut block = programs::Block::default();
    let mut levels = Levels::default();
    // (492) The blank lines above the next line.
    let mut gap: u16 = 0;
    for raw in text.split('\n') {
        let body = raw.trim();
        if body.is_empty() {
            gap = gap.saturating_add(1);
            lines.push(TextLine {
                entry: None,
                status: "blank",
                reason: None,
                requires: None,
                warning: None,
                says: None,
            });
            continue;
        }
        // The depth the indent writes, and the most of it the line can hold here.
        let written = levels.depth(raw);
        let depth = written.min(block.deepest()).min(u8::MAX as usize) as u8;
        let (op, var, status, reason) = if let Some(note) = body.strip_prefix('#') {
            // As a red line, a note keeps an indent it can't hold here.
            let lead = "  ".repeat(written - depth as usize);
            (Op::Note { text: format!("{lead}{}", clip(note.trim(), max)) }, None, "note", None)
        } else {
            let read = read_line(body).and_then(|(op, var)| {
                let e = Entry { var, ..Entry::at(op, written.min(u8::MAX as usize) as u8) };
                programs::check_line(r, g, &e, &block).map(|_| (e.op, e.var))
            });
            match read {
                Ok((op, var)) => {
                    let why = programs::locked(r, g, &Entry { var: var.clone(), ..Entry::at(op.clone(), depth) });
                    let status = if why.is_some() { "amber" } else { "ok" };
                    (op, var, status, why)
                }
                // An indent it can't hold stays in the text, so the line
                // reads back as it was written.
                Err(why) => {
                    let lead = "  ".repeat(written - depth as usize);
                    (Op::Unparsed { text: kept(&format!("{lead}{body}")) }, None, "red", Some(why))
                }
            }
        };
        // Text past the most a line holds is cut: said, in red.
        let held = match &op {
            Op::Note { text } => write::note_parts(text).1.chars().count(),
            Op::Unparsed { text } => text.chars().count(),
            _ => 0,
        };
        // A red line's kept indent is part of its text, and cut with it.
        let lead = if matches!(op, Op::Unparsed { .. }) { 2 * (written - depth as usize) } else { 0 };
        let written = lead + body.strip_prefix('#').map_or(body.chars().count(), |n| n.trim().chars().count());
        let (status, reason) = if held == max && written > max {
            ("red", Some(reason.map_or(String::new(), |r| format!("{r}; ")) + &format!("cut to {max} characters")))
        } else {
            (status, reason)
        };
        let e = Entry { op, depth, var, gap: std::mem::take(&mut gap) };
        // 437: a `fund` line too, which its project never turns amber (405: it waits).
        let fund = matches!(e.op, Op::Act { verb: Verb::Fund, .. });
        let requires = (status == "amber" || fund).then(|| programs::thing_locked(r, g, &e)).flatten();
        lines.push(TextLine { entry: Some(entries.len()), status, reason, requires, warning: None, says: None });
        block = block.after(&e);
        entries.push(e);
    }
    // 496: then what the program's lists say of each line, wherever the list stands.
    let lists = programs::lists::Lists::of(&entries);
    let texts: Vec<&str> = text.split('\n').collect();
    for (raw, l) in texts.into_iter().zip(&mut lines) {
        let Some(e) = l.entry else { continue };
        if l.status == "red" {
            // The better reason: the variable it lacks is a list.
            if let Some(why) = programs::lists::text_error(g, &lists, e, raw) {
                l.reason = Some(why);
            }
        } else if let Some(why) = lists.error(g, e, &entries[e]) {
            let op = Op::Unparsed { text: kept(raw.trim()) };
            entries[e] = Entry { gap: entries[e].gap, ..Entry::at(op, entries[e].depth) };
            *l = TextLine {
                entry: Some(e),
                status: "red",
                reason: Some(why),
                requires: None,
                warning: None,
                says: None,
            };
        }
    }
    // Lines past the most a program holds: red (set_program refuses the whole).
    let most = r.p.programs.max_entries;
    for l in lines.iter_mut().filter(|l| l.entry.is_some_and(|e| e >= most)) {
        l.status = "red";
        l.reason = Some(format!("at most {most} lines in a program"));
    }
    for l in &mut lines {
        l.says = crate::view::read_says(l.status, l.reason.as_deref());
    }
    Parsed { entries, lines }
}

/// (493) The indent a line put in at text line `cursor` starts from, as the web's `insertLine` takes
/// it: the line's own, but on a blank one never less than the body around it, which the next
/// line with words shows (one level deeper than an `else`, which ends that body), or the block line
/// just above it, whose body it is.
fn indent_at(lines: &[&str], cursor: usize) -> String {
    let lead = |l: &str| l[..l.len() - l.trim_start().len()].to_string();
    let own = lead(lines[cursor]);
    if !lines[cursor].trim().is_empty() {
        return own;
    }
    let words = |l: &&&str| !l.trim().is_empty();
    let above = lines[..cursor].iter().rev().find(words);
    let opened = above.filter(|l| parse_line(l.trim()).is_ok_and(|(op, _)| op.opens_block())).map(|l| lead(l) + "  ");
    let body = lines[cursor + 1..].iter().find(words).map(|next| {
        let word = next.trim_start().split(|c: char| !c.is_alphabetic()).next().unwrap_or("");
        lead(next) + if word.eq_ignore_ascii_case("else") { "  " } else { "" }
    });
    [opened, body].into_iter().flatten().fold(own, |most, l| if width(&l) > width(&most) { l } else { most })
}

/// A line's indent by width, as `Levels` reads it (a tab is 2), not by bytes (322).
fn width(l: &str) -> usize {
    l.chars().take_while(|c| c.is_whitespace()).map(|c| if c == '\t' { 2 } else { 1 }).sum()
}

/// (311) The indent an `else` inserted below text line `cursor` takes (an `if` may sit in a
/// body), if one fits: the deepest that reads, from the cursor line's. An `else` fits when it
/// reads where it stands and leaves every other line as it read: at the end of an `if`'s body
/// (or below an `if` with none), never taking body lines below the cursor into its own.
pub fn else_indent(r: &Rules, g: &GameState, text: &str, cursor: usize) -> Option<String> {
    chain_indent(r, g, text, cursor, "else")
}

/// (438) [`else_indent`] for any chain line: `what` an `else`, or an `else if` with its
/// condition (it fits wherever an `else` does, and between a branch's body and the next
/// branch too).
pub fn chain_indent(r: &Rules, g: &GameState, text: &str, cursor: usize, what: &str) -> Option<String> {
    let lines: Vec<&str> = text.split('\n').collect();
    lines.get(cursor)?;
    let next = lines[cursor + 1..].iter().find(|l| !l.trim().is_empty());
    let before = read_text(r, g, text).entries;
    let mut indent = indent_at(&lines, cursor);
    loop {
        // An else never takes body lines below the cursor into its own.
        if next.is_none_or(|l| width(l) <= width(&indent)) {
            let mut with = lines.clone();
            let line = format!("{indent}{what}");
            with.insert(cursor + 1, &line);
            let after = read_text(r, g, &with.join("\n"));
            let new = &after.lines[cursor + 1];
            // Every other line reads as before: the same line at the same depth.
            if let Some(k) = new.entry.filter(|_| new.status != "red") {
                let mut rest = after.entries.clone();
                rest.remove(k);
                // (492) Blank lines aside: one above the cursor is now above the new line.
                if same_lines(&rest, &before) {
                    return Some(indent);
                }
            }
        }
        if indent.is_empty() {
            return None;
        }
        // One whitespace character back at a time: every shallower indent is tried.
        indent.pop();
    }
}

/// (463) Whether a `break` put in below text line `cursor` reads there (a loop around it): with
/// that line's indent, or one deeper below a block line, as the web's `insertLine` puts a line.
pub fn break_fits(r: &Rules, g: &GameState, text: &str, cursor: usize) -> bool {
    let mut lines: Vec<&str> = text.split('\n').collect();
    let Some(at) = lines.get(cursor).copied() else {
        return false;
    };
    let lead = indent_at(&lines, cursor);
    let deeper = if parse_line(at.trim()).is_ok_and(|(op, _)| op.opens_block()) { "  " } else { "" };
    let line = format!("{lead}{deeper}break");
    lines.insert(cursor + 1, &line);
    read_text(r, g, &lines.join("\n")).lines[cursor + 1].status != "red"
}

/// Why an `unparsed` line doesn't read now: `depth` as it is held, `block`
/// the one the line above leaves open; (496) `lists` its program's, and its line there.
pub fn unparsed_reason(
    r: &Rules,
    g: &GameState,
    text: &str,
    depth: u8,
    block: &programs::Block,
    lists: (&programs::lists::Lists, usize),
) -> String {
    if let Some(why) = programs::lists::text_error(g, lists.0, lists.1, text) {
        return why;
    }
    // A kept indent (one the line couldn't hold) is the reason: two spaces a level.
    let kept = text.len() - text.trim_start().len();
    let depth = (depth as usize + kept.div_ceil(2)).min(u8::MAX as usize) as u8;
    match parse_line(text.trim())
        .and_then(|(op, var)| programs::check_line(r, g, &Entry { var, ..Entry::at(op, depth) }, block))
    {
        Err(why) => why,
        Ok(()) => "reads now, where it stands: edit it to keep it".to_string(),
    }
}
