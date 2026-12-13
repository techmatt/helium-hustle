//! The side-content driver (206): the debug autopilot's driver that goes after side
//! quests and milestones (docs/simulator-measuring.md, *Accelerators*). Since 200 the one player
//! plays its goal and nothing plays side content; this driver is the expert
//! (an inner author, every main-quest choice its own) with a layer on top that, at each
//! look, takes the first open side step it knows how to pursue and acts toward it.
//!
//! What it wants comes from the data: the side quests started and not done (the view's
//! `side_quests`, their conditions from content) and the milestones not met
//! (`configs/sim/milestones.json`, built in). Content-blind as docs/rulings/sim-players.md
//! asks of players: it names no building, command or research; it follows what a
//! condition names through each row's own requirements. It belongs to the autopilot only
//! (`autopilot::DEFAULT_AGENT`): not a sim tier, and no read or search plays it.
//!
//! It knows these kinds (any other is left to the drivers' own play): a building owned, a
//! research bought this run, commands used in the career, research bought this run up to a
//! count, and a rank on every ideology axis. After a timeline's end it also funds again the
//! global projects no main quest asks for ([`refund`]).

use std::collections::BTreeSet;

use hh_core::content::{content, Condition, Requirement, Visibility};
use hh_core::state::Entry;
use hh_core::{Action, GameState};

use super::{amount, command_unlocked, made, roles, Agent, Player};
use crate::milestones::{Milestones, When};

/// One thing a side step needs, as the layer pursues it.
#[derive(Debug, Clone, PartialEq, Eq)]
enum Want {
    /// At least this many of a building owned.
    Own(String, u32),
    /// A research bought this run.
    Research(String),
    /// One command of the group used in the career.
    Use(Vec<String>),
    /// At least this many research bought this run.
    ResearchCount(usize),
    /// The career's best rank on every axis at least this.
    RankEach(i64),
    /// One launch this run paying at least this many credits (207).
    Launch(hh_core::Fx),
}

impl Want {
    fn met(&self, g: &GameState) -> bool {
        match self {
            Want::Own(b, n) => g.owned(b) >= *n,
            Want::Research(r) => g.run.research.contains(r),
            Want::Use(group) => group.iter().any(|c| g.career.used_commands.contains(c)),
            Want::ResearchCount(n) => g.run.research.len() >= *n,
            Want::RankEach(rank) => hh_core::content::AXES
                .iter()
                .all(|a| g.career.max_ideology_ranks.get(*a).copied().unwrap_or(0) >= *rank),
            Want::Launch(amount) => g.run.stats.best_launch >= *amount,
        }
    }
}

/// What a milestone's condition needs, as wants (none for a kind the layer can't pursue).
fn milestone_wants(w: &When, out: &mut Vec<Want>) -> bool {
    match w {
        When::Building { building, count } => out.push(Want::Own(building.clone(), *count)),
        When::Research { research } => out.push(Want::Research(research.clone())),
        When::CommandsUsed { groups } => out.extend(groups.iter().map(|g| Want::Use(g.clone()))),
        When::AllOf { of } => {
            let mut v = Vec::new();
            if !of.iter().all(|x| milestone_wants(x, &mut v)) {
                return false;
            }
            out.extend(v);
        }
        _ => return false,
    }
    true
}

/// What a side quest's condition needs.
fn quest_wants(c: &Condition) -> Option<Vec<Want>> {
    Some(vec![match c {
        Condition::BuildingOwned { building, count } => Want::Own(building.clone(), *count),
        Condition::ResearchCompleted { research } => Want::Research(research.clone()),
        Condition::ResearchCount { count } => Want::ResearchCount(*count as usize),
        Condition::IdeologyRankEach { rank } => Want::RankEach(*rank),
        Condition::LaunchCredits { amount } => Want::Launch(*amount),
        _ => return None,
    }])
}

/// The side-content driver: an inner player and the side layer over it.
pub struct Side {
    inner: Box<dyn Agent>,
    /// Each milestone's wants, in file order (those of a kind it can pursue).
    milestones: Vec<(String, Vec<Want>)>,
    /// Milestones seen met while it played: not pursued again (a run-scoped one, such as
    /// a building count, need not hold in a later run).
    done: BTreeSet<String>,
    /// Pads the layer paused (207): held from loading or launching while a want needs it;
    /// let go when none does.
    held: BTreeSet<u32>,
    note: String,
}

impl Side {
    pub fn new(inner: Box<dyn Agent>) -> Result<Side, String> {
        let ms = Milestones::from_json(include_str!("../../../../configs/sim/milestones.json"))?;
        let milestones = ms
            .milestones
            .iter()
            .filter_map(|m| {
                let mut v = Vec::new();
                milestone_wants(&m.when, &mut v).then(|| (m.id.clone(), v))
            })
            .collect();
        Ok(Side { inner, milestones, done: BTreeSet::new(), held: BTreeSet::new(), note: String::new() })
    }

    /// Each open step's first want still open: the side quests started and not done (the
    /// view's, content order), then the milestones not met (file order).
    fn open(&mut self, p: &mut Player) -> Vec<(String, Want)> {
        let quests: Vec<String> = p.view().side_quests.iter().filter(|q| !q.done).map(|q| q.id.to_string()).collect();
        let g = p.state();
        let c = content();
        let mut out = Vec::new();
        for q in &quests {
            let Some(e) = c.events.iter().find(|e| e.id == *q) else { continue };
            if let Some(w) = quest_wants(&e.condition).and_then(|ws| ws.into_iter().find(|w| !w.met(g))) {
                out.push((e.id.clone(), w));
            }
        }
        for (id, wants) in &self.milestones {
            if self.done.contains(id) {
                continue;
            }
            match wants.iter().find(|w| !w.met(g)) {
                Some(w) => out.push((id.clone(), w.clone())),
                None => {
                    self.done.insert(id.clone());
                }
            }
        }
        out
    }

    /// Acts toward `want`; returns what it is doing.
    fn pursue(&self, p: &mut Player, want: &Want) -> String {
        match want {
            Want::Own(b, n) => get_building(p, b, *n, 0),
            Want::Research(r) => get_research(p, r, 0),
            Want::Use(group) => use_command(p, group),
            Want::ResearchCount(n) => research_count(p, *n),
            Want::RankEach(rank) => rank_each(p, *rank),
            Want::Launch(amount) => big_launch(p, *amount),
        }
    }

    /// The pads the open wants hold (207), paused; those held before and no longer wanted
    /// let go. A command wanted whose input is a pad's good, short of one execution: the
    /// pads carrying it stop loading until the command has run (a base that ships all its
    /// stock never runs it). A launch wanted: the last pad, once full, waits for a payout
    /// that reaches it ([`big_launch`] launches it then).
    fn hold(&mut self, p: &mut Player, open: &[(String, Want)]) -> Option<String> {
        let v = p.view();
        let mut hold = BTreeSet::new();
        for (_, w) in open {
            match w {
                Want::Use(group) => {
                    let Some(cmd) = group.iter().find(|c| command_unlocked(v, c)) else { continue };
                    let Some(row) = content().commands.iter().find(|x| x.id == *cmd) else { continue };
                    for (res, cost) in &row.costs {
                        if amount(v, res) < *cost {
                            hold.extend(
                                v.pads
                                    .iter()
                                    .enumerate()
                                    .filter(|(_, x)| x.good.as_deref() == Some(res.as_str()))
                                    .map(|(i, _)| i as u32),
                            );
                        }
                    }
                }
                Want::Launch(want) => {
                    if let Some((i, pad)) = v.pads.iter().enumerate().next_back() {
                        if pad.cargo >= pad.capacity && pad.pays < *want {
                            hold.insert(i as u32);
                        }
                    }
                }
                _ => {}
            }
        }
        let pads = v.pads.len() as u32;
        let set: Vec<(u32, bool)> = (0..pads)
            .filter_map(|i| {
                let paused = v.pads[i as usize].paused;
                if hold.contains(&i) && !paused {
                    Some((i, true))
                } else if !hold.contains(&i) && self.held.contains(&i) && paused {
                    Some((i, false))
                } else {
                    None
                }
            })
            .collect();
        for (pad, paused) in &set {
            let _ = p.apply(&Action::SetPadPaused { pad: *pad, paused: *paused });
        }
        self.held = hold;
        (!self.held.is_empty()).then(|| format!("holding pads {:?}", self.held))
    }
}

/// Depth past which a requirement chain is not followed (content has short ones).
const DEPTH: u32 = 8;

/// Follows a building's or command's requirement.
fn get_requirement(p: &mut Player, r: &Requirement, depth: u32) -> String {
    match r {
        Requirement::Research { research } => get_research(p, research, depth + 1),
        Requirement::Building { building, count } => get_building(p, building, *count, depth + 1),
        _ => "waits on a requirement it can't buy".to_string(),
    }
}

/// A research, its required research first, or what reveals it (a research or building
/// its visibility names).
fn get_research(p: &mut Player, id: &str, depth: u32) -> String {
    if depth > DEPTH {
        return format!("{id}: too deep");
    }
    let v = p.view();
    let Some(r) = v.research.iter().find(|r| r.id == id) else { return format!("{id}: not in the view") };
    if r.done {
        return format!("{id}: done");
    }
    if r.visible {
        if let Some(q) = r.requires.filter(|q| v.research.iter().any(|x| x.id == *q && !x.done)) {
            let q = q.to_string();
            return get_research(p, &q, depth + 1);
        }
        if r.affordable {
            let a = Action::Research { research: id.to_string() };
            return match p.apply(&a) {
                Ok(()) => format!("researched {id}"),
                Err(e) => format!("{id}: {e}"),
            };
        }
        return format!("{id}: saving science");
    }
    let Some(row) = content().research.iter().find(|x| x.id == id) else { return format!("{id}: no row") };
    match reveal(&row.visible_when, p.state()) {
        Some(Reveal::Research(q)) => get_research(p, &q, depth + 1),
        Some(Reveal::Building(b, n)) => get_building(p, &b, n, depth + 1),
        None => format!("{id}: waits on its reveal"),
    }
}

enum Reveal {
    Research(String),
    Building(String, u32),
}

/// The first research or building a visibility names that does not hold yet.
fn reveal(vis: &Visibility, g: &GameState) -> Option<Reveal> {
    match vis {
        Visibility::ResearchPurchased { research } if !g.run.research.contains(research) => {
            Some(Reveal::Research(research.clone()))
        }
        Visibility::BuildingCount { building, count } if g.owned(building) < *count => {
            Some(Reveal::Building(building.clone(), *count))
        }
        Visibility::AllOf { all: xs } | Visibility::AnyOf { any: xs } => xs.iter().find_map(|x| reveal(x, g)),
        _ => None,
    }
}

/// `n` of a building owned: its requirement first, land when that is what it lacks.
fn get_building(p: &mut Player, id: &str, n: u32, depth: u32) -> String {
    if depth > DEPTH {
        return format!("{id}: too deep");
    }
    let v = p.view();
    let Some(b) = v.building(id) else { return format!("{id}: not in the view") };
    if b.owned >= n {
        return format!("{id}: owned");
    }
    if !b.unlocked {
        let req = b.requires.clone();
        return get_requirement(p, &req, depth);
    }
    if b.affordable {
        let a = b.buy.clone();
        return match p.apply(&a) {
            Ok(()) => format!("bought {id}"),
            Err(e) => format!("{id}: {e}"),
        };
    }
    if b.short.iter().any(|s| s == "land") && v.can_buy_land && p.apply(&Action::BuyLand).is_ok() {
        return format!("land for {id}");
    }
    format!("{id}: saving")
}

/// A command of `group` run: an unlocked one on a program of its own, else the first's
/// requirement.
fn use_command(p: &mut Player, group: &[String]) -> String {
    let v = p.view();
    if let Some(cmd) = group.iter().find(|c| command_unlocked(v, c)) {
        let cmd = cmd.clone();
        return run_on_side(p, &cmd, 1, true);
    }
    let c = content();
    match group.iter().find_map(|id| c.commands.iter().find(|x| x.id == *id)) {
        Some(row) => get_requirement(p, &row.requires, 0),
        None => "no such command".to_string(),
    }
}

/// One launch paying `want` credits (207): any pad whose pay reaches it now is launched;
/// else the last pad carries the good worth most a unit at demand 1 (the config's base
/// values) of those the base has or makes, and [`Side::hold`] keeps it full until its
/// pay reaches `want` (`pays`: the credits paid, as a best launch counts them, 297).
fn big_launch(p: &mut Player, want: hh_core::Fx) -> String {
    let v = p.view();
    if let Some(i) = v.pads.iter().position(|x| x.can_launch && x.pays >= want) {
        return match p.apply(&Action::Launch { pad: i as u32 }) {
            Ok(()) => format!("launched pad {i}"),
            Err(e) => format!("pad {i}: {e}"),
        };
    }
    let Some(last) = v.pads.len().checked_sub(1) else { return "no pad".to_string() };
    let values = p.session().rules.config.module("shipments").map(|m| m.fx_map("base_values")).unwrap_or_default();
    let v = p.view();
    let best = values
        .iter()
        .filter(|(g, _)| made(v, g) || amount(v, g) > hh_core::Fx::ZERO)
        .max_by_key(|(_, x)| **x)
        .map(|(g, _)| g.clone());
    let pad = &v.pads[last];
    if pad.cargo == hh_core::Fx::ZERO && best.is_some() && pad.good != best {
        let _ = p.apply(&Action::SetPadGood { pad: last as u32, good: best.clone() });
    }
    let pad = &p.view().pads[last];
    format!(
        "pad {last} on {} ({} of {}, pays {})",
        pad.good.as_deref().unwrap_or("-"),
        pad.cargo.floor_int(),
        pad.capacity.floor_int(),
        pad.pays.floor_int()
    )
}

/// Research bought this run up to `n`: the cheapest open one, as long as science lasts.
fn research_count(p: &mut Player, n: usize) -> String {
    let mut bought = 0;
    while p.state().run.research.len() < n {
        let v = p.view();
        let next = v
            .research
            .iter()
            .filter(|r| {
                r.visible
                    && !r.done
                    && r.affordable
                    && r.requires.is_none_or(|q| v.research.iter().any(|x| x.id == q && x.done))
            })
            .min_by_key(|r| r.cost)
            .map(|r| r.id.to_string());
        let Some(id) = next else { break };
        if p.apply(&Action::Research { research: id }).is_err() {
            break;
        }
        bought += 1;
    }
    format!("research count: {bought} bought, {} of {n}", p.state().run.research.len())
}

/// Every axis at `rank`: the one with the lowest career best funded on a program of its
/// own with two thirds of the processors, and no other axis funded meanwhile (funding one
/// axis lowers the others). Not while the main quest asks for a rank itself: the inner
/// player's own axis comes first then.
fn rank_each(p: &mut Player, rank: i64) -> String {
    if p.view().quest.as_ref().is_some_and(|q| q.kind.starts_with("ideology_rank")) {
        return "the main quest's rank first".to_string();
    }
    // Of the axes short of it, the one scored highest this run: one at a time (by the
    // lowest career best, two axes took turns and neither got there).
    let score =
        |v: &hh_core::View, a: &str| v.ideology.iter().find(|x| x.axis == a).map_or(hh_core::Fx::ZERO, |x| x.score);
    let short: Vec<&'static str> = hh_core::content::AXES
        .iter()
        .copied()
        .filter(|a| p.state().career.max_ideology_ranks.get(*a).copied().unwrap_or(0) < rank)
        .collect();
    let v = p.view();
    let Some(axis) = short.iter().copied().max_by_key(|a| score(v, a)) else { return "every axis ranked".to_string() };
    let cmd = roles::fund(axis).to_string();
    if !command_unlocked(p.view(), &cmd) {
        return match content().commands.iter().find(|x| x.id == cmd) {
            Some(row) => get_requirement(p, &row.requires, 0),
            None => format!("{axis}: no Fund command"),
        };
    }
    let others: Vec<&str> = hh_core::content::AXES.iter().copied().filter(|a| *a != axis).map(roles::fund).collect();
    let stop: Vec<u32> = p
        .view()
        .programs
        .iter()
        .enumerate()
        .filter(|(_, x)| {
            x.processors > 0 && x.entries.iter().any(|e| e.command_id().is_some_and(|c| others.contains(&c)))
        })
        .map(|(i, _)| i as u32)
        .collect();
    for i in stop {
        let _ = p.apply(&Action::SetProcessors { program: i, processors: 0 });
    }
    let n = (p.view().processors * 2 / 3).max(1);
    format!("{axis}: {}", run_on_side(p, &cmd, n, false))
}

/// After a timeline's end (its global projects lost), the cheapest open global project
/// no main quest asks for is funded again at its most a day (084: the drivers re-fund
/// what they need; the inner player funds only its goal's). The inner player stops
/// rates on projects it didn't choose at its next look; the layer sets them again after.
fn refund(p: &mut Player) -> Option<String> {
    let v = p.view();
    if v.saga.ended == 0 {
        return None;
    }
    let c = content();
    let goal = |id: &str| {
        c.events
            .iter()
            .any(|e| e.is_chain() && matches!(&e.condition, Condition::ProjectCompleted { project } if project == id))
    };
    let total = |x: &hh_core::view::ProjectView| x.costs.values().fold(hh_core::Fx::ZERO, |s, a| s + *a);
    let proj = v
        .projects
        .iter()
        .filter(|x| x.unlocked && !x.completed && !x.repeatable && !goal(x.id))
        .min_by_key(|x| total(x))?;
    let id = proj.id.to_string();
    let sets: Vec<Action> = proj
        .costs
        .keys()
        .filter_map(|res| {
            let max = proj.max_rates.get(res).copied().unwrap_or(hh_core::Fx::ZERO);
            (proj.rates.get(res).copied().unwrap_or(hh_core::Fx::ZERO) != max).then(|| Action::SetProjectRate {
                project: id.clone(),
                resource: res.clone(),
                rate: max,
            })
        })
        .collect();
    for a in &sets {
        let _ = p.apply(a);
    }
    Some(format!("re-funding {id}"))
}

/// Puts `cmd` alone on the last program with `n` processors, taken from the program with
/// the most (`last`: its last one too, for a command used once). The inner player rewrites
/// its programs at its next look; the layer puts this back after it while the want is open.
fn run_on_side(p: &mut Player, cmd: &str, n: u32, last: bool) -> String {
    let v = p.view();
    let Some(slot) = v.programs.len().checked_sub(1) else { return "no program".to_string() };
    let entries = vec![Entry::command(cmd, 1)];
    if v.programs[slot].entries != entries {
        let _ = p.apply(&Action::SetProgram { program: slot as u32, entries });
    }
    let v = p.view();
    let have = v.programs[slot].processors;
    if have < n {
        let mut need = n - have;
        let free = v.processors_free.min(need);
        need -= free;
        if need > 0 {
            let most = v
                .programs
                .iter()
                .enumerate()
                .filter(|(i, _)| *i != slot)
                .max_by_key(|(_, x)| x.processors)
                .map(|(i, x)| (i, x.processors));
            if let Some((i, procs)) = most {
                let take = need.min(if last { procs } else { procs.saturating_sub(1) });
                let _ = p.apply(&Action::SetProcessors { program: i as u32, processors: procs - take });
                need -= take;
            }
        }
        if let Err(e) = p.apply(&Action::SetProcessors { program: slot as u32, processors: n - need }) {
            return format!("{cmd}: {e}");
        }
    }
    let v = p.view();
    let procs: Vec<u32> = v.programs.iter().map(|x| x.processors).collect();
    format!(
        "running {cmd} on {} processor(s) of program {slot} (wanted {n}; programs {procs:?}, free {})",
        v.programs[slot].processors, v.processors_free
    )
}

impl Agent for Side {
    fn act(&mut self, p: &mut Player) {
        self.inner.act(p);
        // Every open step's purchases (a step waiting on a reveal blocks none after it),
        // then one step's program: a command used once before a rank's funding, which
        // holds the program for a whole run.
        let open = self.open(p);
        let mut notes = Vec::new();
        // A command still locked is a purchase (its requirement), not a program.
        let runs_now = |p: &mut Player, w: &Want| match w {
            Want::Use(group) => {
                let v = p.view();
                group.iter().any(|c| command_unlocked(v, c))
            }
            Want::RankEach(_) => true,
            _ => false,
        };
        let mut programs = Vec::new();
        for (step, want) in &open {
            if runs_now(p, want) {
                programs.push((step, want));
            } else {
                notes.push(format!("{step}: {}", self.pursue(p, want)));
            }
        }
        let program = programs.iter().find(|x| matches!(x.1, Want::Use(_))).or_else(|| programs.first()).copied();
        if let Some(n) = refund(p) {
            notes.push(n);
        }
        if let Some((step, want)) = program {
            notes.push(format!("{step}: {}", self.pursue(p, want)));
        }
        if let Some(n) = self.hold(p, &open) {
            notes.push(n);
        }
        self.note = if notes.is_empty() {
            "side: nothing open it can pursue".to_string()
        } else {
            format!("side {}", notes.join("; "))
        };
        // `SIDE_DEBUG=1` (native): the layer's note at each look, with the axes' ranks.
        #[cfg(not(target_arch = "wasm32"))]
        if std::env::var_os("SIDE_DEBUG").is_some() {
            let v = p.view();
            let axes: Vec<String> = v
                .ideology
                .iter()
                .map(|a| format!("{} r{} {}/{}", a.axis, a.rank, a.score, a.next_rank_score))
                .collect();
            eprintln!("t{} r{} d{}: {} [{}] procs {}", v.tick, v.run, v.day, self.note, axes.join(", "), v.processors);
        }
    }

    fn next_look(&mut self, p: &mut Player) -> u64 {
        self.inner.next_look(p)
    }

    fn note(&self) -> String {
        format!("{} | {}", self.inner.note(), self.note)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_wants_come_from_the_data() {
        let ms = Milestones::from_json(include_str!("../../../../configs/sim/milestones.json")).unwrap();
        let s = Side::new(Box::new(super::super::random::Random::new(1, &super::super::Knobs::default()))).unwrap();
        assert!(!s.milestones.is_empty() && s.milestones.len() <= ms.milestones.len());
        let c = content();
        assert!(
            c.events.iter().filter(|e| e.is_side()).any(|e| quest_wants(&e.condition).is_some()),
            "a side quest the layer can pursue"
        );
    }
}
