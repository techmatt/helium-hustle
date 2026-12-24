//! A program as text, the text editor's form and its copy/paste import and
//! export (docs/rules/programs-text.md): one line a program line,
//! the words the block editor shows, an indented line in the body of the `if`,
//! `else` or `while` above (311: two spaces a level, blocks nest), `#` a note line. Reading is case-insensitive with flexible spacing,
//! and takes the shorter forms listed there; writing gives one canonical form, so
//! text read from `to_text` reads back to the same lines.

use std::collections::BTreeMap;

use serde::Serialize;

use crate::content::content;
use crate::fx::Fx;
use crate::modules::programs;
use crate::rules::Rules;
use crate::state::{
    Amount, Clause, Cmp, Condition, Entry, GameState, Join, Joined, Op, Reading, SetValue, Tab, UpTo, Verb, THIS_TAB,
};

mod complete;
mod instructions;
pub use complete::{complete, Completion};
pub use instructions::{instructions, Instruction, InstructionChoice, InstructionGroup};

/// A program's lines as text, one a line, ending with a newline when not empty.
pub fn to_text(entries: &[Entry]) -> String {
    entries.iter().map(|e| format!("{}{}\n", "  ".repeat(e.depth as usize), entry_text(e))).collect()
}

/// (328) A program as text with its variables' header lines first (`RESERVE = 3000`, one
/// for each variable its lines name, at its initial value in `table`), then a blank line:
/// the Text mode's and copy/paste export's form.
pub fn to_text_with(entries: &[Entry], table: &BTreeMap<String, Fx>) -> String {
    let named: std::collections::BTreeSet<&str> = entries.iter().flat_map(|e| e.variables()).collect();
    let heads: String = table
        .iter()
        .filter(|(n, _)| named.contains(n.as_str()))
        .map(|(n, v)| format!("{n} = {}\n", number(*v)))
        .collect();
    if heads.is_empty() {
        to_text(entries)
    } else {
        format!("{heads}\n{}", to_text(entries))
    }
}

/// (328) A variable header line, `NAME = <number>`: the name and its initial value.
pub fn header(line: &str) -> Option<(String, Fx)> {
    let (name, v) = line.trim().split_once('=')?;
    let name = name.trim();
    if !crate::modules::programs::variables::well_formed(name) {
        return None;
    }
    Fx::parse(v.trim()).ok().map(|v| (name.to_string(), v))
}

/// (328) A number slot's stand-in while a line naming variables is read: the k-th name
/// marked reads as this number plus k, then goes back to its name ([`parse_line`]).
const MARK: u32 = 4_000_000_000;

/// A marked number's variable: `Some(k)` for `MARK + k` within `names`.
fn marked(n: u32, names: &[String]) -> Option<String> {
    n.checked_sub(MARK).and_then(|k| names.get(k as usize)).cloned()
}

/// (328) One line's text, without its indent: the instruction's, a variable standing in its
/// number written by name.
pub fn entry_text(e: &Entry) -> String {
    let Some(v) = &e.var else {
        return op_text(&e.op);
    };
    let mut op = e.op.clone();
    match &mut op {
        // `BATCH x sell cloud compute`: the name, a spaced `x`, the command.
        Op::Command { command, target, up_to_rank, .. } => {
            return format!("{v} x {}{}", command_name(command, target.as_deref()), rank_text(*up_to_rank))
        }
        Op::Build { up_to: Some(n), .. } | Op::BuyLand { up_to: Some(n) } => *n = MARK,
        Op::Act { amount: Some(Amount::N(n)), .. } => *n = MARK,
        // `SET X = X + STEP`: the line's number is the step.
        Op::Set { var: x, value: SetValue::Add(_) } => return format!("SET {x} = {x} + {v}"),
        Op::Set { var: x, value: SetValue::Sub(_) } => return format!("SET {x} = {x} - {v}"),
        _ => return op_text(&e.op),
    }
    op_text(&op).replace(&MARK.to_string(), v)
}

/// A content row's name as text: its display name, lowercase.
fn name_of(id: &str) -> String {
    let c = content();
    let name = c
        .commands
        .iter()
        .map(|x| (&x.id, &x.name))
        .chain(c.buildings.iter().map(|x| (&x.id, &x.name)))
        .chain(c.resources.iter().map(|x| (&x.id, &x.name)))
        .chain(c.research.iter().map(|x| (&x.id, &x.name)))
        .chain(c.projects.iter().map(|x| (&x.id, &x.name)))
        .chain(c.earth_tech_tracks.iter().map(|x| (&x.id, &x.name)))
        .chain(parts())
        .find(|(i, _)| i.as_str() == id)
        .map_or(id, |(_, n)| n.as_str());
    name.to_lowercase()
}

/// Every "Pick one" row's parts: (id, name).
pub(crate) fn parts() -> impl Iterator<Item = (&'static String, &'static String)> {
    content().earth_tech.iter().flat_map(|t| t.parts.iter().flatten()).map(|p| (&p.id, &p.name))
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

/// A number as written: no trailing zeros ("20", "0.5", "-3").
fn number(v: Fx) -> String {
    let s = v.to_string();
    let s = s.trim_end_matches('0').trim_end_matches('.');
    if s.is_empty() || s == "-" {
        "0".to_string()
    } else {
        s.to_string()
    }
}

fn amount_text(a: Amount) -> String {
    match a {
        Amount::N(n) => n.to_string(),
        Amount::All => "all".to_string(),
    }
}

pub(crate) fn reading_text(r: &Reading) -> String {
    match r {
        Reading::Amount { resource } | Reading::Percent { resource } => name_of(resource),
        Reading::FreeProcessors => "free processors".to_string(),
        Reading::FreeLand => "free land".to_string(),
        Reading::IdlePads => "idle pads".to_string(),
        Reading::ReturningPads => "returning pads".to_string(),
        Reading::PerDay { resource } => format!("{} per day", name_of(resource)),
        Reading::Owned { building } => format!("{} owned", name_of(building)),
        Reading::RunDay => "run day".to_string(),
        Reading::RunNumber => "run number".to_string(),
        Reading::Timeline => "timeline".to_string(),
        Reading::Year => "year".to_string(),
        Reading::YearsToArrival => "years to the arrival".to_string(),
        Reading::AlertLevel => "alert level".to_string(),
        Reading::IdeologyRank { axis } => format!("{axis} rank"),
        Reading::TechLevel { track } => format!("{} tech level", name_of(track)),
        Reading::Demand { good } => format!("{} demand", name_of(good)),
        Reading::Speculators { good } => format!("{} speculators", name_of(good)),
        Reading::Countdown { adversary } => format!("{adversary} countdown"),
        Reading::AtlasAsk => "atlas ask".to_string(),
        Reading::AtlasNext { action } => format!("atlas next {}", action.replace('_', " ")),
        Reading::WaveTarget { good } => format!("wave target {}", name_of(good)),
        Reading::Researched { research } => format!("{} researched", name_of(research)),
        Reading::Complete { project } => format!("{} complete", name_of(project)),
        Reading::Completed { project } => format!("{} completed", name_of(project)),
        Reading::Variable { name } => name.clone(),
    }
}

fn clause_text(c: &Clause) -> String {
    if let Some(text) = c.yes_no_text(reading_text(&c.reading)) {
        return text;
    }
    let pct = if matches!(c.reading, Reading::Percent { .. } | Reading::AlertLevel | Reading::Demand { .. }) {
        "%"
    } else {
        ""
    };
    let m =
        c.modulo_var.clone().or_else(|| c.modulo.map(|m| m.to_string())).map(|m| format!(" % {m}")).unwrap_or_default();
    let v = c.var.clone().unwrap_or_else(|| number(c.value));
    format!("{}{m} {} {v}{pct}", reading_text(&c.reading), c.cmp.symbol())
}

/// (328) A `SET` line's right side.
fn set_text(var: &str, value: &SetValue) -> String {
    match value {
        SetValue::Number(v) => number(*v),
        SetValue::Reading(r @ Reading::Percent { .. }) => format!("{}%", reading_text(r)),
        SetValue::Reading(r) => reading_text(r),
        SetValue::Add(v) => format!("{var} + {}", number(*v)),
        SetValue::Sub(v) => format!("{var} - {}", number(*v)),
    }
}

/// A condition as text: `credits < 3000`, one `and` / `or` at most.
fn condition_text(when: &Condition) -> String {
    match &when.rest {
        None => clause_text(&when.first),
        Some(j) => {
            let join = if j.join == Join::And { "and" } else { "or" };
            format!("{} {join} {}", clause_text(&when.first), clause_text(&j.clause))
        }
    }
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
        let width: usize = raw.chars().take_while(|c| c.is_whitespace()).map(|c| if c == '\t' { 2 } else { 1 }).sum();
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

/// (431) A Fund line's ` up to rank K`, empty for a line with none.
fn rank_text(up_to_rank: Option<i32>) -> String {
    up_to_rank.map(|k| format!(" up to rank {k}")).unwrap_or_default()
}

/// One line's text, without its indent.
pub fn op_text(op: &Op) -> String {
    match op {
        Op::Command { command, target, count: 1, up_to_rank } => {
            format!("{}{}", command_name(command, target.as_deref()), rank_text(*up_to_rank))
        }
        Op::Command { command, target, count, up_to_rank } => {
            format!("{count}x {}{}", command_name(command, target.as_deref()), rank_text(*up_to_rank))
        }
        Op::Build { building, up_to: None } => format!("build {}", name_of(building)),
        Op::Build { building, up_to: Some(n) } => format!("build {} up to {n}", name_of(building)),
        Op::BuyLand { up_to: None } => "buy land".to_string(),
        Op::BuyLand { up_to: Some(n) } => format!("buy land up to {n}"),
        Op::Else {} => "else".to_string(),
        Op::Continue {} => "continue".to_string(),
        Op::Break {} => "break".to_string(),
        Op::Breakpoint {} => "breakpoint".to_string(),
        Op::If { when } => format!("if {}", condition_text(when)),
        Op::ElseIf { when } => format!("else if {}", condition_text(when)),
        Op::While { when } => format!("while {}", condition_text(when)),
        Op::UntilDone {} => "until done:".to_string(),
        Op::Act { verb, target, resource, tab, amount, up_to } => {
            let t = || target.as_deref().map_or("all".to_string(), name_of);
            let n = || amount.map(|a| format!(" {}", amount_text(a))).unwrap_or_default();
            // 442: `this` as written, never a letter.
            let p = || tab.unwrap_or(Tab::At(0)).text();
            match verb {
                Verb::SetPads => format!("set pads {} up to{}", t(), n()),
                Verb::Run => format!("run {}{}", t(), n()),
                Verb::SetMassDriver => format!("set mass driver {}", t()),
                // 420: each track's name, a comma between.
                Verb::Focus => format!(
                    "focus {}",
                    target.as_deref().map_or(String::new(), |t| {
                        crate::modules::earth_tech::focus_tracks(t).map(name_of).collect::<Vec<_>>().join(", ")
                    })
                ),
                Verb::Pick => format!("pick {}", t()),
                Verb::SendScience => format!("send science {}%", amount.map_or(String::new(), amount_text)),
                Verb::LoadTalents => format!("load talents \"{}\"", target.as_deref().unwrap_or("")),
                Verb::Research => format!("research {}", t()),
                // 359: a saved program's name quoted, as it is (names keep their case).
                // 360: the tab by its letter alone.
                Verb::LoadProgram => format!("load \"{}\" into {}", target.as_deref().unwrap_or(""), p()),
                // 410: the inline lines as stored, `; ` between.
                Verb::LoadInline => format!("load {{{}}} into {}", target.as_deref().unwrap_or(""), p()),
                Verb::AssignProcessors => format!("assign processors {}{}", p(), n()),
                Verb::Retire => "retire".to_string(),
                // 405: the most a day is `max`.
                Verb::Fund => {
                    let up_to = up_to.as_ref().map(|k| format!(" up to {}", k.text())).unwrap_or_default();
                    // 470: the one cost it sets, by its shown name.
                    let one = resource.as_ref().map(|x| format!(" {}", name_of(x))).unwrap_or_default();
                    match amount {
                        Some(Amount::All) => format!("fund {}{one} max{up_to}", t()),
                        _ => format!("fund {}{one}{}{up_to}", t(), n()),
                    }
                }
                Verb::PayAtlas => match amount {
                    Some(a) => format!("pay atlas {}%", amount_text(*a)),
                    None => "pay atlas".to_string(),
                },
                Verb::SetGameSpeed => match amount {
                    Some(Amount::N(0)) => "set speed pause".to_string(),
                    Some(a) => format!("set speed {}x", amount_text(*a)),
                    None => "set speed".to_string(),
                },
            }
        }
        Op::Set { var, value } => format!("SET {var} = {}", set_text(var, value)),
        Op::Note { text } => {
            if text.is_empty() {
                "#".to_string()
            } else {
                format!("# {text}")
            }
        }
        Op::Unparsed { text } => text.clone(),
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
        let t = lookup(c.resources.iter().filter(|r| targets.contains(&&r.id)).map(|r| (&r.id, &r.name)), rest);
        if let Some(t) = t {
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
/// group's (`ice`, `power`).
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
    lookup(content().resources.iter().map(|x| (&x.id, &x.name)), words)
        .ok_or_else(|| format!("no reading or resource {:?}", words.trim()))
}

/// A good of a pad line (`all`: none named).
fn good(words: &str) -> Result<Option<String>, String> {
    if norm(words) == "all" || words.trim().is_empty() {
        return Ok(None);
    }
    lookup(content().resources.iter().map(|x| (&x.id, &x.name)), words)
        .map(Some)
        .ok_or_else(|| format!("no good {:?}", words.trim()))
}

fn count(s: &str) -> Result<u32, String> {
    s.parse::<u32>().map_err(|_| format!("{s:?} isn't a whole number"))
}

/// A command line's leading repeat count, `Nx` (or `N×`, `N*`, `N x`), and
/// the words after it; `None` when the line doesn't start with one.
fn lead_count<'a, 'b>(w: &'a [&'b str]) -> Option<(u32, &'a [&'b str])> {
    let first = w.first()?;
    if let Some(n) = first.strip_suffix(['x', '×', '*']).and_then(|n| n.parse().ok()) {
        return Some((n, &w[1..]));
    }
    match w {
        [n, "x" | "×" | "*", rest @ ..] => n.parse().ok().map(|n| (n, rest)),
        _ => None,
    }
}

/// A count typed after its command (`idle 3`), which goes first: the command (and target) as
/// text, for the hint.
fn trailing_count(w: &[&str]) -> Option<String> {
    let (last, rest) = w.split_last()?;
    let last = last.trim_start_matches('(').trim_end_matches(')');
    let bare = last.strip_prefix(['x', '×', '*']).unwrap_or(last);
    if bare.parse::<u32>().is_err() {
        return None;
    }
    let mut rest = rest.to_vec();
    if matches!(rest.last(), Some(&("x" | "×" | "*"))) {
        rest.pop();
    }
    let (c, target) = command(&rest.join(" ")).ok().flatten()?;
    Some(command_name(&c, target.as_deref()))
}

/// Splits a trailing amount (`N` or `all`) off `words`.
fn tail_amount(words: &[&str]) -> (Vec<String>, Option<Amount>) {
    match words.split_last() {
        Some((last, rest)) if *last == "all" => (rest.iter().map(|s| s.to_string()).collect(), Some(Amount::All)),
        Some((last, rest)) if last.parse::<u32>().is_ok() => {
            (rest.iter().map(|s| s.to_string()).collect(), Some(Amount::N(last.parse().unwrap_or(0))))
        }
        _ => (words.iter().map(|s| s.to_string()).collect(), None),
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

/// (431) Why a line ending `up to rank K` that is no Fund command's doesn't read.
const RANK_LINE: &str = "only a Fund line takes up to rank: fund <ideology> up to rank K";

/// `pay atlas`'s offered amount: all of new Insight (477).
const ATLAS_PERCENT: u32 = crate::modules::atlas::WHOLE;

const COUNTED: [(&str, Reading); 14] = [
    ("free processors", Reading::FreeProcessors),
    ("free land", Reading::FreeLand),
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
        let axis = crate::content::AXES.iter().find(|x| **x == norm(a));
        return Some(axis.map(|x| Reading::IdeologyRank { axis: x.to_string() }).ok_or(format!("no ideology {a:?}")));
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

/// The project a name or id means.
fn project(words: &str) -> Option<String> {
    lookup(content().projects.iter().map(|x| (&x.id, &x.name)), words)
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
        return Err("no comparison (>, <, >=, <= or =)".to_string());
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
        modulo = Some(count(m)?);
        what = left.trim().to_string();
    }
    let mut c = clause_rest(words, at, cmp, &what)?;
    if modulo.is_some() {
        if !c.reading.takes_modulo() {
            return Err("% goes only on run day, run number and timeline".to_string());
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
    let value = Fx::parse(&raw).map_err(|_| format!("{raw:?} isn't a number"))?;
    if what.is_empty() {
        return Err(format!("no reading before {}", words[at]));
    }
    Ok(Clause::new(reading_of(&what, pct)?, cmp, value))
}

/// (328) `words` (lowercase) read as a reading on a condition's left: a variable may not
/// take such a name (`variables::not_a_game_word`).
pub(crate) fn reads_as_reading(words: &str) -> bool {
    reading_of(words, false).is_ok()
}

/// A reading from its words (lowercase, one space apart) and whether a `%` followed the
/// number (or, on a `SET` line, the reading).
fn reading_of(what: &str, pct: bool) -> Result<Reading, String> {
    if what == "alert level" {
        return Ok(Reading::AlertLevel);
    }
    // 328: a variable's mark (`parse_line`): its name comes back after.
    if what.parse::<u32>().is_ok_and(|n| n >= MARK) {
        if pct {
            return Err("a variable is a number, not a percent".to_string());
        }
        return Ok(Reading::Variable { name: what.to_string() });
    }
    Ok(match COUNTED.iter().find(|(w, _)| *w == what) {
        Some((w, _)) if pct => return Err(format!("{w} is a count, not a percent")),
        Some((_, r)) => r.clone(),
        None => match named_reading(what) {
            // A good's demand is a percent, its `%` optional (292).
            Some(Ok(r @ Reading::Demand { .. })) => r,
            Some(_) if pct => return Err(format!("{what} is not a percent")),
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

/// (410) Inline code's pieces: split at each `;` outside quotes (a quoted program name may
/// hold one), each trimmed, empty ones (a trailing `;`) dropped.
fn inline_pieces(code: &str) -> Vec<&str> {
    let mut out = Vec::new();
    let mut start = 0;
    let mut quoted = false;
    for (i, ch) in code.char_indices() {
        match ch {
            '"' | '\u{201c}' | '\u{201d}' => quoted = !quoted,
            ';' if !quoted => {
                out.push(code[start..i].trim());
                start = i + 1;
            }
            _ => {}
        }
    }
    out.push(code[start..].trim());
    out.retain(|s| !s.is_empty());
    out
}

/// (410) Inline code's lines (`introspect; fund nationalists`), each read as a program line
/// at depth 0 ([`parse_line`]): plain lines only, never a block line (`if`, `while`, `else`,
/// `until done`), a `continue` or `break` (463: they act on one), a note, a line naming a variable (`SET` too) or another inline load.
/// `Err` says why not, naming the line when there are several.
pub fn inline_lines(code: &str) -> Result<Vec<Entry>, String> {
    let pieces = inline_pieces(code);
    if pieces.is_empty() {
        return Err("no lines in the braces".to_string());
    }
    let at = |k: usize, e: &str| {
        if pieces.len() == 1 {
            format!("in the braces: {e}")
        } else {
            format!("in the braces, line {}: {e}", k + 1)
        }
    };
    pieces
        .iter()
        .enumerate()
        .map(|(k, line)| {
            if line.contains(['{', '}']) {
                return Err(at(k, "braces don't nest"));
            }
            if line.starts_with('#') {
                return Err(at(k, "no notes in braces"));
            }
            let (op, var) = parse_line(line).map_err(|e| at(k, &e))?;
            if op.opens_block() {
                return Err(at(k, "plain lines only: no if, while, else or until done"));
            }
            if matches!(op, Op::Continue {} | Op::Break {}) {
                return Err(at(k, "plain lines only: no continue or break (breakpoint pauses the game)"));
            }
            let e = Entry { op, depth: 0, var };
            // The variables' bookkeeping (a save's table, a removal, Text's header lines)
            // reads a line's own variables, never the ones inside braces: none there.
            if !e.variables().is_empty() {
                return Err(at(k, "no variables in braces: save the lines as a Library program"));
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
        Some((&"into", tab)) if !tab.is_empty() => {
            let (t, used) = tab_words(tab)?;
            if used != tab.len() {
                return Err("words after the program tab".to_string());
            }
            t
        }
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
            None => Err("load talents \"<setup>\": the setup's name in quotes".to_string()),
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
        return Err("load \"<program>\" into <tab letter | this>: the program's name in quotes".to_string());
    };
    if name.is_empty() {
        return Err("load which saved program?".to_string());
    }
    let tail = words_of(&rest[at + "into".len()..]);
    let tail: Vec<&str> = tail.iter().map(String::as_str).collect();
    let (t, used) = tab_words(&tail)?;
    if used != tail.len() {
        return Err("words after the program tab".to_string());
    }
    Ok(Some(Op::act(Verb::LoadProgram, Some(name), Some(t), None)))
}

/// One line (its text without indent, not blank, not a `#` note) as an instruction with
/// no variable for its own number (a condition's variables are in the `Op`); `Err` says why
/// it doesn't read. A line with one: [`parse_line`].
pub fn parse_op(line: &str) -> Result<Op, String> {
    match parse_line(line)? {
        (op, None) => Ok(op),
        (_, Some(v)) => Err(format!("{v} stands for the line's number: read it with its variable (parse_line)")),
    }
}

/// (328) One line as an instruction and the variable standing in its own number, if one
/// does (`Entry.var`). A name in ALL CAPS (`variables::well_formed`, not a game name) reads
/// as a variable where a number goes, or as a condition's reading; `SET <NAME> = ...`
/// sets one. Whether the table holds the name is `programs::check_line`'s to say.
pub fn parse_line(line: &str) -> Result<(Op, Option<String>), String> {
    // 410: inline code first, its own lines read (and their variables marked) one by one.
    if let Some(op) = load_inline(line)? {
        return Ok((op, None));
    }
    if let Some(set) = set_line(line)? {
        return Ok(set);
    }
    let plain = parse_plain(line);
    if plain.is_ok() {
        return plain.map(|op| (op, None));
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
    let digits = |c: char| !(c.is_ascii_alphanumeric() || c == '_');
    let taken = |w: &&str| w.parse::<u32>().is_ok_and(|n| n.checked_sub(MARK).is_some_and(|k| k < 32));
    if let Some(n) = line.split(digits).find(taken) {
        return Err(format!("{n} can't be read on a line with a variable: write {} instead", MARK - 1));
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
    masks.sort_by_key(|m| (std::cmp::Reverse(m.count_ones()), std::cmp::Reverse(*m)));
    let mut first_err = None;
    // 446: a mark in a keyword's place (`ELSE IF credts < 5`) says nothing of the mistake: the
    // reason shown is the first reading's that marks no keyword, else the plain one's.
    for mask in masks {
        let only: Vec<&str> =
            candidates.iter().enumerate().filter(|(k, _)| mask >> k & 1 == 1).map(|(_, c)| c.as_str()).collect();
        let (text, names) = mark_names(line, &only);
        match parse_plain(&text).and_then(|op| unmark(op, &names)) {
            Ok(read) => return Ok(read),
            Err(e) if !names.iter().any(|n| keyword(n)) => {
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

/// The words the text form itself reads, any case: never what a mistake is about when typed in
/// capitals (`parse_line`'s reasons).
const KEYWORDS: [&str; 40] = [
    "not",
    "researched",
    "complete",
    "completed",
    "if",
    "else",
    "while",
    "until",
    "done",
    "and",
    "or",
    "set",
    "speed",
    "pads",
    "load",
    "launch",
    "talents",
    "into",
    "this",
    "build",
    "buy",
    "land",
    "up",
    "to",
    "rank",
    "fund",
    "focus",
    "pick",
    "send",
    "science",
    "run",
    "assign",
    "processors",
    "research",
    "retire",
    "continue",
    "break",
    "breakpoint",
    "idle",
    "max",
];

/// An error read with marks, each mark written as its name again.
fn named(e: &str, names: &[String]) -> String {
    names.iter().enumerate().rev().fold(e.to_string(), |e, (k, n)| e.replace(&(MARK + k as u32).to_string(), n))
}

/// The capital names in `line` that could be variables, each once, in order.
fn caps_names(line: &str) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for w in line.split(|c: char| !(c.is_ascii_alphanumeric() || c == '_')) {
        let stem = match w.strip_suffix('x') {
            Some(s) if crate::modules::programs::variables::well_formed(s) => s,
            _ => w,
        };
        if crate::modules::programs::variables::well_formed(stem)
            && crate::modules::programs::variables::not_a_game_word(stem)
            && !out.iter().any(|o| o == stem)
        {
            out.push(stem.to_string());
        }
    }
    out
}

/// The first ALL-CAPS word in `line` that is a game name (a content row's id or name).
fn game_name_in_caps(line: &str) -> Option<String> {
    use crate::modules::programs::variables::{names_content, well_formed};
    line.split(|c: char| !(c.is_ascii_alphanumeric() || c == '_'))
        .find(|w| well_formed(w) && names_content(w))
        .map(str::to_string)
}

/// (472) Whether the capital word `n` starts the thing a yes-or-no or `completed` clause names
/// (`if AEGIS completed < 3`): a name written as shown there, not a try at a variable.
fn names_a_done_thing(line: &str, n: &str) -> bool {
    let words: Vec<&str> = line.split_whitespace().collect();
    let is = |w: &str, of: &[&str]| of.iter().any(|x| w.eq_ignore_ascii_case(x));
    words.split(|w| is(w, &["and", "or"])).any(|clause| {
        let after = clause.iter().skip_while(|w| **w != n).skip(1);
        let mut name = after.take_while(|w| w.chars().any(char::is_alphanumeric));
        name.any(|w| is(w, &["researched", "complete", "completed"]))
    })
}

/// Each of the capital names `only` in `line` as its mark, `MARK + k`; `NAMEx` (a repeat
/// count) keeps its `x`.
fn mark_names(line: &str, only: &[&str]) -> (String, Vec<String>) {
    let mut out = String::new();
    let mut names: Vec<String> = Vec::new();
    let mut word = String::new();
    let flush = |word: &mut String, out: &mut String, names: &mut Vec<String>| {
        let (stem, x) = match word.strip_suffix('x') {
            Some(s) if crate::modules::programs::variables::well_formed(s) => (s.to_string(), "x"),
            _ => (word.clone(), ""),
        };
        if only.contains(&stem.as_str()) {
            let k = names.iter().position(|n| *n == stem).unwrap_or_else(|| {
                names.push(stem.clone());
                names.len() - 1
            });
            out.push_str(&(MARK + k as u32).to_string());
            out.push_str(x);
        } else {
            out.push_str(word);
        }
        word.clear();
    };
    for ch in line.chars() {
        if ch.is_ascii_alphanumeric() || ch == '_' {
            word.push(ch);
        } else {
            flush(&mut word, &mut out, &mut names);
            out.push(ch);
        }
    }
    flush(&mut word, &mut out, &mut names);
    (out, names)
}

/// A line read with its names marked, the names put back: in a condition's clauses, and
/// the line's own number (`Entry.var`, held as 1 in the instruction).
fn unmark(mut op: Op, names: &[String]) -> Result<(Op, Option<String>), String> {
    let mut var = None;
    let left = |op: &Op| format!("{} doesn't read with a variable there", op_text(op));
    match &mut op {
        Op::If { when } | Op::ElseIf { when } | Op::While { when } => {
            for c in std::iter::once(&mut when.first).chain(when.rest.as_mut().map(|j| &mut j.clause)) {
                if let Reading::Variable { name } = &mut c.reading {
                    *name = name.parse::<u32>().ok().and_then(|n| marked(n, names)).ok_or("a bad variable")?;
                }
                if let Some(v) = c.modulo.and_then(|m| marked(m, names)) {
                    c.modulo_var = Some(v);
                    c.modulo = Some(1);
                }
                if c.value.floor_int() >= i64::from(MARK) && c.value == Fx::from_int(c.value.floor_int()) {
                    if let Some(v) = u32::try_from(c.value.floor_int()).ok().and_then(|n| marked(n, names)) {
                        c.var = Some(v);
                        c.value = Fx::ZERO;
                    }
                }
            }
        }
        Op::Command { count, .. } => {
            if let Some(v) = marked(*count, names) {
                var = Some(v);
                *count = 1;
            }
        }
        Op::Build { up_to: Some(n), .. } | Op::BuyLand { up_to: Some(n) } => {
            if let Some(v) = marked(*n, names) {
                var = Some(v);
                *n = 1;
            }
        }
        Op::Act { verb, amount, up_to, .. } => {
            if let Some(Amount::N(n)) = amount {
                if let Some(v) = marked(*n, names) {
                    var = Some(v);
                    // A stand-in `set_program` takes: `send science` steps from 0.
                    *n = if *verb == Verb::SendScience { 0 } else { 1 };
                }
            }
            // 466: a `fund` line's `up to` names its own.
            if let Some(UpTo::N(n)) = up_to {
                if let Some(v) = marked(*n, names) {
                    *up_to = Some(UpTo::Var(v));
                }
            }
        }
        _ => {}
    }
    // A mark left anywhere else: the name stood where no number goes.
    let text = op_text(&op);
    if names.iter().enumerate().any(|(k, _)| text.contains(&(MARK + k as u32).to_string())) {
        // (329) Every name's mark, not the first's alone: `named` would put a later one back.
        return Err((0..names.len()).fold(left(&op), |e, k| e.replace(&(MARK + k as u32).to_string(), "?")));
    }
    Ok((op, var))
}

/// (328) `SET <NAME> = <number | reading | NAME + N | NAME - N>`; `None` for a line of
/// another form (`set pads ...`).
fn set_line(line: &str) -> Result<Option<(Op, Option<String>)>, String> {
    let body = line.trim();
    let Some((first, rest)) = body.split_once(char::is_whitespace) else {
        return Ok(None);
    };
    if !first.eq_ignore_ascii_case("set") {
        return Ok(None);
    }
    let Some((name, right)) = rest.split_once('=') else {
        return Ok(None);
    };
    let var = name.trim();
    let game_name = |n: &str| format!("{n} is a name in the game, so it can't be a variable");
    if !crate::modules::programs::variables::well_formed(var) {
        // `set pads ...` and the like have no `=`; a lowercase name is a mistake.
        if var.chars().any(|c| c.is_ascii_lowercase()) && !var.contains(' ') {
            let upper = var.to_uppercase();
            // (329) Suggest the capitals only where they make a name (`x` to `X` doesn't).
            if crate::modules::programs::variables::well_formed(&upper) {
                return Err(format!("{var:?}: a variable's name is in capitals ({upper})"));
            }
            return Err(format!(
                "{var:?}: a variable's name is capital letters, digits and underscores, starting with a letter, \
                 at least two characters"
            ));
        }
        return Ok(None);
    }
    if !crate::modules::programs::variables::not_a_game_word(var) {
        return Err(game_name(var));
    }
    let right = right.trim();
    if right.is_empty() {
        return Err(format!("SET {var} = what? (a number, a reading, or {var} + N)"));
    }
    if let Ok(v) = Fx::parse(right) {
        return Ok(Some((Op::Set { var: var.to_string(), value: SetValue::Number(v) }, None)));
    }
    // `NAME + N`, `NAME - N`: only the variable itself (no general expressions); N a number
    // or a variable (the line's own number, `Entry.var`).
    if let Some(tail) = right.strip_prefix(var).filter(|t| t.trim_start().starts_with(['+', '-'])) {
        let t = tail.trim_start();
        let operand = t[1..].trim();
        let step = crate::modules::programs::variables::well_formed(operand);
        if step && !crate::modules::programs::variables::not_a_game_word(operand) {
            return Err(game_name(operand));
        }
        let n = if step {
            Fx::ZERO
        } else {
            Fx::parse(operand).map_err(|_| format!("{var} {} what? (a number or a variable)", &t[..1]))?
        };
        let value = if t.starts_with('+') { SetValue::Add(n) } else { SetValue::Sub(n) };
        return Ok(Some((Op::Set { var: var.to_string(), value }, step.then(|| operand.to_string()))));
    }
    if right.contains(['+', '*', '/']) || right.chars().skip(1).any(|c| c == '-') && right.contains(" - ") {
        return Err(format!("SET takes a number, a reading, or {var} + N / {var} - N: no other sums"));
    }
    if crate::modules::programs::variables::well_formed(right) {
        if !crate::modules::programs::variables::not_a_game_word(right) {
            return Err(game_name(right));
        }
        return Ok(Some((
            Op::Set { var: var.to_string(), value: SetValue::Reading(Reading::Variable { name: right.to_string() }) },
            None,
        )));
    }
    let mut words = words_of(right).join(" ");
    let pct = words.ends_with('%');
    if pct {
        words = words.trim_end_matches('%').trim().to_string();
    }
    let reading = reading_of(&words, pct)?;
    Ok(Some((Op::Set { var: var.to_string(), value: SetValue::Reading(reading) }, None)))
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
    // 374: `until done:` (the colon optional).
    if w.first() == Some(&"until") {
        return match w.as_slice() {
            ["until", "done"] | ["until", "done:"] | ["until", "done", ":"] => Ok(Op::UntilDone {}),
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
    // A command's name (or id), its repeat count first: `4x sell cloud compute`; one with
    // targets, its target after it (351): `promote titanium`.
    // 431: a Fund command's line may end `up to rank K` (`fund humanists up to rank 2`).
    let (cw, up_to_rank): (&[&str], Option<i32>) = match w.as_slice() {
        [head @ .., "up", "to", "rank", k] => {
            let k = k.replace('\u{2212}', "-");
            (head, Some(k.parse::<i32>().map_err(|_| format!("{k:?} isn't a whole number for a rank"))?))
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
    match command(&cw.join(" ")) {
        Ok(Some((c, target))) => return ranked(c, target, 1),
        Ok(None) => {}
        // `load pads 3`: the count's hint, below, says more than "no good".
        Err(_) if trailing_count(cw).is_some() => {}
        Err(why) => return Err(why),
    }
    if let Some((n, rest)) = lead_count(cw) {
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
            [b @ .., "up", "to", n] => Ok((b.join(" "), Some(count(n)?))),
            b => Ok((b.join(" "), None)),
        }
    };
    let op = match w.as_slice() {
        ["build", rest @ ..] => {
            let (b, n) = up_to(rest)?;
            Op::Build { building: building(&b)?, up_to: n }
        }
        ["buy", "land"] => Op::BuyLand { up_to: None },
        ["buy", "land", "up", "to", n] => Op::BuyLand { up_to: Some(count(n)?) },
        ["set", "pads", rest @ ..] => {
            let (g, n) = up_to(rest)?;
            let (g, n) = match n {
                Some(n) => (g, n),
                None => {
                    let (g, a) = tail_amount(rest);
                    match a {
                        Some(Amount::N(n)) => (g.join(" "), n),
                        _ => return Err("set pads <good> up to N".to_string()),
                    }
                }
            };
            act(Verb::SetPads, Some(good(&g)?.ok_or("set pads names one good")?), None, Some(Amount::N(n)))
        }
        ["run", rest @ ..] => {
            let (b, a) = tail_amount(rest);
            if a.is_none() {
                return Err("run <building> <N | all>".to_string());
            }
            act(Verb::Run, Some(building(&b.join(" "))?), None, a)
        }
        ["set", "mass", "driver", rest @ ..] => {
            act(Verb::SetMassDriver, Some(good(&rest.join(" "))?.ok_or("set mass driver <good>")?), None, None)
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
            let p = lookup(parts(), &rest.join(" "));
            act(Verb::Pick, Some(p.ok_or_else(|| format!("no \"Pick one\" option {:?}", rest.join(" ")))?), None, None)
        }
        ["send", "science", rest @ ..] => {
            let n = match rest {
                [n] => n.strip_suffix('%').unwrap_or(n),
                [n, "%"] => n,
                _ => return Err("send science <N>%".to_string()),
            };
            act(Verb::SendScience, None, None, Some(Amount::N(count(n)?)))
        }
        ["pay", "atlas"] => act(Verb::PayAtlas, None, None, None),
        ["pay", "atlas", rest @ ..] => {
            let n = match rest {
                [n] => n.strip_suffix('%').unwrap_or(n),
                [n, "%"] => n,
                _ => return Err("pay atlas [N%]".to_string()),
            };
            act(Verb::PayAtlas, None, None, Some(Amount::N(count(n)?)))
        }
        ["research", "cheapest"] => {
            act(Verb::Research, Some(crate::modules::programs::CHEAPEST.to_string()), None, None)
        }
        ["research", rest @ ..] => {
            let name = rest.join(" ");
            let item = research_named(&name);
            act(Verb::Research, Some(item.ok_or_else(|| format!("no research {name:?}"))?), None, None)
        }
        ["load", ..] => {
            return Err("load \"<program>\" into <tab letter | this> (or load pads, load talents)".to_string())
        }
        ["launch", ..] => return Err("launch pads [good]".to_string()),
        ["assign", "processors", rest @ ..] => {
            let (t, used) = tab_words(rest)?;
            let (left, a) = tail_amount(&rest[used..]);
            if !left.is_empty() || a.is_none() {
                return Err("assign processors <tab letter | this> <count | all>".to_string());
            }
            act(Verb::AssignProcessors, None, Some(t), a)
        }
        ["retire"] => act(Verb::Retire, None, None, None),
        // 359: `set speed 10x` (or `10`), `set speed pause`.
        ["set", "speed", rest @ ..] => {
            let n = match rest {
                ["pause"] => 0,
                [n, "x"] => count(n)?,
                [n] => count(n.strip_suffix(['x', '\u{d7}']).unwrap_or(n))?,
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
                [head @ .., "up", "to", n] => (head, Some(UpTo::N(count(n)?))),
                all => (all, None),
            };
            // 405: `max` the most a day.
            let (p, a) = match rest.split_last() {
                Some((&"max", head)) => (head.iter().map(|s| s.to_string()).collect(), Some(Amount::All)),
                _ => tail_amount(rest),
            };
            if a == Some(Amount::All) && rest.last() == Some(&"all") {
                return Err("fund <project> [N | max] [up to N]".to_string());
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
                    let res = lookup(content().resources.iter().map(|x| (&x.id, &x.name)), &tail);
                    let res = res.ok_or_else(|| {
                        let p = content().project(&id);
                        let (name, costs) = p.map_or((id.as_str(), String::new()), |p| {
                            (p.name.as_str(), crate::modules::programs::costs_words(p))
                        });
                        format!("no resource {tail:?} after {name}. {costs}")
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
/// an `unparsed` line), `header` (a variable's `NAME = value` line), `note` or `blank`
/// (dropped).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct TextLine {
    /// Its line in `entries` (none for a header or blank line).
    pub entry: Option<usize>,
    pub status: &'static str,
    pub reason: Option<String>,
    /// (401) An amber line's thing's own wait (`programs::thing_locked`, "requires 4
    /// shipments"), while the thing it names is locked: its name token's card's Locked line.
    /// 437: a `fund` line's project's too, whatever the line's status (405: it waits).
    pub requires: Option<String>,
    /// (466) What to warn of on a line that reads and runs (`programs::warning`).
    pub warning: Option<&'static str>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Parsed {
    /// The program the text makes: always one `set_program` takes on form
    /// (red lines are `unparsed`), unless it has too many lines.
    pub entries: Vec<Entry>,
    /// One per line of the text.
    pub lines: Vec<TextLine>,
    /// (328) The header lines' variables (`RESERVE = 3000`, before the first program line),
    /// each with its initial value: the client sets each (`set_variable`) before the lines.
    pub variables: Vec<(String, Fx)>,
}

fn clip(s: &str, max: usize) -> String {
    s.chars().take(max).collect()
}

/// Reads a program's text, each line checked as `set_program` would and
/// for what this run has unlocked.
pub fn parse(r: &Rules, g: &GameState, text: &str) -> Parsed {
    // 328: header lines first (blank lines and notes may sit among them); their variables
    // count as in the table while the lines below are read.
    let mut variables: Vec<(String, Fx)> = Vec::new();
    for raw in text.split('\n') {
        let body = raw.trim();
        if body.is_empty() || body.starts_with('#') {
            continue;
        }
        match header(body) {
            Some((n, v)) => match variables.iter_mut().find(|(m, _)| *m == n) {
                Some(x) => x.1 = v,
                None => variables.push((n, v)),
            },
            None => break,
        }
    }
    let table_before: BTreeMap<String, Fx> = g.career.variables.clone();
    let variables_known = |n: &str| table_before.contains_key(n);
    let with;
    let g = if variables.is_empty() {
        g
    } else {
        let mut h = g.clone();
        for (n, v) in &variables {
            h.career.variables.insert(n.clone(), *v);
            h.run.variables.entry(n.clone()).or_insert(*v);
        }
        with = h;
        &with
    };
    let mut in_head = !variables.is_empty();
    let max = r.p.programs.line_text_max;
    let mut entries: Vec<Entry> = Vec::new();
    let mut lines = Vec::new();
    // The block the last line leaves open.
    let mut block = programs::Block::default();
    let mut levels = Levels::default();
    for raw in text.split('\n') {
        let body = raw.trim();
        if body.is_empty() {
            lines.push(TextLine { entry: None, status: "blank", reason: None, requires: None, warning: None });
            continue;
        }
        if in_head && !body.starts_with('#') {
            match header(body) {
                // A name the table already holds stands; a new one must be one a variable may take.
                Some((n, _)) => {
                    // 329: a new name past a full table is red here, not refused at Apply.
                    let full = || {
                        let most = r.p.programs.variable_max;
                        let new = variables
                            .iter()
                            .position(|(m, _)| *m == n)
                            .map_or(0, |i| variables[..=i].iter().filter(|(m, _)| !variables_known(m)).count());
                        (table_before.len() + new > most).then(|| format!("at most {most} variables"))
                    };
                    let why = (!variables_known(&n))
                        .then(|| programs::variables::name_ok(r, &n).err().or_else(full))
                        .flatten();
                    let status = if why.is_some() { "red" } else { "header" };
                    lines.push(TextLine { entry: None, status, reason: why, requires: None, warning: None });
                    continue;
                }
                None => in_head = false,
            }
        }
        // The depth the indent writes, and the most of it the line can hold here.
        let written = levels.depth(raw);
        let depth = written.min(block.deepest()).min(u8::MAX as usize) as u8;
        let (op, var, status, reason) = if let Some(note) = body.strip_prefix('#') {
            (Op::Note { text: clip(note.trim(), max) }, None, "note", None)
        } else {
            let read = parse_line(body).and_then(|(op, var)| {
                let e = Entry { op, depth: written.min(u8::MAX as usize) as u8, var };
                programs::check_line(r, g, &e, &block).map(|_| (e.op, e.var))
            });
            match read {
                Ok((op, var)) => {
                    let why = programs::locked(r, g, &Entry { op: op.clone(), depth, var: var.clone() });
                    let status = if why.is_some() { "amber" } else { "ok" };
                    (op, var, status, why)
                }
                // An indent it can't hold stays in the text, so the line
                // reads back as it was written.
                Err(why) => {
                    let lead = "  ".repeat(written - depth as usize);
                    (Op::Unparsed { text: clip(&format!("{lead}{body}"), max) }, None, "red", Some(why))
                }
            }
        };
        // Text past the most a line holds is cut: said, in red.
        let held = match &op {
            Op::Note { text } | Op::Unparsed { text } => text.chars().count(),
            _ => 0,
        };
        let written = body.strip_prefix('#').map_or(body.chars().count(), |n| n.trim().chars().count());
        let (status, reason) = if held == max && written > max {
            ("red", Some(reason.map_or(String::new(), |r| format!("{r}; ")) + &format!("cut to {max} characters")))
        } else {
            (status, reason)
        };
        let e = Entry { op, depth, var };
        // 437: a `fund` line too, which its project never turns amber (405: it waits).
        let fund = matches!(e.op, Op::Act { verb: Verb::Fund, .. });
        let requires = (status == "amber" || fund).then(|| programs::thing_locked(r, g, &e)).flatten();
        lines.push(TextLine { entry: Some(entries.len()), status, reason, requires, warning: None });
        block = block.after(&e);
        entries.push(e);
        if let Some(l) = lines.last_mut() {
            l.warning = programs::warning(&entries, entries.len() - 1);
        }
    }
    // Lines past the most a program holds: red (set_program refuses the whole).
    let most = r.p.programs.max_entries;
    for l in lines.iter_mut().filter(|l| l.entry.is_some_and(|e| e >= most)) {
        l.status = "red";
        l.reason = Some(format!("at most {most} lines in a program"));
    }
    Parsed { entries, lines, variables }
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
    let at = *lines.get(cursor)?;
    let lead = |l: &str| l.len() - l.trim_start().len();
    // Indents compare by width as `Levels` reads them (a tab is 2), not by bytes (322).
    let width =
        |l: &str| -> usize { l.chars().take_while(|c| c.is_whitespace()).map(|c| if c == '\t' { 2 } else { 1 }).sum() };
    let next = lines[cursor + 1..].iter().find(|l| !l.trim().is_empty());
    let before = parse(r, g, text).entries;
    let mut indent = at[..lead(at)].to_string();
    loop {
        // An else never takes body lines below the cursor into its own.
        if next.is_none_or(|l| width(l) <= width(&indent)) {
            let mut with = lines.clone();
            let line = format!("{indent}{what}");
            with.insert(cursor + 1, &line);
            let after = parse(r, g, &with.join("\n"));
            let new = &after.lines[cursor + 1];
            // Every other line reads as before: the same line at the same depth.
            if let Some(k) = new.entry.filter(|_| new.status != "red") {
                let mut rest = after.entries.clone();
                rest.remove(k);
                if rest == before {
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
    let lead = &at[..at.len() - at.trim_start().len()];
    let deeper = if parse_line(at.trim()).is_ok_and(|(op, _)| op.opens_block()) { "  " } else { "" };
    let line = format!("{lead}{deeper}break");
    lines.insert(cursor + 1, &line);
    parse(r, g, &lines.join("\n")).lines[cursor + 1].status != "red"
}

/// Why an `unparsed` line doesn't read now: `depth` as it is held, `block`
/// the one the line above leaves open.
pub fn unparsed_reason(r: &Rules, g: &GameState, text: &str, depth: u8, block: &programs::Block) -> String {
    // A kept indent (one the line couldn't hold) is the reason: two spaces a level.
    let kept = text.len() - text.trim_start().len();
    let depth = (depth as usize + kept.div_ceil(2)).min(u8::MAX as usize) as u8;
    match parse_line(text.trim()).and_then(|(op, var)| programs::check_line(r, g, &Entry { op, depth, var }, block)) {
        Err(why) => why,
        Ok(()) => "reads now, where it stands: edit it to keep it".to_string(),
    }
}
