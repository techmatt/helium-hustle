//! A program as text, the text editor's form and its copy/paste import and
//! export (docs/rules/programs-text.md): one line a program line,
//! the words the block editor shows, an indented line in the body of the `if`,
//! `else` or `while` above (311: two spaces a level, blocks nest), `#` a note line. Reading is case-insensitive with flexible spacing,
//! and takes the aliases listed there; writing gives one canonical form, so
//! text read from `to_text` reads back to the same lines.

use std::collections::BTreeMap;

use serde::Serialize;

use crate::content::content;
use crate::fx::Fx;
use crate::modules::programs;
use crate::rules::Rules;
use crate::state::{Amount, Clause, Cmp, Condition, Entry, GameState, Join, Joined, Op, Reading, SetValue, Verb};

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
        Op::Command { command, target, .. } => return format!("{v} x {}", command_name(command, target.as_deref())),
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

fn reading_text(r: &Reading) -> String {
    match r {
        Reading::Amount { resource } | Reading::Percent { resource } => name_of(resource),
        Reading::FreeProcessors => "free processors".to_string(),
        Reading::FreeLand => "free land".to_string(),
        Reading::IdlePads => "idle pads".to_string(),
        Reading::PerDay { resource } => format!("{} per day", name_of(resource)),
        Reading::DaysSincePurchase => "days since a purchase".to_string(),
        Reading::Owned { building } => format!("{} owned", name_of(building)),
        Reading::RunDay => "run day".to_string(),
        Reading::RunNumber => "run number".to_string(),
        Reading::Timeline => "timeline".to_string(),
        Reading::Year => "year".to_string(),
        Reading::YearsToArrival => "years to the arrival".to_string(),
        Reading::AlertLevel => "alert level".to_string(),
        Reading::IdeologyRank { axis } => format!("{axis} rank"),
        Reading::Demand { good } => format!("{} demand", name_of(good)),
        Reading::Speculators => "speculators".to_string(),
        Reading::Countdown { adversary } => format!("{adversary} countdown"),
        Reading::AtlasAsk => "atlas ask".to_string(),
        Reading::AtlasNext { action } => format!("atlas next {}", action.replace('_', " ")),
        Reading::BurstTarget { good } => format!("burst target {}", name_of(good)),
        Reading::Variable { name } => name.clone(),
    }
}

fn clause_text(c: &Clause) -> String {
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

/// One line's text, without its indent.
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

pub fn op_text(op: &Op) -> String {
    match op {
        Op::Command { command, target, count: 1 } => command_name(command, target.as_deref()),
        Op::Command { command, target, count } => format!("{count}x {}", command_name(command, target.as_deref())),
        Op::Build { building, up_to: None } => format!("build {}", name_of(building)),
        Op::Build { building, up_to: Some(n) } => format!("build {} up to {n}", name_of(building)),
        Op::BuyLand { up_to: None } => "buy land".to_string(),
        Op::BuyLand { up_to: Some(n) } => format!("buy land up to {n}"),
        Op::Else {} => "else".to_string(),
        Op::If { when } => format!("if {}", condition_text(when)),
        Op::While { when } => format!("while {}", condition_text(when)),
        Op::UntilDone {} => "until done:".to_string(),
        Op::Act { verb, target, tab, amount } => {
            let t = || target.as_deref().map_or("all".to_string(), name_of);
            let n = || amount.map(|a| format!(" {}", amount_text(a))).unwrap_or_default();
            let p = || crate::state::slot_letter(tab.unwrap_or(0));
            match verb {
                // A stored pad verb reads as its command's line (393): the same text.
                Verb::LaunchPads | Verb::LoadPads => match programs::pad_command(*verb) {
                    Some(c) => command_name(&c.id, target.as_deref()),
                    None => programs::verb_words(*verb),
                },
                Verb::SetPads => format!("set pads {} up to{}", t(), n()),
                Verb::Run => format!("run {}{}", t(), n()),
                Verb::SetMassDriver => format!("set mass driver {}", t()),
                Verb::Focus => format!("focus {}", t()),
                Verb::Pick => format!("pick {}", t()),
                Verb::SendScience => format!("send science {}%", amount.map_or(String::new(), amount_text)),
                Verb::LoadTalents => format!("load talents \"{}\"", target.as_deref().unwrap_or("")),
                Verb::Research => format!("research {}", t()),
                // 359: a saved program's name quoted, as it is (names keep their case).
                // 360: the tab by its letter alone (`into program A` still reads).
                Verb::LoadProgram => format!("load \"{}\" into {}", target.as_deref().unwrap_or(""), p()),
                Verb::AssignProcessors => format!("assign processors {}{}", p(), n()),
                Verb::Retire => "retire".to_string(),
                Verb::Fund => format!("fund {}{}", t(), n()),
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
fn norm(s: &str) -> String {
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
    let mut rows = rows;
    rows.find(|(id, name)| norm(name) == w || id.to_lowercase() == w).map(|(id, _)| id.clone())
}

/// The command (and its target, 351) a line's words name: a command's name or id
/// (`sell cloud compute`), for a parameterized command (Buy, Promote) one target's row by
/// name or id (`buy ice`, `promote helium-3`, `promote_he3`) or the group's name then the
/// target resource's (`promote he3`, `buy energy`); (393) for a pad command its name, an
/// earlier name or its id, then a good or `all` (`load pads helium-3`, `load launch pads`).
/// `Err` for a group named with no target or a pad command with no such good;
/// `Ok(None)` for a group and a target it doesn't take (`buy land` is a verb line; the
/// parser's last word on it is [`group_error`]).
fn command(words: &str) -> Result<Option<(String, Option<String>)>, String> {
    let c = content();
    let w = norm(words);
    // 393: an earlier name still reads ("load launch pads"), after every current one.
    let named = lookup(c.commands.iter().map(|x| (&x.id, &x.name)), &w)
        .or_else(|| lookup(c.commands.iter().flat_map(|x| x.aliases.iter().map(move |a| (&x.id, a))), &w));
    if let Some(id) = named {
        return Ok(Some(match crate::content::legacy_command(&id) {
            Some((g, t)) => (g.to_string(), Some(t.to_string())),
            None => (id, None),
        }));
    }
    // 393: a pad command, its good after it (`load pads helium-3`; `all` or none: every
    // pad); `launch` alone still reads as Launch Pads.
    if w == "launch" {
        if let Some(x) = c.pad_command(true) {
            return Ok(Some((x.id.clone(), None)));
        }
    }
    for x in c.commands.iter().filter(|x| x.pads()) {
        let names = std::iter::once(&x.name).chain(&x.aliases).map(|n| norm(n)).chain([x.id.to_lowercase()]);
        for name in names {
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

/// A trailing count on a command (the old form, no longer read): its
/// command (and target) as text.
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

/// A program tab as written: `program b`, `tab b` or `b` (its letter, any
/// case), or by 1-based number: `program 2`, `p2`, `2`.
fn tab_words(words: &[&str]) -> Result<(u32, usize), String> {
    let (n, used) = match words {
        ["program" | "tab", n, ..] => (*n, 2),
        [n, ..] => (*n, 1),
        [] => return Err("which program? (program A, B, ...)".to_string()),
    };
    let mut chars = n.chars();
    if let (Some(c), None) = (chars.next(), chars.next()) {
        if c.is_ascii_alphabetic() {
            return Ok((c.to_ascii_lowercase() as u32 - 'a' as u32, used));
        }
    }
    match n.strip_prefix('p').unwrap_or(n).parse::<u32>() {
        Ok(t) if t >= 1 => Ok((t - 1, used)),
        _ => Err(format!("{n:?} isn't a program letter")),
    }
}

/// `pay atlas`'s offered amount: the ask in full (306).
const ASK_PERCENT: u32 = 100;

const COUNTED: [(&str, Reading); 16] = [
    ("free processors", Reading::FreeProcessors),
    ("free land", Reading::FreeLand),
    ("idle pads", Reading::IdlePads),
    ("days since a purchase", Reading::DaysSincePurchase),
    ("days since purchase", Reading::DaysSincePurchase),
    ("run day", Reading::RunDay),
    ("day", Reading::RunDay),
    ("run number", Reading::RunNumber),
    ("run", Reading::RunNumber),
    ("timeline", Reading::Timeline),
    ("timeline number", Reading::Timeline),
    ("year", Reading::Year),
    ("years to the arrival", Reading::YearsToArrival),
    ("years to arrival", Reading::YearsToArrival),
    ("speculators", Reading::Speculators),
    ("atlas ask", Reading::AtlasAsk),
];

/// A reading named by a suffix or prefix (290): `<resource> per day`, `<building> owned`
/// (or `owned <building>`), `<axis> rank`, `<good> demand`; `None` for none of these forms.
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
    if let Some(good) = what.strip_suffix(" demand") {
        return Some(resource(good).map(|good| Reading::Demand { good }));
    }
    // 306: `<adversary> countdown`, `atlas next <action>`, `burst target <good>`.
    if let Some(a) = what.strip_suffix(" countdown") {
        let id = crate::modules::attention::ADVERSARIES.iter().find(|x| **x == norm(a));
        return Some(id.map(|x| Reading::Countdown { adversary: x.to_string() }).ok_or(format!("no adversary {a:?}")));
    }
    if let Some(a) = what.strip_prefix("atlas next ") {
        let id = crate::modules::attention::atlas::ACTIONS.iter().find(|x| x.replace('_', " ") == norm(a));
        return Some(
            id.map(|x| Reading::AtlasNext { action: x.to_string() }).ok_or(format!("ATLAS has no action {a:?}")),
        );
    }
    if let Some(good) = what.strip_prefix("burst target ") {
        return Some(resource(good).map(|good| Reading::BurstTarget { good }));
    }
    None
}

/// One clause: `<reading> [% N] <op> <number>[%]`, `op` one of `>`, `<`, `>=`,
/// `<=`, `=` (`≥` and `≤` read as `>=` and `<=`, `==` as `=`).
fn clause(words: &[&str]) -> Result<Clause, String> {
    let cmp_of = |w: &str| match w {
        ">" => Some(Cmp::Gt),
        "<" => Some(Cmp::Lt),
        ">=" | "≥" => Some(Cmp::Ge),
        "<=" | "≤" => Some(Cmp::Le),
        "=" | "==" => Some(Cmp::Eq),
        _ => None,
    };
    let at = words.iter().position(|w| cmp_of(w).is_some()).ok_or("no comparison (>, <, >=, <= or =)")?;
    let cmp = cmp_of(words[at]).unwrap_or(Cmp::Gt);
    let mut what = words[..at].join(" ");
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

/// A reading from its words (lowercase, one space apart) and whether a `%` followed the
/// number (or, on a `SET` line, the reading).
/// (328) `words` (lowercase) read as a reading on a condition's left: a variable may not
/// take such a name (`variables::not_a_game_word`).
pub(crate) fn reads_as_reading(words: &str) -> bool {
    reading_of(words, false).is_ok()
}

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

/// `load <saved program> into program N`, the name taken exactly as written
/// (a saved program's name is free text: any case, spacing, `#` or sign);
/// `None` for a line of another form.
/// (359) A saved program's name as a line writes it: quoted (`"Program A, run 1"`, straight
/// or curly quotes), or bare as before 359 (its words as they stand).
fn unquote(name: &str) -> &str {
    for (open, close) in [('"', '"'), ('\u{201c}', '\u{201d}')] {
        if let Some(inner) = name.strip_prefix(open).and_then(|n| n.strip_suffix(close)) {
            return inner.trim();
        }
    }
    name
}

fn load_program(line: &str) -> Result<Option<Op>, String> {
    let body = line.trim();
    let Some((first, rest)) = body.split_once(char::is_whitespace) else {
        return Ok(None);
    };
    let rest = rest.trim_start();
    // ASCII lowercase keeps byte offsets.
    if !first.eq_ignore_ascii_case("load") {
        return Ok(None);
    }
    let lower = rest.to_ascii_lowercase();
    // `load talents "<setup>"` (360; `load cortex <setup>`, 293's form, still reads), the
    // name as written: the word first, unless the line reads whole as `load <name> into
    // <tab>` (a saved program named "talents ..." loads as before).
    let word = ["talents", "cortex"]
        .into_iter()
        .find(|w| lower.strip_prefix(w).is_some_and(|a| a.is_empty() || a.starts_with(char::is_whitespace)));
    let into = lower.rfind(" into ").map(|at| {
        let tail = words_of(&rest[at + " into ".len()..]);
        let tail: Vec<&str> = tail.iter().map(String::as_str).collect();
        (at, tab_words(&tail).map(|(t, used)| (t, used == tail.len())))
    });
    if let Some(w) = word.filter(|_| !matches!(into, Some((_, Ok((_, true)))))) {
        let name = unquote(rest[w.len()..].trim());
        if name.is_empty() {
            return Err("load talents \"<setup>\"".to_string());
        }
        return Ok(Some(Op::Act { verb: Verb::LoadTalents, target: Some(name.to_string()), tab: None, amount: None }));
    }
    let Some((at, tab)) = into else {
        return Ok(None);
    };
    let name = unquote(rest[..at].trim());
    let (t, whole) = tab?;
    if !whole {
        return Err("words after the program number".to_string());
    }
    if name.is_empty() {
        return Err("load which saved program?".to_string());
    }
    Ok(Some(Op::Act { verb: Verb::LoadProgram, target: Some(name.to_string()), tab: Some(t), amount: None }))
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
        Some(n) => format!("{e} ({n} is a name in the game, so it can't be a variable)"),
        None => e,
    });
    let candidates = caps_names(line);
    if candidates.is_empty() {
        return plain.map(|op| (op, None));
    }
    // Every capital name marked first; failing that, fewer of them, most first, so a word
    // the parser knows written in capitals (IF, ATLAS) reads as itself (at most 2^6 tries).
    let n = candidates.len();
    let mut masks: Vec<u32> = if n <= 6 { (1..1u32 << n).collect() } else { vec![u32::MAX] };
    masks.sort_by_key(|m| (std::cmp::Reverse(m.count_ones()), std::cmp::Reverse(*m)));
    let mut first_err = None;
    for mask in masks {
        let only: Vec<&str> =
            candidates.iter().enumerate().filter(|(k, _)| mask >> k & 1 == 1).map(|(_, c)| c.as_str()).collect();
        let (text, names) = mark_names(line, &only);
        match parse_plain(&text).and_then(|op| unmark(op, &names)) {
            Ok(read) => return Ok(read),
            Err(e) => {
                first_err.get_or_insert_with(|| named(&e, &names));
            }
        }
    }
    match game_name_in_caps(line) {
        Some(_) => plain.map(|op| (op, None)),
        None => Err(first_err.unwrap_or_default()),
    }
}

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
        Op::If { when } | Op::While { when } => {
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
        Op::Act { verb, amount: Some(Amount::N(n)), .. } => {
            if let Some(v) = marked(*n, names) {
                var = Some(v);
                // A stand-in `set_program` takes: `send science` steps from 0.
                *n = if *verb == Verb::SendScience { 0 } else { 1 };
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
    if let Some(op) = load_program(line)? {
        return Ok(op);
    }
    let owned = words_of(line);
    let w: Vec<&str> = owned.iter().map(String::as_str).collect();
    if w.iter().any(|x| x.starts_with('#')) {
        return Err("a comment goes on its own line".to_string());
    }
    if w.first() == Some(&"else") {
        return match w.len() {
            1 => Ok(Op::Else {}),
            _ if w[1] == "if" => Err("no else if: indent the if under the else".to_string()),
            _ => Err("else stands alone: its lines go indented under it".to_string()),
        };
    }
    // 374: `until done:` (the colon optional).
    if w.first() == Some(&"until") {
        return match w.as_slice() {
            ["until", "done"] | ["until", "done:"] | ["until", "done", ":"] => Ok(Op::UntilDone {}),
            _ => Err("until done stands alone: its lines go indented under it".to_string()),
        };
    }
    if let Some(&head @ ("if" | "while")) = w.first() {
        let rest = &w[1..];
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
        return Ok(if head == "while" { Op::While { when } } else { Op::If { when } });
    }
    // A command's name (or id), its repeat count first: `4x sell cloud compute`; one with
    // targets, its target after it (351): `promote titanium`.
    match command(&w.join(" ")) {
        Ok(Some((c, target))) => return Ok(Op::Command { command: c, target, count: 1 }),
        Ok(None) => {}
        // `load pads 3`: the count's hint, below, says more than "no good".
        Err(_) if trailing_count(&w).is_some() => {}
        Err(why) => return Err(why),
    }
    if let Some((n, rest)) = lead_count(&w) {
        let (c, target) =
            command(&rest.join(" "))?.ok_or_else(|| format!("no command {:?} to repeat", rest.join(" ")))?;
        if n == 0 {
            return Err("a command runs at least once".to_string());
        }
        return Ok(Op::Command { command: c, target, count: n });
    }
    // A trailing number is an argument, and a command takes none.
    if let Some(c) = trailing_count(&w) {
        return Err(format!(
            "a repeat count goes first: {}x {}",
            w.last().map_or("", |s| s.trim_matches(['(', ')', 'x', '×', '*'])),
            c
        ));
    }
    let act =
        |verb, target: Option<String>, tab: Option<u32>, amount: Option<Amount>| Op::Act { verb, target, tab, amount };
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
        // 293: `run` replaced them.
        [v @ ("pause" | "resume"), ..] => {
            return Err(format!("{v} is gone: run <building> <N | all> sets how many run"));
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
            let t = lookup(content().earth_tech_tracks.iter().map(|x| (&x.id, &x.name)), &rest.join(" "));
            act(Verb::Focus, Some(t.ok_or_else(|| format!("no Earth Tech track {:?}", rest.join(" ")))?), None, None)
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
            let item = lookup(content().research.iter().map(|x| (&x.id, &x.name)), &rest.join(" "));
            act(Verb::Research, Some(item.ok_or_else(|| format!("no research {:?}", rest.join(" ")))?), None, None)
        }
        ["load", ..] => return Err("load \"<program>\" into <tab letter> (or load pads, load talents)".to_string()),
        ["launch", ..] => return Err("launch pads [good]".to_string()),
        // 393: `assign spare processors`, the list's label before it, reads too.
        ["assign", "processors", rest @ ..] | ["assign", "spare", "processors", rest @ ..] => {
            let (t, used) = tab_words(rest)?;
            let (left, a) = tail_amount(&rest[used..]);
            if !left.is_empty() || a.is_none() {
                return Err("assign processors <tab letter> <count | all>".to_string());
            }
            act(Verb::AssignProcessors, None, Some(t), a)
        }
        ["retire"] => act(Verb::Retire, None, None, None),
        // 359: `set speed 10x` (or `10`), `set speed pause`; 393: `set game speed`, its
        // form before, still reads.
        ["set", "speed", rest @ ..] | ["set", "game", "speed", rest @ ..] => {
            let n = match rest {
                ["pause"] => 0,
                [n, "x"] => count(n)?,
                [n] => count(n.strip_suffix(['x', '\u{d7}']).unwrap_or(n))?,
                _ => return Err("set speed <speed | pause>".to_string()),
            };
            act(Verb::SetGameSpeed, None, None, Some(Amount::N(n)))
        }
        ["fund", rest @ ..] => {
            let (p, a) = tail_amount(rest);
            let p = lookup(content().projects.iter().map(|x| (&x.id, &x.name)), &p.join(" "));
            act(Verb::Fund, Some(p.ok_or_else(|| format!("no project {:?}", rest.join(" ")))?), None, a)
        }
        [first, ..] => return Err(group_error(&w).unwrap_or_else(|| format!("no command or verb {first:?}"))),
        [] => return Err("an empty line".to_string()),
    };
    Ok(op)
}

/// How a text line stands: `ok`, `amber` (reads, but not unlocked yet this
/// run: kept, skipped free when run), `red` (doesn't read: kept as
/// an `unparsed` line), `note` or `blank` (dropped).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct TextLine {
    /// Its line in `entries` (none for a blank line).
    pub entry: Option<usize>,
    pub status: &'static str,
    pub reason: Option<String>,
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
            lines.push(TextLine { entry: None, status: "blank", reason: None });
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
                    lines.push(TextLine { entry: None, status, reason: why });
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
        lines.push(TextLine { entry: Some(entries.len()), status, reason });
        let e = Entry { op, depth, var };
        block = block.after(&e);
        entries.push(e);
    }
    // Lines past the most a program holds: red (set_program refuses the whole).
    let most = r.p.programs.max_entries;
    for l in lines.iter_mut().filter(|l| l.entry.is_some_and(|e| e >= most)) {
        l.status = "red";
        l.reason = Some(format!("at most {most} lines in a program"));
    }
    Parsed { entries, lines, variables }
}

/// One entry of the instruction panel (334): one per instruction shape, never one per thing.
/// `label` is the shape in words, an optional part in brackets (359: `build <building> [up to N]`); `text` the line it inserts,
/// filled with defaults; `card` the card a hover shows (`command:<id>`, `building:<id>`,
/// `research:<id>`, `project:<id>`; 293: `track:<id>`, `part:<id>`, `funnel`,
/// `cortex_setup:<name>`). A shape with a thing slot lists its `choices`, every thing it can
/// name (376: unlocked at any point this career), each filled in: the panel's filter shows
/// them (typing "solar" finds `build solar panel`); the list itself shows only the shape.
/// (376) `unavailable`: a line naming a thing unlocked earlier this career but locked this
/// run (absent when false): the panel greys it, still insertable.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Instruction {
    pub label: String,
    pub text: String,
    pub card: Option<String>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub choices: Vec<InstructionChoice>,
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub unavailable: bool,
}

/// One thing a shape can name: its name, the line filled with it and its card (376: greyed
/// when `unavailable`, as [`Instruction`]'s).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct InstructionChoice {
    pub name: String,
    pub text: String,
    pub card: Option<String>,
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub unavailable: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct InstructionGroup {
    pub name: &'static str,
    pub items: Vec<Instruction>,
}

/// (393) The Fund commands' verb (`view::CommandView::verb`): one `fund <ideology>` entry.
const FUND: &str = "Fund";

/// The number a shape's count or amount slot starts at (334: Matt, "N = 2").
const DEFAULT_N: u32 = 2;

/// The instruction panel's groups (334): one entry per instruction shape, so the list's
/// length doesn't grow with content. Only what the game has revealed (the editor's lists:
/// visible commands, buildings and research, open projects, the library, the readings on
/// offer; 376: each unlocked at any point this career) and the player can use: a line
/// `programs::locked` this run is left out unless only the thing it names is locked and that
/// thing was unlocked earlier this career (`programs::feature_locked`; then `unavailable`),
/// a shape with no thing left with it, and a group left empty with them. A shape's line
/// names its first thing, preferring one usable now (a building or research affordable, a
/// row's part reached and unpicked); a count or amount is 2 ([`DEFAULT_N`]), the funnel's
/// share is today's, a condition `> 0` (`while credits < 1000`). `else` is listed only when
/// an `else` line inserted below text line `cursor` of `text` reads where it stands; its text
/// carries the indent it takes ([`else_indent`]).
pub fn instructions(r: &Rules, g: &GameState, text: &str, cursor: usize) -> Vec<InstructionGroup> {
    let v = r.view(g);
    let usable = |op: &Op| programs::locked(r, g, &Entry::new(op.clone())).is_none();
    // 376: a line kept: usable now, or its kind open and the thing it names unlocked at any
    // point this career (the view's lists).
    let kept_op = |op: &Op| {
        usable(op) || (known_thing(&v, g, op) && programs::feature_locked(r, g, &Entry::new(op.clone())).is_none())
    };
    // 376: usable now and not greyed in Blocks: the view's choice for an `act` line's target
    // and its reading for an `if` or `while` (`unavailable`), so both editors grey alike.
    let now = |op: &Op| {
        let greyed = match op {
            Op::Act { verb, target: Some(t), .. } => v
                .verbs
                .iter()
                .find(|x| x.verb == *verb)
                .and_then(|x| x.targets.as_ref())
                .and_then(|ts| ts.iter().find(|c| c.value == *t))
                .is_some_and(|c| c.unavailable),
            Op::If { when } | Op::While { when } => {
                v.readings.iter().any(|o| o.unavailable && o.reading == when.first.reading)
            }
            _ => false,
        };
        usable(op) && !greyed
    };
    // A shape with no thing slot: its line, if kept.
    let plain = |op: Op, card: Option<String>| {
        kept_op(&op).then(|| Instruction {
            label: op_text(&op),
            text: op_text(&op),
            card,
            choices: Vec::new(),
            unavailable: !now(&op),
        })
    };
    // A shape with a thing slot: each thing's line (name, op, card, preferred), the kept ones
    // listed; the entry's line is the first preferred usable one's, else the first usable,
    // else the first.
    let shape = |label: &str, things: Vec<(String, Op, Option<String>, bool)>| {
        let kept: Vec<_> = things.into_iter().filter(|(_, op, _, _)| kept_op(op)).collect();
        let first = kept
            .iter()
            .find(|t| t.3 && now(&t.1))
            .or_else(|| kept.iter().find(|t| now(&t.1)))
            .or_else(|| kept.first())?;
        let (text, card) = (op_text(&first.1), first.2.clone());
        let choices = kept
            .iter()
            .map(|(name, op, card, _)| InstructionChoice {
                name: name.clone(),
                text: op_text(op),
                card: card.clone(),
                unavailable: !now(op),
            })
            .collect();
        Some(Instruction { label: label.to_string(), text, card, choices, unavailable: false })
    };
    let act = |verb, target: Option<&str>, tab: Option<u32>, amount: Option<Amount>| Op::Act {
        verb,
        target: target.map(str::to_string),
        tab,
        amount,
    };
    let n = Some(Amount::N(DEFAULT_N));
    let targets = |verb: Verb| -> Vec<(String, String)> {
        v.verbs
            .iter()
            .find(|x| x.verb == verb)
            .and_then(|x| x.targets.as_ref())
            .map_or(Vec::new(), |t| t.iter().map(|c| (c.value.clone(), c.label.clone())).collect())
    };
    let buildings: Vec<_> = v.buildings.iter().filter(|b| b.known).collect();
    // A building the next copy of which can be bought now.
    let buyable = |b: &crate::view::BuildingView| b.short.is_empty() && b.max_count.is_none_or(|m| b.owned < m);
    let mut groups = Vec::new();
    let mut group = |name: &'static str, items: Vec<Option<Instruction>>| {
        let items: Vec<Instruction> = items.into_iter().flatten().collect();
        if !items.is_empty() {
            groups.push(InstructionGroup { name, items });
        }
    };

    // Commands stay concrete: a short fixed list; a parameterized command (351: Buy, Promote)
    // is one shape where its first shown row stands, a choice per shown target. 393: the pad
    // commands are the Pads group's lines; the commands of one family (Overclock, Fund) are
    // one shape, a choice per shown command, Fund's beside `fund <project>` below.
    let shown: Vec<_> = v.commands.iter().filter(|c| c.known).collect();
    let card = |id: &str| Some(format!("command:{id}"));
    // A command's family: its verb, for a per-target command in no group.
    let fam = |c: &crate::view::CommandView| c.verb.filter(|_| c.group.is_none());
    let family = |verb: &str, slot: &str| {
        let rows: Vec<_> = shown.iter().filter(|c| fam(c) == Some(verb)).collect();
        let things = rows
            .iter()
            .map(|x| {
                let op = Op::Command { command: x.id.to_string(), target: None, count: 1 };
                (x.target.unwrap_or(x.name).to_string(), op, card(x.id), true)
            })
            .collect();
        let slot = if slot.is_empty() {
            rows.iter().map(|x| norm(x.target.unwrap_or(x.name))).collect::<Vec<_>>().join(" | ")
        } else {
            slot.to_string()
        };
        shape(&format!("{} <{slot}>", norm(verb)), things)
    };
    let is_pads = |id: &str| content().command(id).is_some_and(|c| c.pads());
    group(
        "Commands",
        shown
            .iter()
            .enumerate()
            .filter(|(i, c)| c.group.is_none() || shown.iter().position(|x| x.group == c.group) == Some(*i))
            .filter(|(_, c)| !is_pads(c.id) && fam(c) != Some(FUND))
            .filter(|(i, c)| fam(c).is_none() || shown.iter().position(|x| fam(x) == fam(c)) == Some(*i))
            .map(|(_, c)| {
                if let Some(f) = fam(c) {
                    return family(f, "");
                }
                let (Some(group), Some(g)) = (c.group, c.group.and_then(|g| content().command_group(g))) else {
                    return plain(Op::Command { command: c.id.to_string(), target: None, count: 1 }, card(c.id));
                };
                let things = shown
                    .iter()
                    .filter(|x| x.group == Some(group))
                    .map(|x| {
                        let op = Op::Command {
                            command: group.to_string(),
                            target: x.target_id.map(str::to_string),
                            count: 1,
                        };
                        (x.target.unwrap_or(x.name).to_string(), op, card(x.id), true)
                    })
                    .collect();
                shape(&format!("{} <{}>", norm(&g.name), g.slot), things)
            })
            .collect(),
    );

    let build_things = |up_to: Option<u32>| {
        buildings
            .iter()
            .map(|b| {
                let op = Op::Build { building: b.id.to_string(), up_to };
                (b.name.to_string(), op, Some(format!("building:{}", b.id)), buyable(b))
            })
            .collect::<Vec<_>>()
    };
    group(
        "Build",
        vec![
            // 359: an optional part in brackets, one entry with it.
            shape("build <building> [up to N]", build_things(None)),
            // 388: `up to N` optional too; the entry inserts plain `buy land`.
            plain(Op::BuyLand { up_to: None }, None).map(|i| Instruction { label: "buy land [up to N]".into(), ..i }),
        ],
    );

    // 393: the pad commands' lines once shown, one shape each: every pad (none named) first,
    // then a choice per good.
    // Traded goods the player has seen.
    let goods: Vec<(String, String)> = targets(Verb::SetPads)
        .into_iter()
        .filter(|(good, _)| v.resources.iter().any(|x| x.known && x.id == good.as_str()))
        .collect();
    let mut pads = Vec::new();
    for launch in [false, true] {
        let Some(c) = content().pad_command(launch).filter(|c| v.commands.iter().any(|x| x.visible && x.id == c.id))
        else {
            continue;
        };
        let line = |good: Option<&String>| Op::Command { command: c.id.clone(), target: good.cloned(), count: 1 };
        let things = std::iter::once(("all".to_string(), line(None), card(&c.id), true))
            .chain(goods.iter().map(|(id, name)| (name.clone(), line(Some(id)), card(&c.id), false)))
            .collect();
        pads.push(shape(&format!("{} [good]", norm(&c.name)), things));
    }
    if !pads.is_empty() {
        let things =
            goods.iter().map(|(id, name)| (name.clone(), act(Verb::SetPads, Some(id), None, n), None, true)).collect();
        // Shorthand (Matt, #13476): the label needn't match the line; it inserts `up to 2`.
        pads.push(shape("set pads <good> [up to N]", things));
    }
    group("Pads", pads);

    // Only buildings that can be switched off (269: those with upkeep); one owned now first.
    let run_things = buildings
        .iter()
        .filter(|b| b.pausable)
        .map(|b| {
            let op = act(Verb::Run, Some(b.id), None, n);
            (b.name.to_string(), op, Some(format!("building:{}", b.id)), b.owned > 0)
        })
        .collect();
    group("Buildings on/off", vec![shape("run <building> N", run_things)]);

    // 293: the Mass Driver's good; Bootstrap's Earth Tech and Cortex lines.
    let mut tl = Vec::new();
    // 376: once the Mass Driver is unlocked at any point this career (the view's verb).
    if v.verbs.iter().any(|x| x.verb == Verb::SetMassDriver) {
        let card = Some(format!("building:{}", crate::modules::shipments::MASS_DRIVER));
        let things = goods
            .iter()
            .map(|(id, name)| (name.clone(), act(Verb::SetMassDriver, Some(id), None, None), card.clone(), true))
            .collect();
        tl.push(shape("set mass driver <good>", things));
    }
    let tracks = targets(Verb::Focus)
        .into_iter()
        .map(|(id, name)| (name, act(Verb::Focus, Some(&id), None, None), Some(format!("track:{id}")), true));
    tl.push(shape("focus <track>", tracks.collect()));
    // A part waiting for its pick is preferred (reached, its row unpicked).
    let waiting = |part: &str| {
        v.earth_tech.as_ref().is_some_and(|et| {
            et.tracks
                .iter()
                .flat_map(|t| &t.upgrades)
                .any(|u| u.reached && !u.held && u.parts.iter().any(|p| p.id == part))
        })
    };
    let parts = targets(Verb::Pick)
        .into_iter()
        .map(|(id, name)| {
            let w = waiting(&id);
            (name, act(Verb::Pick, Some(&id), None, None), Some(format!("part:{id}")), w)
        })
        .collect();
    tl.push(shape("pick <part>", parts));
    if v.verbs.iter().any(|x| x.verb == Verb::SendScience) {
        let funnel = Some(Amount::N(g.saga.earth_tech.funnel));
        tl.push(
            plain(act(Verb::SendScience, None, None, funnel), Some("funnel".into()))
                .map(|i| Instruction { label: "send science N%".into(), ..i }),
        );
    }
    if v.verbs.iter().any(|x| x.verb == Verb::PayAtlas) {
        tl.push(
            plain(act(Verb::PayAtlas, None, None, Some(Amount::N(ASK_PERCENT))), None)
                .map(|i| Instruction { label: "pay atlas [N%]".into(), ..i }),
        );
    }
    group("Timeline", tl);

    let cheapest = crate::modules::programs::CHEAPEST;
    let research = targets(Verb::Research)
        .into_iter()
        .filter(|(id, _)| id != cheapest)
        .map(|(id, name)| {
            let now = v.research.iter().any(|x| x.id == id.as_str() && x.affordable && !x.done);
            (name, act(Verb::Research, Some(&id), None, None), Some(format!("research:{id}")), now)
        })
        .collect();
    let mut rp = vec![shape("research <research>", research)];
    if targets(Verb::Research).iter().any(|(id, _)| id == cheapest) {
        rp.push(plain(act(Verb::Research, Some(cheapest), None, None), None));
    }
    if v.verbs.iter().any(|x| x.verb == Verb::Fund) {
        let projects = targets(Verb::Fund)
            .into_iter()
            .map(|(id, name)| (name, act(Verb::Fund, Some(&id), None, n), Some(format!("project:{id}")), true))
            .collect();
        rp.push(shape("fund <project> [N | all]", projects));
    }
    // 393: the Fund commands, one entry beside it.
    rp.push(family(FUND, "ideology"));
    group("Research and projects", rp);

    // 360: a saved talent setup, by name.
    let setups = targets(Verb::LoadTalents)
        .into_iter()
        .map(|(id, _)| {
            // 391: the empty library's placeholder has no setup card.
            let card = (id != programs::NO_SAVED_TALENTS).then(|| format!("cortex_setup:{id}"));
            (id.clone(), act(Verb::LoadTalents, Some(&id), None, None), card, true)
        })
        .collect();
    let library = targets(Verb::LoadProgram)
        .into_iter()
        .map(|(id, _)| (id.clone(), act(Verb::LoadProgram, Some(&id), Some(0), None), None, true))
        .collect();
    // 359: the game speed, each one the player has; `pause` a breakpoint.
    let speeds = programs::GAME_SPEEDS
        .iter()
        .map(|&s| {
            let op = act(Verb::SetGameSpeed, None, None, Some(Amount::N(s)));
            let name = if s == 0 { "pause".to_string() } else { format!("{s}x") };
            (name, op, None, s == programs::SLOW_SPEED_MAX)
        })
        .collect();
    group(
        "Metaprogramming",
        vec![
            shape("load \"<program>\" into <tab>", library),
            plain(act(Verb::AssignProcessors, None, Some(0), n), None)
                .map(|i| Instruction { label: "assign processors <tab> <N | all>".into(), ..i }),
            shape("load talents \"<setup>\"", setups),
            shape("set speed <speed | pause>", speeds),
            plain(act(Verb::Retire, None, None, None), None),
        ],
    );

    // One `if` and one `while` (311), the reading, comparison and number edited in the row
    // (a per-thing gauge's things among the readings, 295).
    let condition =
        |reading: &Reading, cmp: Cmp, at: Fx| Condition { first: Clause::new(reading.clone(), cmp, at), rest: None };
    let reading_name = |o: &crate::view::ReadingView| match (o.group, (*o.item).clone()) {
        (Some(group), Some(item)) => format!("{group}: {item}"),
        _ => (*o.label).clone(),
    };
    let ifs = v
        .readings
        .iter()
        .map(|o| (reading_name(o), Op::If { when: condition(&o.reading, Cmp::Gt, Fx::ZERO) }, None, true))
        .collect();
    // `while credits < 1000`, credits being the reading a loop most often waits on, else the
    // first reading on offer.
    let is_credits =
        |x: &Reading| matches!(x, Reading::Amount { resource } if resource == crate::modules::economy::CREDITS);
    let whiles = v
        .readings
        .iter()
        .map(|o| {
            (
                reading_name(o),
                Op::While { when: condition(&o.reading, Cmp::Lt, Fx::from_int(1000)) },
                None,
                is_credits(&o.reading),
            )
        })
        .collect();
    let mut flow = vec![
        shape("if <reading> <comparison> N", ifs),
        shape("while <reading> <comparison> N", whiles),
        // 374: `until done:`, its lines indented under it.
        plain(Op::UntilDone {}, Some("help:until_done".to_string())),
    ];
    // 311: an `if` may sit in a body, so the `else` entry's text carries its indent
    // (the web's `insertLine` keeps an `else`'s own).
    if let Some(indent) = else_indent(r, g, text, cursor) {
        flow.push(plain(Op::Else {}, None).map(|i| Instruction { text: format!("{indent}else"), ..i }));
    }
    flow.push(plain(Op::Note { text: String::new() }, None));
    group("Control flow", flow);
    groups
}

/// (376) The thing `op` names was unlocked at any point this career (the view's lists and
/// `Career.unlocked`): a building, command, research item, project or Earth Tech track. A
/// line naming none is not kept by this.
fn known_thing(v: &crate::view::View, g: &GameState, op: &Op) -> bool {
    let u = &g.career.unlocked;
    let building = |id: &str| v.buildings.iter().any(|b| b.id == id && b.known);
    match op {
        Op::Build { building: b, .. } => building(b),
        Op::Command { command, target, .. } => content()
            .line_command(command, target.as_deref())
            .is_some_and(|c| v.commands.iter().any(|x| x.id == c.id && x.known)),
        Op::Act { verb, target: Some(t), .. } => match verb {
            Verb::Run => building(t),
            Verb::SetMassDriver => building(crate::modules::shipments::MASS_DRIVER),
            Verb::Research => u.research.contains(t),
            Verb::Fund => u.projects.contains(t),
            Verb::Focus => u.tracks.contains(t),
            _ => false,
        },
        _ => false,
    }
}

/// (311) The indent an `else` inserted below text line `cursor` takes (an `if` may sit in a
/// body), if one fits: the deepest that reads, from the cursor line's. An `else` fits when it
/// reads where it stands and leaves every other line as it read: at the end of an `if`'s body
/// (or below an `if` with none), never taking body lines below the cursor into its own.
pub fn else_indent(r: &Rules, g: &GameState, text: &str, cursor: usize) -> Option<String> {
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
            let line = format!("{indent}else");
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
