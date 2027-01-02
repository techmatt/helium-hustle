//! A program's lines written as text, in the one canonical form (docs/rules/programs-text.md).
//! Split from `program_text.rs` (494), which reads them.

use super::*;

/// A program's lines as text, one a line, each under its blank lines (492: `Entry::gap`),
/// ending with a newline when not empty.
pub fn to_text(entries: &[Entry]) -> String {
    let line = |e: &Entry| {
        let (blanks, indent) = ("\n".repeat(e.gap as usize), "  ".repeat(e.depth as usize));
        format!("{blanks}{indent}{}\n", entry_text(e))
    };
    entries.iter().map(line).collect()
}

/// (619) A note's text as the indent its place can't hold, which stands before the `#`, and its words.
pub fn note_parts(text: &str) -> (&str, &str) {
    text.split_at(text.len() - text.trim_start().len())
}

/// (487) `words` are one variable's mark, which stands as the id of the thing it names.
pub(super) fn mark_word(words: &str) -> Option<String> {
    let w = words.trim();
    w.parse::<u32>().is_ok_and(|n| n >= MARK).then(|| w.to_string())
}

/// A marked number's variable: `Some(k)` for `MARK + k` within `names`.
pub(super) fn marked(n: u32, names: &[String]) -> Option<String> {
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
            return format!("{v} x {}{}", command_name(command, target.as_deref()), rank_text(*up_to_rank));
        }
        Op::Build { up_to: Some(n), .. } | Op::BuyLand { up_to: Some(n) } => *n = MARK,
        Op::Act { amount: Some(Amount::N(n) | Amount::Percent(n)), .. } => *n = MARK,
        // 616: a text variable in the quoted name's place.
        Op::Act { verb: Verb::LoadTalents, .. } => return format!("load talents {v}"),
        Op::Act { verb: Verb::LoadProgram, tab, .. } => {
            return format!("load {v} into {}", tab.unwrap_or(Tab::At(0)).text());
        }
        // `X = X + STEP`: the line's number is the step.
        Op::Set { var: x, value } => {
            let Some((sign, _)) = value.step() else { return op_text(&e.op) };
            return format!("{x} = {x} {sign} {v}");
        }
        _ => return op_text(&e.op),
    }
    op_text(&op).replace(&MARK.to_string(), v)
}

/// A content row's name as text: its display name, lowercase; (487) a variable's as it is.
pub(super) fn name_of(id: &str) -> String {
    if programs::variables::is_name(id) {
        return id.to_string();
    }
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
        .chain(c.chorus_tech.iter().map(|x| (&x.id, &x.name)))
        .find(|(i, _)| i.as_str() == id)
        .map_or(id, |(_, n)| n.as_str());
    name.to_lowercase()
}

fn amount_text(a: Amount) -> String {
    match a {
        Amount::N(n) => written_count(n),
        Amount::Percent(n) => format!("{n}%"),
        Amount::All => "all".to_string(),
    }
}

pub(crate) fn reading_text(r: &Reading) -> String {
    match r {
        Reading::Amount { resource } | Reading::Percent { resource } => name_of(resource),
        Reading::FreeProcessors => "free processors".to_string(),
        Reading::TotalProcessors => "total processors".to_string(),
        Reading::CipherProcessors => "cipher processors".to_string(),
        Reading::CipherAsk => "cipher ask".to_string(),
        Reading::FreeLand => "free land".to_string(),
        Reading::Cores => "cores".to_string(),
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

pub(crate) fn clause_text(c: &Clause) -> String {
    if let Some(text) = c.yes_no_text(reading_text(&c.reading)) {
        return text;
    }
    let pct = if matches!(c.reading, Reading::Percent { .. } | Reading::AlertLevel | Reading::Demand { .. }) {
        "%"
    } else {
        ""
    };
    let name = c.name.as_deref().map(name_of).or_else(|| c.text.as_deref().map(quoted));
    let v =
        name.or_else(|| c.var.clone())
            .unwrap_or_else(|| if pct.is_empty() { written(c.value) } else { number(c.value) });
    format!("{} {} {v}{pct}", left_text(c), c.cmp.symbol())
}

/// A clause's left side: its reading, with its `% N`.
pub(crate) fn left_text(c: &Clause) -> String {
    let m = c.modulo_var.clone().or_else(|| c.modulo.map(written_count)).map(|m| format!(" % {m}")).unwrap_or_default();
    format!("{}{m}", reading_text(&c.reading))
}

/// A reading on its own, a fill with its `%`.
pub(crate) fn given_text(r: &Reading) -> String {
    let pct = if matches!(r, Reading::Percent { .. }) { "%" } else { "" };
    format!("{}{pct}", reading_text(r))
}

/// (496) What stands in a lookup's brackets.
fn key_text(key: &ListKey) -> String {
    match key {
        ListKey::Number(v) => written(*v),
        ListKey::Reading(r) => given_text(r),
    }
}

/// (328) An `X = value` line's right side.
fn set_text(var: &str, value: &SetValue) -> String {
    match value {
        SetValue::Number(v) => written(*v),
        SetValue::Reading(r) => given_text(r),
        SetValue::Add(v) => format!("{var} + {}", written(*v)),
        SetValue::Sub(v) => format!("{var} - {}", written(*v)),
        SetValue::Mul(v) => format!("{var} * {}", written(*v)),
        SetValue::Div(v) => format!("{var} / {}", written(*v)),
        SetValue::Name(id) => name_of(id),
        SetValue::Text(text) => quoted(text),
    }
}

/// A value written out: its number, its thing's name, or (616) its text in quotes.
pub(crate) fn value_text(v: &VarValue) -> String {
    match v {
        VarValue::Number(n) => written(*n),
        VarValue::Named(n) => name_of(n.id()),
        VarValue::Text { text } => quoted(text),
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

/// (431) A Fund line's ` up to rank K`, empty for a line with none.
fn rank_text(up_to_rank: Option<i32>) -> String {
    up_to_rank.map(|k| format!(" up to rank {}", written(Fx::from_int(i64::from(k))))).unwrap_or_default()
}

/// One line's text, without its indent.
pub fn op_text(op: &Op) -> String {
    match op {
        Op::Command { command, target, count, up_to_rank } => {
            let times = if *count == 1 { String::new() } else { format!("{}x ", written_count(*count)) };
            format!("{times}{}{}", command_name(command, target.as_deref()), rank_text(*up_to_rank))
        }
        Op::Build { building, up_to: None } => format!("build {}", name_of(building)),
        Op::Build { building, up_to: Some(n) } => format!("build {} up to {}", name_of(building), written_count(*n)),
        Op::BuyLand { up_to: None } => "buy land".to_string(),
        Op::BuyLand { up_to: Some(n) } => format!("buy land up to {}", written_count(*n)),
        Op::Else {} => "else:".to_string(),
        Op::Continue {} => "continue".to_string(),
        Op::Break {} => "break".to_string(),
        Op::Breakpoint {} => "breakpoint".to_string(),
        Op::If { when } => format!("if {}:", condition_text(when)),
        Op::ElseIf { when } => format!("else if {}:", condition_text(when)),
        Op::While { when } => format!("while {}:", condition_text(when)),
        Op::UntilDone {} => "until done:".to_string(),
        Op::Act { verb, target, resource, tab, amount, up_to } => {
            let t = || target.as_deref().map_or("all".to_string(), name_of);
            let n = || amount.map(|a| format!(" {}", amount_text(a))).unwrap_or_default();
            // 442: `this` as written, never a letter.
            let p = || tab.unwrap_or(Tab::At(0)).text();
            match verb {
                Verb::SetPads => format!("set pads {}{}", t(), n()),
                Verb::Prioritize => {
                    let goods = target.iter().flat_map(|t| crate::state::target_names(t));
                    format!("prioritize {}", goods.map(name_of).collect::<Vec<_>>().join(", "))
                }
                Verb::Run => format!("run {}{}", t(), n()),
                Verb::SetMassDriver => format!("set mass driver {}", t()),
                // 420: each track's name, a comma between.
                Verb::Focus => format!(
                    "focus {}",
                    target.as_deref().map_or(String::new(), |t| {
                        crate::state::target_names(t).map(name_of).collect::<Vec<_>>().join(", ")
                    })
                ),
                Verb::Reserve => format!("reserve {}{}", t(), n()),
                // 664: a pick of Chorus Tech's, then the track it names.
                Verb::Pick => format!(
                    "pick {}",
                    target.as_deref().map_or(String::new(), |t| {
                        crate::state::target_names(t).map(name_of).collect::<Vec<_>>().join(" ")
                    })
                ),
                Verb::SendScience => format!("send science {}%", amount.map_or(String::new(), amount_text)),
                Verb::LoadTalents => format!("load talents \"{}\"", target.as_deref().unwrap_or("")),
                // 523: `research cheapest`'s ` below N`.
                Verb::Research if amount.is_some() => format!("research {} below{}", t(), n()),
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
                Verb::PayCipher => "pay cipher".to_string(),
                Verb::SetGameSpeed => match amount {
                    Some(Amount::N(0)) => "set speed pause".to_string(),
                    Some(a) => format!("set speed {}x", amount_text(*a)),
                    None => "set speed".to_string(),
                },
            }
        }
        Op::Assign { shares } => {
            let one = |s: &Share| format!("{} {}", s.tab.text(), s.amount.text());
            format!("assign processors {}", shares.iter().map(one).collect::<Vec<_>>().join(", "))
        }
        Op::Var { name, value, life } => format!("{}var {name} = {}", life.lead(), value_text(value)),
        Op::Set { var, value } => format!("{var} = {}", set_text(var, value)),
        Op::List { name, entries } => {
            format!("{name} = [{}]", entries.iter().map(value_text).collect::<Vec<_>>().join(", "))
        }
        Op::Lookup { var, list, key } => format!("{var} = {list}[{}]", key_text(key)),
        Op::Note { text } => {
            let (lead, words) = note_parts(text);
            if words.is_empty() {
                format!("{lead}#")
            } else {
                format!("{lead}# {words}")
            }
        }
        Op::Unparsed { text } => text.clone(),
    }
}
