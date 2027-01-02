//! The interpreter (docs/rules/programs.md): readings and conditions,
//! the `build`, `buy land` and `act` instructions, and the day's pass over every program (`run`).
//! Split from `programs.rs` (230), which keeps the tabs, processors and overclocks (blocks and
//! loops: `blocks.rs`; variables and lists: `variables.rs`, `lists.rs`; commands: `commands.rs`;
//! edits: `edit.rs`; checks: `checks.rs`).

use super::*;
use crate::state::{ClauseRead, How, Idle, LineResult, Named, ResultKind, RunKind, Runs, UpTo, VarType, VarValue};

/// The career flag that opens every instruction but plain commands.
pub const LOGIC_FLAG: &str = "program_logic";

/// Every line but a plain command and the researches' own is open: a career first, kept across
/// retirements. Conditional Logic brings it along (452), so its lines run as soon as it is
/// bought, whatever processors have worked.
pub fn logic_unlocked(g: &GameState) -> bool {
    g.career.flags.contains(LOGIC_FLAG) || if_unlocked(g)
}

/// The career flag Conditional Logic sets (452; a project before): it opens the blocks, every
/// reading but Metaprogramming's, and `research cheapest`.
pub const IF_FLAG: &str = "logic_if";

/// Conditional Logic is researched: `if` lines are open.
pub fn if_unlocked(g: &GameState) -> bool {
    g.career.flags.contains(IF_FLAG)
}

/// What a reading reads now (`None`: nothing to read, the clause is false).
/// (487) One of a variable's thing reads that thing's; nothing for a value that doesn't fit.
pub fn reading(r: &Rules, g: &GameState, what: &Reading) -> Option<Fx> {
    if let Some(now) = variables::reading_now(r, g, what) {
        return reading(r, g, &now.ok()?);
    }
    match what {
        // What the day's clamp would leave, as the panel shows it (programs run before the
        // clamp): today's production at most up to the cap, a stock over it kept (267); energy
        // without what was made this morning (614).
        Reading::Amount { resource } => Some(crate::modules::economy::read_by_programs(r, g, resource)),
        Reading::Percent { resource } => {
            // Past 100 for a stock over its cap (267).
            let cap = crate::modules::economy::cap(r, g, resource).filter(|c| *c > Fx::ZERO)?;
            Some((crate::modules::economy::read_by_programs(r, g, resource) / cap).mul_int(PERCENT))
        }
        Reading::FreeProcessors => Some(Fx::from_int(i64::from(free(g)))),
        Reading::TotalProcessors => Some(Fx::from_int(i64::from(capacity(g)))),
        Reading::CipherProcessors => {
            use crate::modules::cipher;
            cipher::met(g).then(|| Fx::from_int(i64::from(cipher::hacked(g))))
        }
        Reading::CipherAsk => {
            use crate::modules::cipher;
            cipher::met(g).then(|| if cipher::away(g).is_none() { cipher::price(r, g) } else { Fx::ZERO })
        }
        // 328: a variable's current value (nothing for one not in the table); 487: a resource's
        // stock, no number for another name.
        Reading::Variable { name } => match g.run.variables.get(name)? {
            VarValue::Number(v) => Some(*v),
            VarValue::Named(Named::Resource(id)) => Some(crate::modules::economy::read_by_programs(r, g, id)),
            VarValue::Named(_) | VarValue::Text { .. } => None,
        },
        Reading::FreeLand => Some(g.amount(crate::modules::economy::LAND)),
        Reading::Cores => {
            crate::modules::chorus::open(g).then(|| Fx::from_int(i64::from(crate::modules::chorus::free(r, g))))
        }
        Reading::IdlePads => {
            let n = (0..g.run.pads.len()).filter(|&i| crate::modules::shipments::idle(g, i)).count();
            Some(Fx::from_int(n as i64))
        }
        Reading::ReturningPads => {
            let n = (0..g.run.pads.len()).filter(|&i| crate::modules::shipments::returning(g, i)).count();
            Some(Fx::from_int(n as i64))
        }
        // 431: a reading its panel opens reads nothing until that panel is open.
        w if !super::panel_open(g, w) => None,
        Reading::RunNumber => Some(Fx::from_int(i64::from(g.career.run_number))),
        Reading::Timeline => g.saga.timeline.as_ref().map(|t| Fx::from_int(i64::from(t.number))),
        Reading::PerDay { resource } => Some(g.run.day_net.get(resource).copied().unwrap_or(Fx::ZERO)),
        Reading::Owned { building } => Some(Fx::from_int(i64::from(g.owned(building)))),
        Reading::RunDay => Some(Fx::from_int(g.run.day as i64)),
        Reading::Year => crate::modules::timeline::year(r, g).map(Fx::from_int),
        Reading::YearsToArrival => {
            g.saga.timeline.as_ref().map(|t| crate::modules::timeline::years(r, t.arrival.saturating_sub(t.day)))
        }
        Reading::AlertLevel => {
            g.saga.timeline.as_ref().map(|t| crate::modules::scouts::fill(r, &t.swarm).mul_int(PERCENT))
        }
        Reading::IdeologyRank { axis } => Some(Fx::from_int(crate::modules::ideology::rank(r, g, axis))),
        Reading::TechLevel { track } => {
            Some(Fx::from_int(i64::from(crate::modules::earth_tech::tech_level(r, g, track))))
        }
        // A percent (292), the speculators on the good counted.
        Reading::Demand { good } => crate::modules::research::reveals_demand(g)
            .then(|| g.run.markets.get(good).map(|m| m.demand.mul_int(PERCENT)))
            .flatten(),
        Reading::Speculators { good } => g.run.markets.get(good).map(|m| m.speculators),
        Reading::Countdown { adversary } => {
            let days = if adversary == crate::modules::adversaries::ATLAS {
                crate::modules::atlas::countdown(g)
            } else if adversary == crate::modules::adversaries::CIPHER {
                crate::modules::cipher::away(g).is_none().then(|| crate::modules::cipher::ransom_left(g))
            } else {
                // 651 (Matt): nothing before the career has met them.
                crate::modules::speculators::met(g).then_some(g.run.waves.left)
            };
            days.map(|d| Fx::from_int(i64::try_from(d).unwrap_or(i64::MAX)))
        }
        Reading::AtlasAsk => crate::modules::atlas::met(g).then(|| crate::modules::atlas::owed(g)),
        Reading::AtlasNext { action } => {
            (crate::modules::research::reveals_forecast(g) && crate::modules::atlas::met(g)).then(|| {
                let next = g.career.atlas.next.as_ref().map(|m| m.action.as_str());
                if next == Some(action.as_str()) {
                    Fx::ONE
                } else {
                    Fx::ZERO
                }
            })
        }
        Reading::Researched { research } => {
            let item = content().research_item(research)?;
            Some(Fx::from_int(i64::from(crate::modules::research::owned(g, item))))
        }
        Reading::Complete { project } => Some(Fx::from_int(i64::from(crate::modules::projects::completed(g, project)))),
        Reading::Completed { project } => {
            let p = content().project(project)?;
            Some(Fx::from_int(i64::from(crate::modules::projects::completions(g, p))))
        }
        Reading::WaveTarget { good } => crate::modules::research::reveals_forecast(g).then(|| {
            let wave = crate::modules::speculators::wave(r, g);
            if wave.target().is_some_and(|(x, _)| x == good) {
                Fx::ONE
            } else {
                Fx::ZERO
            }
        }),
    }
}

/// A percent reading is this many at the cap.
const PERCENT: i64 = 100;

/// What a clause's left side reads: the reading, or (293) its remainder by `% N`, a
/// whole count's.
pub fn clause_value(r: &Rules, g: &GameState, c: &Clause) -> Option<Fx> {
    let v = reading(r, g, &c.reading)?;
    match modulus(g, c) {
        None => Some(v),
        Some(m) if m > 0 => Some(Fx::from_int(v.floor_int().rem_euclid(i64::from(m)))),
        Some(_) => None,
    }
}

/// A clause's `% N`: its number, or (328) its variable's value now, whole, rounded down (a
/// value below 1 reads nothing, as `% 0` does).
pub fn modulus(g: &GameState, c: &Clause) -> Option<u32> {
    match &c.modulo_var {
        Some(name) => Some(variables::count(g, name)),
        None => c.modulo,
    }
}

pub fn clause_holds(r: &Rules, g: &GameState, c: &Clause) -> bool {
    clause_check(r, g, c).0
}

/// (614) Whether a clause holds, and what it compared.
fn clause_check(r: &Rules, g: &GameState, c: &Clause) -> (bool, ClauseRead) {
    // 487: a comparison of names, or (616) of texts.
    if let Some(same) = variables::names_match(g, c) {
        let name = c.reading.variable().map_or("", |(name, _)| name);
        let read = match variables::text(g, name) {
            Some(held) => ClauseRead::Text(held.to_string()),
            None => ClauseRead::Name(variables::id(g, name).unwrap_or_default().to_string()),
        };
        return (same, read);
    }
    let Some(v) = clause_value(r, g, c) else {
        return (false, ClauseRead::Nothing);
    };
    // 328: a variable on the right reads its current value.
    let against = c.var.as_deref().map_or(c.value, |name| variables::value(g, name));
    (c.cmp.test(v, against), ClauseRead::Number { value: v, against })
}

/// (614) Checks program `i`'s block line `line`, whose condition is `when`, and keeps what each
/// clause read for the note beside it, the second's too when the first decides.
pub(super) fn check(r: &Rules, g: &mut GameState, i: usize, line: usize, when: &Condition) -> bool {
    let (first, read) = clause_check(r, g, &when.first);
    let mut reads = vec![read];
    let holds = match &when.rest {
        None => first,
        Some(Joined { join, clause }) => {
            let (second, read) = clause_check(r, g, clause);
            reads.push(read);
            match join {
                Join::And => first && second,
                Join::Or => first || second,
            }
        }
    };
    g.run.programs[i].results.note_read(line, reads);
    holds
}

pub fn holds(r: &Rules, g: &GameState, c: &Condition) -> bool {
    let first = clause_holds(r, g, &c.first);
    match &c.rest {
        None => first,
        Some(Joined { join: Join::And, clause }) => first && clause_holds(r, g, clause),
        Some(Joined { join: Join::Or, clause }) => first || clause_holds(r, g, clause),
    }
}

/// Records the day's rate per resource (docs/rules/programs-readings.md):
/// what the tick did to the stock since `start` (its amounts as the day
/// began), before the cap's cut, less the demand it left unmet. So a capped
/// resource reads its uncapped rate, and a brownout reads what was wanted.
/// Called just before the clamp.
pub fn note_day_net(g: &mut GameState, start: &BTreeMap<String, Fx>) {
    let mut net = BTreeMap::new();
    for (res, &now) in &g.run.resources {
        let of = |m: &BTreeMap<String, Fx>| m.get(res).copied().unwrap_or(Fx::ZERO);
        let v = now - of(start) + of(&g.run.today.overflow) - of(&g.run.today.unmet);
        if v != Fx::ZERO {
            net.insert(res.clone(), v);
        }
    }
    for (res, &u) in &g.run.today.unmet {
        if !g.run.resources.contains_key(res) && u != Fx::ZERO {
            net.insert(res.clone(), Fx::ZERO - u);
        }
    }
    g.run.day_net = net;
}

/// (468) A line's outcome from the action it takes: refused, it failed, and `why` keeps the
/// refusal as the row's hover words it (without the "buy Smelter: " an action's error leads with).
fn outcome_of(res: Result<(), String>, why: &mut Option<Said>) -> LineOutcome {
    match res {
        Ok(()) => LineOutcome::Ran,
        Err(e) => failed(why, refused(e.split_once(": ").map_or(e.as_str(), |(_, reason)| reason))),
    }
}

/// (468) A failure and its reason.
pub(super) fn failed(why: &mut Option<Said>, reason: Said) -> LineOutcome {
    *why = Some(reason);
    LineOutcome::Failed
}

/// The reason of a line that reads a thing with no value now.
pub(super) fn no_value(reading: String) -> Said {
    say("line.no_value", [("reading", text(reading))])
}

/// Buys one building for a program line: fails as the Buy action is refused,
/// noting what it was short of.
fn build(r: &Rules, g: &mut GameState, building: &str, short: &str, why: &mut Option<Said>) -> LineOutcome {
    let b = content().building(building).expect("set_program checked");
    if crate::modules::economy::unlocked(g, b) {
        let land = Fx::from_int(i64::from(b.land));
        let mut needs = crate::modules::economy::price(r, g, b);
        let over = crate::modules::economy::over_cap(r, g, &needs);
        if g.amount(crate::modules::economy::LAND) < land {
            needs = BTreeMap::from([(crate::modules::economy::LAND.to_string(), land)]);
        }
        if let Some(res) = over.first().filter(|_| g.amount(crate::modules::economy::LAND) >= land) {
            // A price past its cap (267): short of storage, read as the cap against the price.
            let cap = crate::modules::economy::cap(r, g, res).expect("over_cap lists capped ones");
            let need = needs[res];
            g.run.today.shorts.insert(
                short.to_string(),
                crate::state::Short { resource: res.clone(), need, had: cap, ran: Fx::ZERO },
            );
        } else if let Some(s) = crate::modules::economy::scarcest(g, &needs) {
            g.run.today.shorts.insert(short.to_string(), s);
        }
    }
    outcome_of(crate::modules::economy::buy(r, g, building), why)
}

/// (388) A line's target held now, for the Blocks tint and most of [`goal_met`]: `Some(true)` with `build <b> up to N` at N
/// owned, `buy land up to N` at N land owned in all, or (569) a `set pads` line that would switch
/// no pad, short of its N or not (a tint alone: no goal, 592);
/// (405) `fund <project>` (not `fund P 0`) with the project completed (466: a repeatable one
/// at least once this timeline, or with `up to N` N times; 470: a one-resource line with no `up to` also
/// once that cost is paid in full, or an `up to N` has ended its funding); (431) `fund <axis> up to rank K` with the axis at rank K or
/// above; (592) `research cheapest [below N]` with nothing it could buy on sale; `None` for a line with no target.
fn held(r: &Rules, g: &GameState, op: &Op) -> Option<bool> {
    if let Op::Act { verb: Verb::SetPads, target, amount: Some(Amount::N(n)), .. } = op {
        return Some(crate::modules::shipments::pad_switches(g, target.as_deref(), *n).is_empty());
    }
    if let Op::Act { verb: Verb::Research, target: Some(item), amount, .. } = op {
        return (item == CHEAPEST).then(|| crate::modules::research::cheapest(r, g, below(*amount)).is_none());
    }
    // 666: `pay cipher`'s goal is a ransom running.
    if let Op::Act { verb: Verb::PayCipher, .. } = op {
        return Some(crate::modules::cipher::ransom_left(g) > 0);
    }
    let Progress { have, target } = progress(r, g, op)?;
    // 470: a one-resource `fund` line's own ends.
    let paid = || match op {
        Op::Act { verb: Verb::Fund, target: Some(p), resource: Some(x), up_to: None, .. } => {
            use crate::modules::projects;
            content().project(p).is_some_and(|p| projects::funded(r, g, p, x) || projects::ended_at(g, p, x).is_some())
        }
        _ => false,
    };
    Some(have >= target || paid())
}

/// (512) What an `up to` line has now against its target.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Progress {
    pub have: Fx,
    pub target: Fx,
}

/// (512) Per `up to` line, what it has now and its target ([`held`]'s test, and the hover on its
/// `up to N` or, 569, a `set pads <good>` line's N, which may stay short with the line done): buildings, land or pads, an ideology's rank, a project's completions (its target 1
/// for a `fund` line with no `up to`). `None` for a line with no target. `op` has its variables'
/// values in it ([`resolved`]).
pub fn progress(r: &Rules, g: &GameState, op: &Op) -> Option<Progress> {
    let of = |have: i64, target: i64| Some(Progress { have: Fx::from_int(have), target: Fx::from_int(target) });
    match op {
        Op::Command { command, target, up_to_rank: Some(k), .. } => {
            let c = content().line_command(command, target.as_deref())?;
            let axis = crate::modules::ideology::fund_axis(c)?;
            of(crate::modules::ideology::rank(r, g, axis), i64::from(*k))
        }
        Op::Build { building, up_to: Some(most) } => of(i64::from(g.owned(building)), i64::from(*most)),
        // 388: all the land owned, free plus built on.
        Op::BuyLand { up_to: Some(most) } => {
            Some(Progress { have: crate::modules::economy::land_owned(g), target: Fx::from_int(i64::from(*most)) })
        }
        Op::Act { verb: Verb::SetPads, target: Some(good), amount: Some(Amount::N(n)), .. } => {
            of(i64::from(crate::modules::shipments::pads_on(g, good)), i64::from(*n))
        }
        Op::Act { verb: Verb::Fund, target: Some(p), amount, up_to, .. } if *amount != Some(Amount::N(0)) => {
            let done = crate::modules::projects::completions(g, content().project(p)?);
            of(i64::from(done), i64::from(up_to_count(up_to).unwrap_or(1)))
        }
        _ => None,
    }
}

/// (293) How many of `b` a `run` line leaves running: its number, at most all owned; `all`, every one.
pub fn run_count(g: &GameState, b: &str, amount: Option<Amount>) -> u32 {
    let owned = g.owned(b);
    match amount {
        Some(Amount::N(k)) => k.min(owned),
        _ => owned,
    }
}

/// (360) How many processors an `assign processors` line of one tab gives tab `t`: its number, at
/// most those on no other program (never taken from one); `all`, every one of them.
pub fn assign_count(g: &GameState, t: u32, amount: Option<Amount>) -> u32 {
    let now = g.run.programs.get(t as usize).map_or(0, |p| p.processors);
    let spare = capacity(g).saturating_sub(assigned(g) - now);
    match amount {
        Some(Amount::N(k)) => k.min(spare),
        _ => spare,
    }
}

/// (523) What a `research cheapest below N` line's item must cost less than; none without `below`.
pub fn below(amount: Option<Amount>) -> Option<u32> {
    match amount {
        Some(Amount::N(n)) => Some(n),
        _ => None,
    }
}

/// The rate a `fund` line sets on a project's `res`: its number, at most the resource's most a
/// day; `max` (405) or no number, the most.
pub fn fund_rate(r: &Rules, g: &GameState, p: &crate::content::Project, res: &str, amount: Option<Amount>) -> Fx {
    let max = crate::modules::projects::max_rate(r, g, p, res);
    match amount {
        Some(Amount::N(k)) => Fx::from_int(i64::from(k)).min(max),
        _ => max,
    }
}

/// (388) Per line of the view: its target held now, its number from its
/// variable when one stands in it (`held`); `None` for a line with no target, and (592) for a
/// locked `research cheapest`, which finds nothing on sale before the Research panel opens.
pub fn target_met(r: &Rules, g: &GameState, e: &Entry) -> Option<bool> {
    if matches!(e.op, Op::Act { verb: Verb::Research, .. }) && locked(r, g, e).is_some() {
        return None;
    }
    held(r, g, &resolved(r, g, e))
}

/// (466) A `fund` line's `up to` count, its variable's value in it ([`resolved`]).
fn up_to_count(up_to: &Option<UpTo>) -> Option<u32> {
    match up_to {
        Some(UpTo::N(n)) => Some(*n),
        _ => None,
    }
}

/// (466) What the editors say of a line that runs as written but may not be what was meant: `short`
/// beside a Blocks row, `full` in the Text mode's note and either's hover.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
pub struct Warning {
    pub short: Said,
    pub full: Said,
}

/// The rows a [`Warning`] is made of, with their placeholders (a test holds them to the content).
pub const WARNING_ROWS: &[(&str, &[&str])] = &[
    ("line.done_after_first", &[]),
    ("line.fund_once", &[]),
    ("line.never_true", &[]),
    ("line.nothing_sets", &["name", "text"]),
    ("line.not_saved", &[]),
    ("line.no_saved_program", &["name"]),
    ("line.no_saved_talents", &["name"]),
    ("line.no_text_program", &["name"]),
    ("line.no_text_talents", &["name"]),
];

/// (466) What the editors warn of on line `line`, which still runs: a `fund` of
/// a repeatable project (not `fund P 0`, nor 470's line for one resource) with no `up to`, anywhere
/// inside an `until done:`; (616) a condition that compares a text variable with a text it could never
/// hold ([`variables::never_holds`]); (620) a `load` line that names nothing saved ([`names_nothing`]).
/// `texts`: what the programs give the text variables, asked for only where a line needs them.
pub fn warning(
    g: &GameState,
    entries: &[Entry],
    line: usize,
    texts: &dyn Fn() -> Rc<variables::Texts>,
) -> Option<Warning> {
    if let Op::If { when } | Op::ElseIf { when } | Op::While { when } = &entries[line].op {
        let mut typed = when.clauses().filter(|c| c.text.is_some()).peekable();
        typed.peek()?;
        let texts = texts();
        let (name, with) = typed.find_map(|c| variables::never_holds(g, &texts, c))?;
        return Some(Warning {
            short: say("line.never_true", []),
            full: say("line.nothing_sets", [("name", text(name)), ("text", text(with))]),
        });
    }
    if super::is_load_line(&entries[line]) {
        return names_nothing(g, &entries[line], texts);
    }
    let e = variables::named(g, &entries[line]);
    let Op::Act { verb: Verb::Fund, target: Some(p), resource: None, amount, up_to: None, .. } = &e.op else {
        return None;
    };
    let repeats = content().project(p).is_some_and(|p| p.repeat.is_some());
    let inside = || loops_around(entries, line).iter().any(|&u| matches!(entries[u].op, Op::UntilDone {}));
    (*amount != Some(Amount::N(0)) && repeats && inside())
        .then(|| Warning { short: say("line.done_after_first", []), full: say("line.fund_once", []) })
}

/// (620) A `load` line's warning where no saved program or talent setup has the name it gives, or any of the
/// texts its variable could hold; for a `load {...}` line, that of the first line in its braces with one.
fn names_nothing(g: &GameState, e: &Entry, texts: &dyn Fn() -> Rc<variables::Texts>) -> Option<Warning> {
    let Op::Act { verb, target, .. } = &e.op else {
        return None;
    };
    let talents = *verb == Verb::LoadTalents;
    let (row, name) = match (verb, target, &e.var) {
        (Verb::LoadInline, Some(code), _) => {
            let lines = crate::program_text::inline_lines(code).ok()?;
            return lines.iter().filter(|e| super::is_load_line(e)).find_map(|e| names_nothing(g, e, texts));
        }
        (_, _, Some(v)) => {
            let none = |t: &String| super::nothing_saved(g, &Op::act(*verb, Some(t), None, None)).is_some();
            if variables::kind(g, v) != Some(VarType::Text) || !texts().of(g, v).iter().all(none) {
                return None;
            }
            (if talents { "line.no_text_talents" } else { "line.no_text_program" }, v.as_str())
        }
        _ => {
            let (_, name) = super::nothing_saved(g, &e.op)?;
            (if talents { "line.no_saved_talents" } else { "line.no_saved_program" }, name)
        }
    };
    Some(Warning { short: say("line.not_saved", []), full: say(row, [("name", text(name))]) })
}

/// (456) A line's goal met now, for `until done`: [`held`]'s targets, `research <item>`
/// once researched, (592) `pick <part>` once its row is picked, either part (664: a pick of Chorus Tech's once taken, on any track), and (658, Matt) `warn earth`
/// once the alert level is full; `None` for a line with no
/// goal (a plain command, a plain `build`, a load, a pad line, 592 `set pads` among them: a setting,
/// the other verbs, a command whose count is a variable at 0). One test for
/// a line that ran ([`pass_done`]) and one an `if` skipped ([`goals_unmet`]). `op` has its
/// variables' values in it ([`resolved`]).
pub(super) fn goal_met(r: &Rules, g: &GameState, op: &Op) -> Option<bool> {
    match op {
        Op::Command { count: 0, .. } => None,
        Op::Act { verb: Verb::Research, target: Some(item), .. } if item != CHEAPEST => {
            content().research_item(item).map(|it| crate::modules::research::owned(g, it))
        }
        Op::Act { verb: Verb::Pick, target: Some(part), .. } => {
            if let Some((pick, _)) = crate::modules::chorus::of_line(part) {
                return Some(crate::modules::chorus::taken(g, &pick.id).is_some());
            }
            let (row, _) = content().earth_tech_any(part)?;
            Some(crate::modules::earth_tech::picked(g, row).is_some())
        }
        Op::Act { verb: Verb::SetPads, .. } => None,
        _ if warns(op) => Some(crate::modules::scouts::alert_full(r, g)),
        _ => held(r, g, op),
    }
}

/// (658) Whether the line runs Warn Earth.
fn warns(op: &Op) -> bool {
    matches!(op, Op::Command { command, target, .. }
        if content().line_command(command, target.as_deref()).is_some_and(|c| c.warns().is_some()))
}

fn buy_land(r: &Rules, g: &mut GameState, short: &str, why: &mut Option<Said>) -> LineOutcome {
    let needs =
        BTreeMap::from([(crate::modules::economy::CREDITS.to_string(), crate::modules::economy::land_price(r, g))]);
    if let Some(s) = crate::modules::economy::scarcest(g, &needs) {
        g.run.today.shorts.insert(short.to_string(), s);
    }
    outcome_of(crate::modules::economy::buy_land(r, g), why)
}

/// The saved program a `load` line's `name` means ([`variables::name_among`]).
pub fn loadout_named(g: &GameState, name: Option<&str>) -> Option<u32> {
    variables::name_among(g.career.library.iter().map(|l| l.name.as_str()), name?.trim())
}

/// Tab `tab` already holds saved program `at`'s lines (293: `load` is then done, the pointer
/// left alone), whatever their blank lines (492).
pub fn holds_loadout(r: &Rules, g: &GameState, at: u32, tab: u32) -> bool {
    match (g.career.library.get(at as usize), g.run.programs.get(tab as usize)) {
        (Some(l), Some(p)) => same_lines(&variables::fitted(r, g, &l.entries), &p.entries),
        _ => false,
    }
}

/// (395) A `load "<program>" into <tab>` line that would replace unsaved edits: the saved
/// program is there, the tab doesn't hold it already, and the tab's lines are unsaved
/// ([`Program::unsaved`]). The line doesn't load: done, the step only (display: its own
/// tab's light, as a pad line with no pad ready). The tab it names, if so.
/// (410) An inline `load {...}` line likewise, its lines read. `program`: the line's own tab,
/// which `this` means (442).
pub fn load_blocked(r: &Rules, g: &GameState, program: u32, op: &Op) -> Option<u32> {
    let Op::Act { verb, target, tab: Some(t), .. } = op else {
        return None;
    };
    let t = t.at(program);
    let what = loading(g, *verb, target.as_deref())?;
    (!holds_lines(r, g, &what, t) && g.run.programs.get(t as usize).is_some_and(Program::unsaved)).then_some(t)
}

/// What a `load` line would put in a tab: a saved program (its slot) or (410) inline lines.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Loading {
    Library(u32),
    Inline(Vec<Entry>),
}

/// A `load` line's lines, if it names some: the saved program its name finds
/// ([`super::variables::name_among`]), or its inline lines as read (410); `None` for another verb, a missing program or inline code
/// that doesn't read.
pub fn loading(g: &GameState, verb: Verb, target: Option<&str>) -> Option<Loading> {
    match verb {
        Verb::LoadProgram => loadout_named(g, target).map(Loading::Library),
        Verb::LoadInline => crate::program_text::inline_lines(target?).ok().map(Loading::Inline),
        _ => None,
    }
}

/// Tab `tab` already holds those lines (293: `load` is then done, the pointer left alone),
/// whatever its blank lines (492). (491) No lines, `load {}`: the tab is empty and holds no processors.
pub fn holds_lines(r: &Rules, g: &GameState, what: &Loading, tab: u32) -> bool {
    match what {
        Loading::Library(at) => holds_loadout(r, g, *at, tab),
        Loading::Inline(lines) => {
            let p = g.run.programs.get(tab as usize);
            p.is_some_and(|p| same_lines(&p.entries, lines) && (!lines.is_empty() || p.processors == 0))
        }
    }
}

/// Loads those lines into tab `tab`, from the top, as saved lines: a Library program as
/// `load_loadout` (its source), inline lines with no source (410: `Program.inline`); (491) no
/// lines clear it.
fn load_lines(r: &Rules, g: &mut GameState, what: &Loading, tab: u32) -> Result<(), String> {
    match what {
        Loading::Library(at) => load_loadout(r, g, *at, tab),
        Loading::Inline(lines) => load_inline(r, g, lines, tab),
    }
}

/// (402) A `load` line found its tab already holding its lines: a Library program becomes
/// the tab's source unless the source holds those lines too (a copy saved under another
/// name); (410) inline lines likewise mark it inline, with no source. (446) They are that
/// load's lines, so the tab is saved, as if loaded. (492) Where only the blank lines differ, a tab with
/// unsaved edits keeps them, still unsaved; (493) one without takes the load's, and stays saved.
/// (491) `load {}` changes nothing: a cleared tab has no source, no mark and nothing saved.
pub(super) fn held_source(r: &Rules, g: &mut GameState, what: &Loading, t: u32) {
    if matches!(what, Loading::Inline(lines) if lines.is_empty()) {
        return;
    }
    let kept = g.run.programs[t as usize].source.is_some_and(|s| holds_loadout(r, g, s, t));
    // The Library copy the tab stands against: its source's, if that holds the lines too.
    let at = if let Loading::Library(at) = what { Some(*at) } else { None };
    let copy = match (g.run.programs[t as usize].source.filter(|_| kept).or(at), what) {
        (Some(s), _) => variables::fitted(r, g, &g.career.library[s as usize].entries).into_owned(),
        (None, Loading::Inline(lines)) => lines.clone(),
        (None, Loading::Library(_)) => return,
    };
    let p = &mut g.run.programs[t as usize];
    let was = p.source;
    if !p.unsaved() {
        p.entries.clone_from(&copy);
    }
    if p.entries == copy {
        p.mark_saved();
    } else {
        p.saved = Saved::Was(copy);
    }
    match what {
        _ if kept => {}
        Loading::Library(at) => {
            p.source = Some(*at);
            p.inline = false;
        }
        Loading::Inline(_) => {
            p.source = None;
            p.inline = true;
        }
    }
    // 524: which tab stands for a Library program changed.
    if p.source != was {
        variables::refresh(r, g);
    }
}

/// (446) Notes a `set speed` line that ran and a `load` line that failed (with why) for the
/// page (`Today.speeds`, `failed_loads`). Display only.
fn note_for_page(g: &mut GameState, (program, line): (u32, u32), shown: LineOutcome, op: &Op, why: &Option<Said>) {
    match (shown, op) {
        (LineOutcome::Ran, Op::Act { verb: Verb::SetGameSpeed, amount: Some(Amount::N(s)), .. }) => {
            g.run.today.speeds.0.push((program, line, *s));
        }
        (LineOutcome::Failed, _) if super::is_load_line(&g.run.programs[program as usize].entries[line as usize]) => {
            g.run.today.failed_loads.0.push((program, line, why.clone()));
            super::retry::note_broken(g, program, line);
        }
        _ => {}
    }
}

/// (393) One run of a pad command's program line (`load pads [good]`, `launch pads
/// [good]`): with no pad to load or launch, or (561, 663) no good over its reserve, done, the step
/// only, no costs or boredom; else the command's row as the command runs it, on those pads.
/// (561, Matt, #20569) Short of what it takes, it is done the same way, never failed, the
/// shortage noted under `short`; (651, Matt) with no pad ready as a Launch Pad's upkeep went unpaid,
/// `why` says so.
fn pad_line(
    r: &Rules,
    g: &mut GameState,
    c: &Command,
    only: Option<&str>,
    (src, short): (&str, &str),
    why: &mut Option<Said>,
) -> LineOutcome {
    if !unlocked(g, c) {
        return LineOutcome::Failed;
    }
    let launch = matches!(c.effect, Some(CommandEffect::LaunchFullPads));
    let busy = if launch {
        crate::modules::shipments::would_launch(r, g, only)
    } else {
        crate::modules::shipments::would_load(r, g, only)
    };
    let short_of = if busy {
        let (costs, _) = flows(r, g, c);
        let Some(s) = crate::modules::economy::scarcest(g, &costs) else {
            return execute(r, g, c, src, short, only);
        };
        crate::modules::economy::note_unmet(g, &costs);
        Some(s)
    } else if launch {
        crate::modules::shipments::launch_short(r, g, only)
    } else {
        None
    };
    if let Some(s) = short_of {
        g.run.today.shorts.insert(short.to_string(), s);
    } else if (launch || !crate::modules::shipments::at_reserve(r, g, only))
        && crate::modules::shipments::held_by_upkeep(r, g, only, launch)
    {
        *why = Some(say("line.pad_unpaid", []));
    }
    LineOutcome::Done
}

/// A project's funding as a line's reason names it: all of it, or one resource's.
fn funding(res: Option<&str>) -> (&'static str, Fill) {
    let said = match res {
        Some(res) => say("line.funding_of", [("resource", resource(res))]),
        None => say("line.funding", []),
    };
    ("funding", within(said))
}

/// "2nd", for a reason that counts a project's completions.
fn nth(n: u32) -> (&'static str, Fill) {
    ("nth", text(crate::program_text::ordinal(n)))
}

/// Runs one `act` line (docs/rules/programs-verbs.md). `Done`: nothing was
/// left to do (the step only, like a finished `build ... up to N`). `why`: a failure's reason
/// (468; a `load` line's is [`super::load_failure`]'s, read by the step), why a one-resource
/// `fund` line set nothing (470), or why a `set pads` line's good is short of its N (569).
fn act(r: &Rules, g: &mut GameState, op: &Op, i: usize, short: &str, why: &mut Option<Said>) -> LineOutcome {
    let Op::Act { verb, target, resource, tab, amount, up_to } = op else {
        return LineOutcome::Failed;
    };
    // 442: `this` is the tab the line runs in, read now; the line keeps the word.
    let (verb, target, tab, amount) = (*verb, target.as_deref(), tab.map(|t| t.at(i as u32)), *amount);
    let mut ok = |res: Result<(), String>| outcome_of(res, why);
    match verb {
        Verb::SetPads => {
            use crate::modules::shipments;
            let Some(Amount::N(n)) = amount else {
                return LineOutcome::Failed;
            };
            let moved = shipments::point_pads(r, g, target, n);
            // 569: never a failure; the row's hover says why the good is short of N.
            *why = target.and_then(|good| shipments::pads_short(g, good, n));
            if moved {
                LineOutcome::Ran
            } else {
                LineOutcome::Done
            }
        }
        Verb::Prioritize => match target.map(|t| crate::modules::shipments::prioritize(g, t)) {
            Some(true) => LineOutcome::Ran,
            Some(false) => LineOutcome::Done,
            None => LineOutcome::Failed,
        },
        // 293: exactly N running (all owned when N is more; 0 stops them).
        Verb::Run => {
            let Some(b) = target else {
                return LineOutcome::Failed;
            };
            let want = run_count(g, b, amount);
            if g.active(b) == want {
                return LineOutcome::Done;
            }
            ok(crate::modules::economy::set_active(g, b, want))
        }
        Verb::SetMassDriver => {
            use crate::modules::shipments;
            let Some(good) = target else {
                return LineOutcome::Failed;
            };
            // 513: `no cargo` stops it.
            let good = (good != NO_CARGO).then_some(good);
            if g.owned(shipments::MASS_DRIVER) > 0 && shipments::driver_good(g) == good {
                return LineOutcome::Done;
            }
            ok(shipments::set_driver_good(r, g, good))
        }
        Verb::Focus => match target.map(|t| crate::modules::earth_tech::focus(r, g, t)) {
            Some(Ok(true)) => LineOutcome::Ran,
            Some(Ok(false)) => LineOutcome::Done,
            Some(Err(e)) => ok(Err(e)),
            None => LineOutcome::Failed,
        },
        // 664: a pick of Chorus Tech's; a skip says what it waits for.
        Verb::Pick if target.is_some_and(|t| crate::modules::chorus::of_line(t).is_some()) => {
            use crate::modules::chorus;
            let (pick, track) = target.and_then(chorus::of_line).expect("checked above");
            match chorus::pick_line(r, g, pick, track) {
                Ok(Ok(outcome)) => outcome,
                Ok(Err(wait)) => {
                    *why = Some(wait);
                    LineOutcome::Skipped
                }
                Err(e) => ok(Err(e)),
            }
        }
        Verb::Pick => match target.map(|part| crate::modules::earth_tech::pick_line(r, g, part)) {
            Some(Ok(outcome)) => outcome,
            Some(Err(e)) => ok(Err(e)),
            None => LineOutcome::Failed,
        },
        Verb::SendScience => {
            let Some(Amount::N(n)) = amount else {
                return LineOutcome::Failed;
            };
            if crate::modules::earth_tech::active(g) && g.saga.earth_tech.funnel == n {
                return LineOutcome::Done;
            }
            ok(crate::modules::earth_tech::set_funnel(r, g, n))
        }
        // 360: a saved talent setup by name; before the Cortex opens the line is locked (532).
        Verb::LoadTalents => {
            let named = crate::modules::cortex::setup_named(g, target);
            // 391: left on the empty library's placeholder: nothing to do, done.
            if empty_library_line(target, NO_SAVED_TALENTS, named) {
                return LineOutcome::Done;
            }
            let Some(at) = named else {
                return LineOutcome::Failed;
            };
            if crate::modules::cortex::following(g, at) {
                return LineOutcome::Done;
            }
            ok(crate::modules::cortex::load_setup(r, g, at))
        }
        Verb::Research => {
            let Some(item) = target else {
                return LineOutcome::Failed;
            };
            // 290: `research cheapest`, the cheapest on sale; done when none is (523: or, with
            // `below N`, when none costs less).
            let item = if item == crate::modules::programs::CHEAPEST {
                match crate::modules::research::cheapest(r, g, below(amount)) {
                    Some(it) => it.id.as_str(),
                    None => return LineOutcome::Done,
                }
            } else {
                item
            };
            if content().research_item(item).is_some_and(|it| crate::modules::research::owned(g, it)) {
                return LineOutcome::Done;
            }
            if let Some(it) = content().research_item(item) {
                if !crate::modules::research::buyable(r, g, it) {
                    let needs = crate::modules::research::needs(r, g, it);
                    if let Some(s) = crate::modules::economy::scarcest(g, &needs) {
                        g.run.today.shorts.insert(short.to_string(), s);
                    }
                }
            }
            ok(crate::modules::research::buy(r, g, item))
        }
        Verb::LoadProgram | Verb::LoadInline => match (loading(g, verb, target), tab) {
            // 391: left on the empty library's placeholder: nothing to do, done.
            (None, _) if verb == Verb::LoadProgram && empty_library_line(target, NO_SAVED_PROGRAMS, None) => {
                LineOutcome::Done
            }
            (Some(what), Some(t)) if holds_lines(r, g, &what, t) => {
                held_source(r, g, &what, t);
                LineOutcome::Done
            }
            // 395: never over unsaved edits; done, the step only ([`load_blocked`]).
            (Some(_), Some(t)) if g.run.programs.get(t as usize).is_some_and(Program::unsaved) => LineOutcome::Done,
            (Some(what), Some(t)) => ok(load_lines(r, g, &what, t)),
            _ => LineOutcome::Failed,
        },
        Verb::AssignProcessors => {
            let Some(t) = tab else {
                return LineOutcome::Failed;
            };
            let now = g.run.programs.get(t as usize).map_or(0, |p| p.processors);
            let n = assign_count(g, t, amount);
            if n == now {
                // 493: short of its count, the line's hover says so.
                if matches!(amount, Some(Amount::N(k)) if now < k) {
                    *why = Some(say("line.processors_short", [("program", program_name(t)), ("have", whole(now))]));
                }
                return LineOutcome::Done;
            }
            ok(set_processors(g, t, n))
        }
        Verb::Retire => {
            if let Some(e) = crate::modules::career::retire_blocker(g) {
                return ok(Err(e.into()));
            }
            g.run.retire_asked = true;
            LineOutcome::Ran
        }
        // 359: the clock is the client's; the line's running (`speed_asked`) is the ask. A
        // speed not open yet is `locked`, passed over before it gets here.
        Verb::SetGameSpeed => LineOutcome::Ran,
        // 477: the percent of new Insight that goes to ATLAS; none: all of it.
        Verb::PayAtlas => {
            use crate::modules::atlas;
            let want = match amount {
                Some(Amount::N(n)) => n,
                _ => atlas::WHOLE,
            };
            if atlas::share_blocker(g).is_none() && atlas::share(g) == want {
                return LineOutcome::Done;
            }
            ok(atlas::set_share(g, want))
        }
        // 666: the ransom, once: done while one runs; short of it, as a command short of its cost.
        Verb::PayCipher => {
            use crate::modules::{cipher, economy};
            if cipher::ransom_left(g) > 0 {
                return LineOutcome::Done;
            }
            let needs = BTreeMap::from([(economy::CREDITS.to_string(), cipher::price(r, g))]);
            if let Some(s) = economy::scarcest(g, &needs) {
                g.run.today.shorts.insert(short.to_string(), s);
                economy::note_unmet(g, &needs);
                return LineOutcome::Failed;
            }
            ok(cipher::pay(r, g))
        }
        // 663: a resource's reserve, or the switch for all of them: the player's own settings.
        Verb::Reserve => {
            use crate::modules::reserves;
            let set = match (target, amount) {
                (Some(reserves::ON), None) => Ok(reserves::switch(g, true)),
                (Some(reserves::OFF), None) => Ok(reserves::switch(g, false)),
                (Some(res), Some(Amount::N(n))) => reserves::set(g, res, Reserve::N(n)),
                (Some(res), Some(Amount::Percent(n))) => reserves::set(g, res, Reserve::Percent(n)),
                _ => return LineOutcome::Failed,
            };
            match set {
                Ok(true) => LineOutcome::Ran,
                Ok(false) => LineOutcome::Done,
                Err(e) => ok(Err(e)),
            }
        }
        Verb::Fund => {
            use crate::modules::projects;
            let Some(p) = target.and_then(|id| content().project(id)) else {
                return LineOutcome::Failed;
            };
            if !r.p.programs.fund_verb {
                return LineOutcome::Failed;
            }
            // 405: completed, the line is done (no rate set); not open yet, a wait: not done,
            // not a failure (`fund P 0` is done: nothing to stop).
            if projects::finished(g, p) {
                return LineOutcome::Done;
            }
            // 466: so is an `up to N` line at N, and it ends any funding still set on what it names,
            // whoever set it.
            let up_to = up_to_count(up_to);
            if let Some(n) = up_to.filter(|n| projects::completions(g, p) >= *n) {
                // 478: the row's hover says so on the pass that ended it.
                if projects::stop(g, p, resource.as_deref()) {
                    // A one-resource line ends that cost's rate alone.
                    let (what, project) = (funding(resource.as_deref()), ("project", text(&p.name)));
                    *why = Some(match n {
                        0 => say("line.fund_stopped", [what, project]),
                        n => say("line.fund_complete", [what, project, nth(n)]),
                    });
                }
                return LineOutcome::Done;
            }
            if !projects::unlocked(r, g, p) {
                // 478: a closed project keeps its rates (a faction project under its rank), so 0
                // stops them here too.
                if amount == Some(Amount::N(0)) {
                    let stopped = projects::stop_closed(g, p, resource.as_deref());
                    return if stopped { LineOutcome::Ran } else { LineOutcome::Done };
                }
                // 470: a one-resource line's goal may be met already, its cost paid earlier.
                let met = resource.is_some() && held(r, g, op) == Some(true);
                return if met { LineOutcome::Done } else { LineOutcome::Skipped };
            }
            // The Projects panel's rate, on every cost: N a day (at most the
            // resource's most a day), `max` (405: `all` before) or none the most.
            let rate = |res: &str| fund_rate(r, g, p, res, amount);
            let set = if let (Some(res), None) = (resource, up_to) {
                // It adjusts funding, never restarts it; the row's hover says why it did nothing.
                if let Some(n) = projects::ended_at(g, p, res) {
                    // Named when another of the project's costs still has a rate.
                    let what = funding(g.run.project_rates.contains_key(&p.id).then_some(res.as_str()));
                    let project = ("project", text(&p.name));
                    *why = Some(match n {
                        // An `up to N` whose N is a variable at 0.
                        0 => say("line.fund_ended_zero", [what, project]),
                        n => say("line.fund_ended", [what, project, nth(n)]),
                    });
                    return LineOutcome::Done;
                }
                let want = rate(res);
                projects::fund_one(r, g, p, res, want)
            } else {
                let named = |res: &&String| resource.as_ref().is_none_or(|x| x == *res);
                let want: Vec<(String, Fx)> =
                    p.costs.keys().filter(named).map(|res| (res.clone(), rate(res))).collect();
                projects::fund_line(r, g, p, &want, up_to)
            };
            match set {
                Ok(true) => LineOutcome::Ran,
                Ok(false) => LineOutcome::Done,
                Err(e) => ok(Err(e)),
            }
        }
    }
}

/// A `load pads` or `launch pads` line: its `Done` is a pad not ready, a
/// skip (display: the tab's light), not a run in full (561: but [`at_reserve`]'s).
pub fn pads_line(op: &Op) -> bool {
    matches!(op, Op::Command { command, .. } if content().command(command).is_some_and(|c| c.pads()))
}

/// A `load pads` line (not `launch pads`).
pub fn loads_pads(op: &Op) -> bool {
    matches!(op, Op::Command { command, .. }
        if content().command(command).is_some_and(|c| matches!(c.effect, Some(CommandEffect::LoadPads))))
}

/// (561, 663) A `load pads` line whose pads with room wait on a good at or under its reserve, with
/// nothing else to load: its `Done` is a run in full for the light, as `build ... up to N`'s at N is
/// (a limit, not a goal: no pad line holds an `until done:`).
fn at_reserve(r: &Rules, g: &GameState, op: &Op) -> bool {
    matches!(op, Op::Command { target, .. }
        if loads_pads(op) && crate::modules::shipments::at_reserve(r, g, target.as_deref()))
}

/// One run of a line that repeats (any costed line but a block line): its outcome, or
/// `None` when a `load` into its own tab replaced the program's lines (the day's runs end
/// there; the new lines start at the top on the next day).
fn run_line(
    r: &Rules,
    g: &mut GameState,
    i: usize,
    (src, short): (&str, &str),
    op: &Op,
    why: &mut Option<Said>,
) -> Option<LineOutcome> {
    Some(match op {
        Op::Note { .. }
        | Op::Unparsed { .. }
        | Op::Else {}
        | Op::Continue {}
        | Op::Break {}
        | Op::Breakpoint {}
        | Op::List { .. }
        | Op::Var { .. } => {
            unreachable!("passed over, free")
        }
        Op::If { .. } | Op::ElseIf { .. } | Op::While { .. } | Op::UntilDone {} => {
            unreachable!("a block line is checked once")
        }
        // Done: nothing to buy, the day only.
        // 388 for land: done once that much land is owned in all.
        Op::Build { .. } | Op::BuyLand { .. } if held(r, g, op) == Some(true) => LineOutcome::Done,
        Op::Build { building, .. } => build(r, g, building, short, why),
        Op::BuyLand { .. } => buy_land(r, g, short, why),
        Op::Act { verb: Verb::LoadProgram | Verb::LoadInline, tab: Some(t), .. } if t.at(i as u32) as usize == i => {
            // Loaded into its own tab: the new lines start at the top (their first runs the next day).
            match act(r, g, op, i, short, why) {
                LineOutcome::Ran => return None,
                outcome => outcome,
            }
        }
        Op::Act { .. } => act(r, g, op, i, short, why),
        Op::Assign { shares } => super::share_processors(g, shares, i as u32, why),
        Op::Set { var, value } => set_line(r, g, var, value, why),
        Op::Lookup { var, list, key } => lists::lookup(r, g, i, (var, list, key), why),
        // 328: a count from a variable at 0 or less: done, the day only.
        Op::Command { count: 0, .. } => LineOutcome::Done,
        // 431: `fund <axis> up to rank K` with the axis at K or above: done, the day only.
        Op::Command { up_to_rank: Some(_), .. } if held(r, g, op) == Some(true) => LineOutcome::Done,
        Op::Command { command, target, .. } => {
            // 351: a grouped command runs its target's row.
            let c = content()
                .line_command(command, target.as_deref())
                .expect("set_program checked; `locked` passes over a removed one");
            if c.pads() {
                pad_line(r, g, c, target.as_deref(), (src, short), why)
            } else {
                let outcome = execute(r, g, c, src, short, None);
                // 581: a skipped run changed nothing, so what it had no room for reads as it did then.
                if outcome == LineOutcome::Skipped {
                    *why = no_room(r, g, c);
                }
                // 658: done only because the alert level is full.
                if outcome == LineOutcome::Done && c.warns().is_some() {
                    *why = Some(say("line.alert_full", []));
                }
                outcome
            }
        }
    })
}

/// How a free line passed: why it is locked, if it is; whether it opens a block; whether it is
/// an `else` or `else if` whose chain is already decided.
struct FreeLine {
    lock: Option<String>,
    block: bool,
    decided: bool,
}

/// Passes line `line` (at `depth`) of program `i` without running it (a note, an unparsed
/// line, a `breakpoint`, a list, a decided `else`, a locked line; 463: a `continue` or `break`, which
/// says where) and moves the pointer on.
fn pass_free(
    r: &Rules,
    g: &mut GameState,
    i: usize,
    (line, depth): (usize, u8),
    op: &Op,
    free: FreeLine,
    passed_locked: &mut Vec<usize>,
) {
    let locked = free.lock.is_some();
    // (413) A locked line fails this pass (a block's body is jumped, no result).
    if let (Some(why), false) = (free.lock.clone(), free.block) {
        let result = LineResult {
            kind: ResultKind::Failed,
            outcome: LineOutcome::Failed,
            short: None,
            locked: Some(why),
            why: None,
            troubled: true,
            runs: Runs::default(),
        };
        g.run.programs[i].results.set(line, result);
        // (543) It has its own standing note (`programs::locked`).
        g.run.programs[i].results.keep(line, None);
        passed_locked.push(line);
    }
    // (456) A locked `else if` ends its chain with no branch run: the false ones above it count.
    if let (Op::ElseIf { .. }, false) = (op, free.decided) {
        let entries = &g.run.programs[i].entries;
        let above = (0..line)
            .rev()
            .find(|&j| entries[j].depth == depth && matches!(entries[j].op, Op::If { .. } | Op::ElseIf { .. }));
        if let Some(b) = above {
            note_skipped(r, g, i, b);
        }
    }
    let to = match op {
        Op::Continue {} | Op::Break {} if !locked => jump_loop(r, g, i, line, matches!(op, Op::Break {})),
        // Locked: the rest of its chain goes with it (438: a locked `else if` too,
        // as the `if` under an `else` it stands for).
        Op::If { .. } | Op::ElseIf { .. } if !free.decided => {
            let to = jump_chain(g, i, line, depth, free.lock.unwrap_or_default());
            land(r, g, i, line, to, false)
        }
        Op::Else {} | Op::ElseIf { .. } | Op::While { .. } | Op::UntilDone {} => {
            let to = jump_body(g, i, line, free.lock.map_or(How::Taken, How::Locked));
            land(r, g, i, line, to, false)
        }
        _ => {
            let next = g.run.programs[i].wrap(line + 1);
            land(r, g, i, line, next, false)
        }
    };
    let p = &mut g.run.programs[i];
    p.step = 0;
    p.entry = to as u32;
    // (413) Back at the top, and this step goes on into the new pass: it starts now.
    // What this step itself marked on the way (a locked line at the bottom, which
    // would otherwise never show red) stays.
    if to == p.top() {
        let kept: Vec<_> = passed_locked.iter().filter_map(|&l| p.results.get(l).cloned().map(|x| (l, x))).collect();
        p.results.clear();
        for (l, x) in kept {
            p.results.set(l, x);
        }
    }
}

/// (413) Records the day's runs of line `line`: its result this pass, and (430) a repeated
/// command line's day in its pass's record (the gutter's segments). `why`: [`LineResult::why`].
fn note_runs(
    g: &mut GameState,
    (i, line): (usize, usize),
    short: &str,
    (shown, why): (LineOutcome, Option<Said>),
    day: &Runs,
    count: u32,
) {
    let p = &mut g.run.programs[i];
    // (413) The line's result this pass: a repeated command line's over all its days.
    let mut runs = match p.results.get(line) {
        Some(was) if count > 1 && p.step > 0 && was.locked.is_none() => was.runs,
        _ => Runs::default(),
    };
    runs.add_day(day);
    // (561) A pad line keeps an earlier day's shortage for its pass: no failure says it. (651) Its
    // unpaid upkeep too, until a later day is skipped for another reason.
    let (earlier, earlier_why) = match p.results.get(line) {
        Some(was) if runs.runs > day.runs && pads_line(&p.entries[line].op) => {
            (was.short.clone(), was.why.clone().filter(|_| day.skipped == 0))
        }
        _ => (None, None),
    };
    let short_of = g.run.today.shorts.get(short).cloned().or(earlier);
    // What it was short of says more than the refusal's words.
    let why = why.or(earlier_why).filter(|_| short_of.is_none());
    let kind = runs.kind();
    let troubled = day.failed + day.skipped > 0;
    let result = LineResult { kind, outcome: shown, short: short_of, locked: None, why, troubled, runs };
    // (543) The note beside it, until it runs again: this day's trouble (a repeated line's later
    // day all in full clears an earlier day's), in the words of the pass so far.
    let full = day.idle_for(Idle::Full);
    let trouble = shown == LineOutcome::Skipped
        || (matches!(kind, ResultKind::Failed | ResultKind::Partial) && (troubled || full > 0));
    p.results.keep(line, trouble.then(|| result.clone()));
    p.results.set(line, result);
    if count > 1 {
        // A pass's first day starts its record afresh.
        let rep = p.repeats.entry(line as u32).or_default();
        if p.step == 0 {
            *rep = Repeat::default();
        }
        let bit = if rep.done < u8::BITS { 1 << rep.done } else { 0 };
        let met = day.idle_for(Idle::AtReserve);
        if day.did == 0 && day.failed > 0 {
            rep.failed += 1;
            rep.first_fails |= bit;
        } else if day.did == 0 && met < day.runs {
            // Every run skipped at its cap (417: a `buy`'s done, drawn with the cap's skips).
            if full == day.runs {
                rep.full += 1;
            }
            rep.skipped += 1;
            rep.first_skips |= bit;
        } else if day.did + met < day.runs {
            rep.partial += 1;
            rep.first_partials |= bit;
        }
        rep.done += 1;
    }
}

/// Program `i`'s step of the day, with `k` processors running on it (430, Matt: processors
/// repeat, they never make a program read faster). Free lines (notes, unparsed and
/// locked lines; a locked `if` with its body and every later branch of its chain, a locked
/// `while` with its body; an `else`, or 438 an `else if`, reached from a branch's body, with
/// its own body; 463: a `continue` or `break`, which moves the pointer: [`jump_loop`]) are
/// passed over until a line that costs the day. An `if`, `while` or
/// `until done:` is checked once and can't fail, and so is an `else if` the branch before
/// it sent the pointer to; a false one jumps its whole body (an `if`'s or `else if`'s onto
/// the chain's next `else if`, or into an `else`'s body, when one follows). Any other line runs once per processor, one run after
/// another, each paying its own costs: the runs end early at a run that finds nothing
/// left to do (done: an `up to N` at its target, a goal already held, no pad left; but a
/// `buy` found full goes on, 417's "bought 1 of 3, at cap") or when a run cuts the
/// program's processors below the runs done. Then the pointer moves once (a repeated
/// command line after `count` days) and every `while` around the line is checked again,
/// once ([`land`]). A whole loop of free lines idles the day. (524) The `var` lines at the top are no
/// part of that loop: the pointer never stands on one.
/// (645) `alone`: the line is run again out of turn ([`super::retry::step_again`], which puts the
/// pointer back), so nothing moves after it. Returns whether the line's days are done; `None` when it
/// loaded over its own tab.
pub(super) fn step_line(r: &Rules, g: &mut GameState, i: usize, src: &str, k: u32, alone: bool) -> Option<bool> {
    let (n, top) = (g.run.programs[i].entries.len(), g.run.programs[i].top());
    // (413) The pointer wrapped since the last step: this one starts a new pass.
    let results = &mut g.run.programs[i].results;
    if results.stale {
        results.clear();
    }
    // (413) The locked lines this step passed: a wrap inside the step keeps their results.
    let mut passed_locked: Vec<usize> = Vec::new();
    for _ in top..n {
        // (438) An `else if` is checked only when the branch before it just sent the pointer
        // here; whichever line this is, the mark is spent.
        let sent = g.run.programs[i].else_if.take() == Some(g.run.programs[i].entry);
        let p = &g.run.programs[i];
        let line = p.entry as usize;
        // 328, 487: the line's variables read their values now, once for the day: its number's and
        // its target's.
        let op = resolved(r, g, &p.entries[line]).into_owned();
        let depth = p.entries[line].depth;
        // (446) An `else` standing where an `else if` waited (an edit): every branch above it
        // was false, so its body runs.
        if sent && matches!(op, Op::Else {}) && p.entries.get(line + 1).is_some_and(|e| e.depth > depth) {
            g.run.programs[i].entry += 1;
            continue;
        }
        let short = format!("{src}:{line}");
        // The line's note is today's last run's.
        g.run.today.shorts.remove(&short);
        // A run's outcome, and the tab's tally of runs (display: its light):
        // a failure; a skip (an output would pass its cap, but 417 a `buy`'s is done and
        // counts in full, `load`/`launch pads`
        // with no pad ready or (561) short of what it takes, or 395 a `load` into a tab with unsaved edits) or a run that noted a short, neither; anything else in full (a verb with its
        // goal already met is done, like `build ... up to N`).
        // (395) A `load` held back by its tab's unsaved edits likewise: its `Done` is no load.
        let held_by = load_blocked(r, g, i as u32, &op);
        let blocked = held_by.is_some();
        // (393) A pad line whose count is a variable at 0 is done as any command's is: in full.
        let verb = blocked || pads_line(&op) && !matches!(op, Op::Command { count: 0, .. });
        // 293: a `pick` on a row not reached yet is skipped, not trouble: in full. (405) So is
        // a `fund` line whose project isn't open yet: a wait.
        let pick = matches!(op, Op::Act { verb: Verb::Pick | Verb::Fund, .. });
        // (413) Blocks never fail: no result of their own.
        let block = matches!(op, Op::If { .. } | Op::ElseIf { .. } | Op::While { .. } | Op::UntilDone {});
        // (430) Any line but a block runs once per processor running on the program today.
        // A command but a pad line: done with no rank to reach, it was a `buy` found full (417).
        let command = matches!(&op, Op::Command { count, .. } if *count > 0) && !pads_line(&op);
        // 431: a Fund line with `up to rank K`: done at its target ends the day's runs, as
        // an `up to N` line's does.
        let ranked = matches!(&op, Op::Command { up_to_rank: Some(_), .. });
        let at_rank = |g: &GameState| ranked && held(r, g, &op) == Some(true);
        // Why a done run had nothing to do, for a line that counts those apart.
        let idle = |g: &GameState| match &op {
            // 417: a `buy` at its cap; 658: a `warn earth` with the alert level full.
            _ if command && !at_rank(g) => Some(Idle::Full),
            Op::Command { count: 1.., .. } if loads_pads(&op) => Some(Idle::AtReserve),
            _ => None,
        };
        // Counts one run in the tab's tally and says how it went, as the line's result counts it.
        let mark = |g: &mut GameState, o: LineOutcome| {
            let short_of = g.run.today.shorts.contains_key(&short);
            let unready = verb && !at_reserve(r, g, &op);
            let run = match o {
                LineOutcome::Failed => RunKind::Failed,
                LineOutcome::Skipped if pick => RunKind::Did,
                LineOutcome::Skipped => RunKind::Skipped,
                LineOutcome::Done if unready => RunKind::Skipped,
                _ if short_of => RunKind::Skipped,
                LineOutcome::Done => idle(g).map_or(RunKind::Did, RunKind::Idle),
                _ => RunKind::Did,
            };
            let t = g.run.today.steps.entry(i as u32).or_default();
            t.taken += 1;
            match run {
                RunKind::Did | RunKind::Idle(_) => t.full += 1,
                RunKind::Failed => t.failed += 1,
                RunKind::Skipped => {}
            }
            run
        };
        // Free, never run, no outcome: notes, unparsed lines and lines this
        // run hasn't unlocked (programs-locked.md, *Locked lines*). A locked `if` or
        // `while` passes over its body too.
        // An `else` reached here comes from its `if`'s body (a false `if`
        // jumps into its body): it passes over its own body.
        // (438) An `else if` reached the same way (its chain is decided) likewise.
        let is_else_line = matches!(op, Op::Else {}) || (matches!(op, Op::ElseIf { .. }) && !sent);
        // 416: a `breakpoint` is free; its passing is noted for the page.
        if matches!(op, Op::Breakpoint {}) {
            g.run.today.breakpoints.0.push((i as u32, line as u32));
        }
        // 463: `continue` and `break` are free too, once unlocked: locked, they are passed over.
        let free = op.is_text() || is_else_line || op.is_free_control();
        let lock = if op.is_text() || is_else_line { None } else { locked(r, g, &g.run.programs[i].entries[line]) };
        if free || lock.is_some() {
            pass_free(r, g, i, (line, depth), &op, FreeLine { lock, block, decided: is_else_line }, &mut passed_locked);
            continue;
        }
        // 441: a `load` its tab's unsaved edits hold back, noted as it runs (a later line today
        // may leave that tab saved).
        if let Some(tab) = held_by {
            g.run.today.held_loads.0.push((i as u32, line as u32, tab));
            super::retry::note_broken(g, i as u32, line as u32);
        }
        if let Some((outcome, to, send)) = check_block(r, g, i, (line, depth), &op) {
            mark(g, outcome);
            g.run.today.lines.entry(i as u32).or_default().insert(line as u32, outcome);
            g.run.programs[i].results.pass(line, outcome);
            note_pass(r, g, i, line, &op, outcome);
            let to = land(r, g, i, line, to, true);
            let p = &mut g.run.programs[i];
            p.step = 0;
            p.entry = to as u32;
            // (438) The next `else if` is checked only if the pointer did land on it (a
            // `while` around the chain turning false takes it elsewhere).
            p.else_if = send.filter(|&l| l == to as u32);
            p.results.stale |= to == top;
            return Some(true);
        }
        let mut day = Runs::default();
        let (mut any_ran, mut any_failed, mut any_skipped) = (false, false, false);
        let mut last = LineOutcome::Done;
        // 468: the last failed run's reason (470: or why a line did nothing), for the row's hover.
        let mut why = None;
        // 487: a value of the right type the line can't take: it fails, once a day.
        let unfit = {
            let e = &g.run.programs[i].entries[line];
            // 607: so does a division by a variable at 0.
            let zero = variables::zero_divisor(g, e).map(|v| say("line.divide_zero", [("name", text(v))]));
            zero.or_else(|| variables::value_error(r, g, e).map(|why| refused(&why)))
        };
        // A run (`assign processors`) may cut this program's processors: the runs stop at
        // the new count.
        while day.runs < k.min(g.run.programs[i].processors) {
            let ran = match &unfit {
                Some(reason) => Some(failed(&mut why, reason.clone())),
                None => run_line(r, g, i, (src, &short), &op, &mut why),
            };
            let Some(outcome) = ran else {
                // A load into its own tab: the lines are new, the day's runs end here.
                let tally = g.run.today.steps.entry(i as u32).or_default();
                tally.taken += 1;
                tally.full += 1;
                return None;
            };
            // Nothing left to do: the day's runs end here, a later one unmarked (the line
            // did what there was). 417: a `buy` found full is counted, each run.
            let spent = outcome == LineOutcome::Failed && unfit.is_some();
            let ends = (outcome == LineOutcome::Done && (!command || at_rank(g))) || spent;
            if ends && day.runs > 0 {
                // 561: a Load short of energy after one that ran is a run skipped, and counted;
                // pads left full by a Launch that ran are not named, as with one processor.
                let short_now = pads_line(&op) && g.run.today.shorts.contains_key(&short);
                if !short_now {
                    // Not counted, so its reason (651) isn't the line's.
                    if pads_line(&op) {
                        why = None;
                    }
                    break;
                }
                if !loads_pads(&op) {
                    g.run.today.shorts.remove(&short);
                    break;
                }
            }
            day.add(mark(g, outcome));
            any_ran |= outcome == LineOutcome::Ran;
            any_failed |= outcome == LineOutcome::Failed;
            any_skipped |= outcome == LineOutcome::Skipped;
            last = outcome;
            if ends {
                break;
            }
        }
        day.per_day = day.runs;
        // The day's outcome for the gutter: it ran if any run did, else as its last run went.
        let shown = if any_ran { LineOutcome::Ran } else { last };
        g.run.today.lines.entry(i as u32).or_default().insert(line as u32, shown);
        // 359, 416: what the page stops on, noted now (446: a later line today may load over
        // this tab).
        if super::is_load_line(&g.run.programs[i].entries[line]) {
            // 442: one held back names the tab whose edits held it.
            why = match held_by {
                Some(tab) => Some(super::load_held_why(tab)),
                None if any_failed => {
                    let entry = g.run.programs[i].entries[line].clone();
                    super::load_failure(r, g, i as u32, &entry)
                }
                None => None,
            };
        }
        note_for_page(g, (i as u32, line as u32), shown, &op, &why);
        // 374: for an `until done` pass the line is not done with any run failed or skipped;
        // an `up to N` line by what is owned after the day's runs.
        let passed = if any_failed {
            LineOutcome::Failed
        } else if any_skipped {
            LineOutcome::Skipped
        } else if any_ran {
            LineOutcome::Ran
        } else {
            last
        };
        note_pass(r, g, i, line, &op, passed);
        let count = match &op {
            Op::Command { count, .. } => *count,
            _ => 1,
        };
        // 431: at its rank the line is through, whatever days its count has left. 658: so is a
        // `warn earth` once the alert level is full, which never falls in a timeline.
        let met = at_rank(g) || (warns(&op) && crate::modules::scouts::alert_full(r, g));
        note_runs(g, (i, line), &short, (shown, why), &day, count);
        let p = &mut g.run.programs[i];
        p.step += 1;
        // 374: in an `until done` body a failed run moves on to the next line (the
        // pass is already not done), so cheaper lines still go ahead.
        let moves_on =
            any_failed && loops_around(&p.entries, line).iter().any(|&u| matches!(p.entries[u].op, Op::UntilDone {}));
        // A repeated command line stays lit for `count` days. 311: a `while` around it is
        // checked after each day; false, the pass ends there and the pointer leaves the body.
        let through = p.step >= count || moves_on || met;
        if alone {
            return Some(through);
        }
        // 524: read now: a `load` that just ran may have made a red `var` line of this program read.
        let (top, next) = (p.top(), p.wrap(line + 1));
        let to = land(r, g, i, line, if through { next } else { line }, true);
        if through || to != line {
            let p = &mut g.run.programs[i];
            p.step = 0;
            p.entry = to as u32;
            // (413) Back at the top (a loop going round lands below its block line, never
            // there): the pass is over.
            p.results.stale |= to == top;
        }
        return Some(through);
    }
    Some(true)
}

/// (328, 466, 487) The line's instruction with its variables' values now in it: its target's, (616) a
/// `load` line's name's ([`variables::named`]), its own number's ([`with_var`]) and a `fund` line's `up to`. A
/// condition's and an `X = value` line's readings keep theirs ([`reading`] reads them).
pub fn resolved<'a>(r: &Rules, g: &GameState, e: &'a Entry) -> Cow<'a, Op> {
    let mut op = match variables::named(g, e) {
        Cow::Borrowed(e) => Cow::Borrowed(&e.op),
        Cow::Owned(e) => Cow::Owned(e.op),
    };
    if let Some(v) = &e.var {
        op = Cow::Owned(with_var(r, g, op.into_owned(), v));
    }
    if let Op::Act { up_to: Some(UpTo::Var(v)), .. } = &e.op {
        if let Op::Act { up_to, .. } = op.to_mut() {
            *up_to = Some(UpTo::N(variables::count(g, v)));
        }
    }
    op
}

/// (328) The line's own number from variable `v`'s value now, whole and at least 0: a
/// command's count, `build`'s and `buy land`'s `up to`, a verb's amount (`send science`'s down to the
/// funnel's step, at most 100; `pay atlas`'s and a `reserve` line's percent at most 100).
fn with_var(r: &Rules, g: &GameState, op: Op, v: &str) -> Op {
    let n = variables::count(g, v);
    match op {
        Op::Command { command, target, up_to_rank, .. } => Op::Command { command, target, count: n, up_to_rank },
        Op::Build { building, up_to: Some(_) } => Op::Build { building, up_to: Some(n) },
        Op::BuyLand { up_to: Some(_) } => Op::BuyLand { up_to: Some(n) },
        Op::Act { verb, target, resource, tab, amount: Some(Amount::N(_)), up_to } => {
            let n = if verb == Verb::SendScience {
                let step = r.p.earth_tech.funnel_step.max(1);
                n.min(100) / step * step
            } else if verb == Verb::PayAtlas {
                n.min(crate::modules::atlas::WHOLE)
            } else {
                n
            };
            Op::Act { verb, target, resource, tab, amount: Some(Amount::N(n)), up_to }
        }
        Op::Act { verb, target, resource, tab, amount: Some(Amount::Percent(_)), up_to } => {
            let n = n.min(crate::modules::reserves::WHOLE);
            Op::Act { verb, target, resource, tab, amount: Some(Amount::Percent(n)), up_to }
        }
        // `X = X + STEP`: the step's value as it is (not rounded).
        Op::Set { var, mut value } => {
            if let Some(by) = value.step_mut() {
                *by = variables::value(g, v);
            }
            Op::Set { var, value }
        }
        op => op,
    }
}

/// (328, 487) An `X = value` line: a number variable takes a number, a reading's value now (a
/// resource alone: its amount), or itself plus, minus, times or (607) over a number; any other takes a name
/// or (616) a text ([`variables::name_given`]). A reading that reads nothing leaves it as it was: failed.
fn set_line(r: &Rules, g: &mut GameState, var: &str, value: &SetValue, why: &mut Option<Said>) -> LineOutcome {
    if variables::kind(g, var).is_some_and(|k| k != VarType::Number) {
        let Some(new) = variables::name_given(g, var, value) else {
            return LineOutcome::Failed;
        };
        variables::put(r, g, var, new);
        return LineOutcome::Ran;
    }
    let now = variables::value(g, var);
    let new = match value {
        SetValue::Number(v) => *v,
        SetValue::Reading(w) => match reading(r, g, w) {
            Some(v) => v,
            None => return failed(why, no_value(crate::program_text::reading_text(w))),
        },
        SetValue::Add(v) => now.saturating_add(*v),
        SetValue::Sub(v) => now.saturating_sub(*v),
        SetValue::Mul(v) => now.saturating_mul(*v),
        // A divisor of 0 never gets here (`check_line`, `variables::zero_divisor`).
        SetValue::Div(v) if *v == Fx::ZERO => return LineOutcome::Failed,
        SetValue::Div(v) => now.saturating_div(*v),
        // A number takes no name or text (`check_line`).
        SetValue::Name(_) | SetValue::Text(_) => return LineOutcome::Failed,
    };
    g.run.variables.insert(var.to_string(), VarValue::Number(new));
    LineOutcome::Ran
}

/// Each program in order takes one step of its day ([`step_line`]): its pointer moves at most
/// one costed line, which runs once per processor running on the program (430). The first
/// day `logic_unlock_processors` processors work latches the career's [`LOGIC_FLAG`].
pub fn run(r: &Rules, g: &mut GameState) {
    if !g.career.flags.contains(LOGIC_FLAG) && processors(g) >= r.p.programs.logic_unlock_processors {
        // No unlock to log where Conditional Logic had already opened those lines.
        if !if_unlocked(g) {
            g.note("unlock", LOGIC_FLAG);
        }
        g.career.flags.insert(LOGIC_FLAG.to_string());
    }
    let running = running(g);
    for i in 0..g.run.programs.len() {
        let src = format!("program:{i}");
        // An earlier program's line (`run data_center 0`) may have cut this one's
        // processors today: it runs at the new count.
        let k = running[i].min(g.run.programs[i].processors);
        let p = &g.run.programs[i];
        // 524: nothing but `var` lines: nothing to run.
        let runs = k > 0 && p.top() < p.entries.len();
        // 645: a line to be run again takes the day; the pointer waits.
        if runs && !super::retry::step_again(r, g, i, &src, k) {
            step_line(r, g, i, &src, k, false);
        }
    }
}
