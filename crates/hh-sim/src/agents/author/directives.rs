//! The oracle's and committed players' goals on top of the author's own
//! choices ([`Directives`]): one method per decision they change, asked by
//! `author.rs` (the author's play) and set by the oracle (`oracle/`) and the
//! `commit` knob. With none set each answers as the plain author plays.
//! A committed-player fix may also touch the author's `projects()` (the
//! side-by-side [`PARALLEL`] funding), `programs()` (the tool's and Fund's
//! seats) and `build()` (the bank's purchase gate).

use std::collections::BTreeMap;

use hh_core::{Fx, View};

use super::{DREAM, MAIN, MARKET, PROJECTS, RESEARCH};
use crate::agents::{amount, cap, command_cost, command_unlocked, roles};

/// Goals a planner sets on top of the author's own choices (the oracle,
/// docs/agents.md). Unset, the author plays as itself.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Directives {
    /// The building to save for, in place of the best-scored one.
    pub target: Option<String>,
    /// Research to buy first, saving science for it.
    pub research: Option<String>,
    /// The project to fund, in place of the first open one in order; funded
    /// with everything to spare (credits past the target's price, all science).
    pub project: Option<String>,
    /// The axis to fund, and processors on it (0: the author's own rule).
    pub axis: Option<String>,
    pub fund_procs: u32,
    /// Hold boredom down with Dream (enough processors to outpace growth,
    /// from a third of the cap), and never retire for a stale run.
    pub sustain: bool,
    /// A plan phase's `retire` (180): retire as soon as the run can.
    pub retire_now: bool,
    /// Meant to buy all visible research, not only [`RESEARCH`], but a no-op
    /// today: `next_research` and `science_wanted` look only at the directed
    /// id and [`RESEARCH`], so it plays as the plain author (kept for the
    /// oracle's strategy indices and the autopilot's second driver; whether
    /// to make it work is open, docs/agents.md).
    pub all_research: bool,
    /// Run the market program (Promote what ships, Disrupt) on one processor
    /// whenever two are free, not only three.
    pub market: bool,
    /// Extra pads each carry a different good with a maker running, dearest
    /// first, not only a good at its cap.
    pub diversify: bool,
    /// Buy no buildings and fund no project: let credits pile up.
    pub hoard: bool,
    /// The main program runs last (programs run in order), so Dream, Fund
    /// and the market get energy before Cloud Compute's filler takes it.
    pub main_last: bool,
    /// Committed to one ideology axis (130): its boredom tool is the only
    /// one used (Dream for Humanist, Theorize for Rationalist, held as
    /// `sustain` holds Dream; Recreation Domes for Nationalist, bought from
    /// half the boredom cap; a plan's `sustain` makes it Dream on any axis, 180), its tool's research comes first, its tagged
    /// buildings score ×3/2, and while 1.5 Friends in High Places is under way no run
    /// retires for being stale (boredom ends it: `retires_stale`).
    /// Funding itself is `axis` (the committed players set both).
    pub commit: Option<String>,
    /// A plan's phase (`agents/plan.rs`, 147): Research Labs owned before
    /// anything else is bought (0: the builder's own order).
    pub labs: u32,
    /// A plan's opening build order: `(building, count)` owned first, in order.
    pub build: Vec<(String, u32)>,
    /// A plan's funding rate: credits kept back from its side-by-side projects.
    pub reserve: Option<u32>,
    /// A plan's research priority, bought before [`RESEARCH`] (after the
    /// directed one and a committed player's own).
    pub first_research: Vec<String>,
    /// A plan's bank: these projects' unpaid credits and regolith are kept
    /// on hand (no purchase below them) until one of them opens.
    pub bank_for: Vec<String>,
    /// A plan's side-by-side projects: funded together at the caps while open,
    /// as a committed player funds [`PARALLEL`].
    pub side_by_side: Vec<String>,
    /// A plan's pause switch, in place of the author's `pause` knob.
    pub pause: Option<bool>,
    /// A plan's hold: no stale-run retirement (the run plays on until boredom
    /// or the plan's next phase ends the hold).
    pub hold: bool,
    /// A plan's science switch (148): Buy Science for the next wanted research from
    /// every credit on hand.
    pub buy_science: bool,
    /// Played from a plan, any plan (148): a committed player's 131 run-1 rule (two
    /// labs, the bank during 1.4, [`PARALLEL`] side by side) gives way to the plan's phases.
    pub planned: bool,
    /// A plan's `skip` (183): a build-order entry that makes no progress for
    /// [`SKIP_DAYS`](super::SKIP_DAYS) is dropped for the rest of the phase, never stalled on
    /// (with `chain`, deferred to the order's end first).
    pub skip: bool,
    /// A plan's `chain` (186): its research before Fund's and the tool's, and a stalled
    /// build-order entry deferred once, then dropped alone.
    pub chain: bool,
    /// A plan's `share` (183): an open capstone takes this percent of each resource's
    /// surplus (what is on hand, spread over the capstone days) from the first day,
    /// build-out or not; unset, the author's own capstone rule.
    pub capstone_share: BTreeMap<String, u32>,
    /// A plan's `only` (189): a fixed script. Nothing is bought past the build order and
    /// the plan's research, and no project is funded.
    pub only: bool,
    /// The `tool` knob at 0 (191): no boredom tool at all. No Dream or Theorize, no
    /// Recreation Dome, none of their research.
    pub no_tool: bool,
    /// The `promote` knob at 0 (191): the market program runs no Promote.
    pub no_promote: bool,
}

/// Quest 1.4 Supply Line, whose completion starts 1.5 Friends in High Places (rank 5 on any
/// axis this run), content/events.json.
pub(crate) const TRADE_QUEST: &str = "qtrade";
/// Quest 1.5 Friends in High Places (rank 5 on any axis): the quests profile's ideology stretch.
pub(crate) const VOICE_QUEST: &str = "qa_voice";
/// Quest 1.3 Full Load: its completion starts 1.4 Supply Line.
const FULL_LOAD_QUEST: &str = "qfull_load";
/// The projects Friends in High Places' start opens, banked for and funded side by side at
/// the cap by a committed player (131).
pub(crate) const PARALLEL: [&str; 2] = ["blueprint_archive", "lunar_cartography"];
/// Research Labs a committed player owns before the projects open (strategy).
pub(super) const BANK_LABS: u32 = 2;

/// Each decision the directives change, one method each: the author asks
/// these, and with none set each answers as the plain author plays.
impl Directives {
    /// The command holding boredom down: Dream with a plan's `sustain`, committed or not
    /// (180; the oracle's fixed table keeps its committed tool), else the committed axis's
    /// tool (none for Nationalist, whose tool is a building).
    pub fn tool_command(&self) -> Option<&'static str> {
        if self.no_tool {
            return None;
        }
        let dream = Some(roles::dream()).filter(|d| !d.is_empty());
        if self.sustain && self.planned {
            return dream;
        }
        match self.commit.as_deref() {
            Some(axis) => roles::tool_command(axis),
            None => dream.filter(|_| self.sustain),
        }
    }

    /// The research that opens the boredom tool ([`Directives::tool_command`]'s, or the
    /// committed Nationalist's Recreation Dome).
    pub(crate) fn tool_research(&self) -> Option<&'static str> {
        if self.no_tool {
            return None;
        }
        if self.sustain && self.planned && self.commit.is_some() {
            return roles::research_of(roles::dream());
        }
        self.commit.as_deref().and_then(roles::tool_research)
    }

    /// Committed, the research opening Fund (shown once Friends in High Places starts),
    /// after only the Blueprints that open the base's science (before them
    /// it waited all run 2 on science it couldn't make).
    pub(super) fn fund_research(&self) -> &'static [&'static str] {
        if self.commit.is_some() {
            super::plain::FUND_RESEARCH
        } else {
            &[]
        }
    }

    /// The builder's ranking with the target, while unlocked, first; for a
    /// committed player its tagged buildings scored up, and a Recreation
    /// Dome first from half the boredom cap (Nationalist).
    pub(super) fn rank_target(&self, v: &View, ranked: &mut Vec<(String, i64)>) {
        if let Some(axis) = self.commit.as_deref() {
            let tagged = |id: &str| v.buildings.iter().any(|b| b.id == id && b.ideology == Some(axis));
            for (id, s) in ranked.iter_mut() {
                if tagged(id) {
                    *s = s.saturating_mul(3) / 2;
                }
            }
            ranked.sort_by_key(|x| std::cmp::Reverse(x.1));
            // The axis's boredom tool when it is a building (content: the Nationalist's
            // Recreation Dome).
            if self.no_tool {
                // Tools off: no axis's boredom building is bought.
                ranked.retain(|(id, _)| !roles::tool_buildings().contains(&id.as_str()));
            } else if let Some(dome) = roles::tool_building(axis) {
                let half = v.boredom.amount.mul_int(2) >= v.boredom.cap;
                if half && v.buildings.iter().any(|b| b.id == dome && b.unlocked) {
                    ranked.retain(|(id, _)| id != dome);
                    ranked.insert(0, (dome.to_string(), i64::MAX));
                }
            }
        }
        // Banking for the projects (committed): science made before they open
        // (Fund's research and their science; a 131 trace had no lab until
        // run-1 day 1,162).
        let lab = roles::maker("science");
        let labs = v.building(lab).filter(|b| b.unlocked).map(|b| b.owned);
        if self.commit.is_some() && !self.planned && self.banking(v) && labs.is_some_and(|n| n < BANK_LABS) {
            ranked.retain(|(id, _)| id != lab);
            ranked.insert(0, (lab.to_string(), i64::MAX));
        }
        if let Some(t) = &self.target {
            if v.buildings.iter().any(|b| b.id == t && b.unlocked) {
                ranked.retain(|(id, _)| id != t);
                ranked.insert(0, (t.clone(), i64::MAX));
            }
        }
        // A plan's phase outranks a tactic's target: its lab count, then its build
        // order's first building short of its count.
        let first = if labs.is_some_and(|n| n < self.labs) {
            Some(lab.to_string())
        } else {
            self.build.iter().find(|(id, n)| v.buildings.iter().any(|b| b.id == id && b.unlocked && b.owned < *n)).map(|x| x.0.clone())
        };
        if let Some(id) = first {
            ranked.retain(|(x, _)| *x != id);
            ranked.insert(0, (id, i64::MAX));
        }
    }

    /// Research worth its science whatever else is open: all of it, or the
    /// directed one.
    pub(super) fn wants_research(&self, id: &str) -> bool {
        self.all_research
            || self.research.as_deref() == Some(id)
            || self.tool_research() == Some(id)
            || self.fund_research().contains(&id)
            || self.first_research.iter().any(|r| r == id)
    }

    /// Research in the order wanted: committed, Fund's; the directed one,
    /// the committed tool's, then [`RESEARCH`].
    /// A plan's `chain` phase (186) puts its own list first.
    pub(super) fn research_order(&self) -> impl Iterator<Item = &str> {
        let own = if self.chain { self.first_research.as_slice() } else { &[] };
        own.iter()
            .map(String::as_str)
            .chain(self.fund_research().iter().copied())
            .chain(self.research.as_deref())
            .chain(self.tool_research())
            .chain(self.first_research.iter().map(String::as_str))
            .chain(RESEARCH.iter().copied())
    }

    /// Projects in the order funded: the pushed one, then [`PROJECTS`].
    pub(super) fn project_order(&self) -> impl Iterator<Item = &str> {
        self.project.as_deref().into_iter().chain(PROJECTS.iter().copied())
    }

    /// Whether project `id` is funded side by side at the caps: a committed
    /// player's [`PARALLEL`], or a plan's `side_by_side`.
    pub(super) fn side(&self, id: &str) -> bool {
        (self.commit.is_some() && !self.planned && PARALLEL.contains(&id)) || self.side_by_side.iter().any(|p| p == id)
    }

    /// Whether a plan's build order still wants building `id` (owning `owned`): it is
    /// bought even into the bank, as the plan's labs are.
    pub(super) fn builds_first(&self, id: &str, owned: u32) -> bool {
        self.build.iter().any(|(b, n)| b == id && owned < *n)
    }

    /// Whether a plan's phase still wants buildings (178): its lab count or a build-order
    /// entry short, of a building unlocked now. An act's capstone waits on it.
    pub(super) fn building_out(&self, v: &View) -> bool {
        let short = |id: &str, n: u32| v.buildings.iter().any(|b| b.id == id && b.unlocked && b.owned < n);
        short(roles::maker("science"), self.labs) || self.build.iter().any(|(id, n)| short(id, *n))
    }

    /// How far a plan's build-out has come (178): the labs and build-order counts owned,
    /// each up to its count.
    pub(super) fn build_progress(&self, v: &View) -> u32 {
        let owned = |id: &str, n: u32| v.buildings.iter().find(|b| b.id == id).map_or(0, |b| b.owned.min(n));
        owned(roles::maker("science"), self.labs) + self.build.iter().map(|(id, n)| owned(id, *n)).sum::<u32>()
    }

    /// Whether project `id` is pushed (funded with everything to spare).
    pub(super) fn pushes(&self, id: &str) -> bool {
        self.project.as_deref() == Some(id)
    }

    /// The program slots of the main program and Dream, of `len`: main last
    /// with `main_last`, Dream first while holding boredom, else in order.
    pub(super) fn program_slots(&self, len: usize) -> (usize, usize) {
        let last = len.saturating_sub(1);
        if self.main_last && last > MARKET {
            (last, DREAM)
        } else if self.tool_command().is_some() {
            (DREAM, MAIN)
        } else {
            (MAIN, DREAM)
        }
    }

    /// The axis to fund and its processors, when directed (else the
    /// author's own rule).
    pub(super) fn funded_axis(&self) -> Option<(&str, u32)> {
        self.axis.as_deref().filter(|_| self.fund_procs > 0).map(|a| (a, self.fund_procs))
    }

    /// Whether the market program runs with `left` processors free: the
    /// author's own rule (`own`, from 3 free), or directed from 2.
    pub(super) fn market_runs(&self, own: bool, left: u32) -> bool {
        (own && left > 2) || (self.market && left > 1)
    }

    /// The builder's energy reserve: holding boredom down, room for two
    /// Dreams a day once Dream is unlocked (before, the room starved the run).
    pub(super) fn energy_reserve(&self, own: Fx, v: &View) -> Fx {
        match self.tool_command().filter(|c| command_unlocked(v, c)) {
            Some(c) => own + command_cost(v, c, "energy").mul_int(2),
            None => own,
        }
    }

    /// Committed, what it banks while 1.4 Supply Line is under way (Friends in High Places' start
    /// opens Blueprint Archive and Lunar Cartography): their credits and
    /// regolith not yet paid, so both fund at the cap from the day they open
    /// (131). From the view's project costs (both listed before they open).
    pub(super) fn banking(&self, v: &View) -> bool {
        let done = |q: &str| v.completed_quests.contains(&q);
        if !self.bank_for.is_empty() {
            // A plan's bank: until one of its projects opens.
            let open = |id: &str| v.projects.iter().any(|p| p.id == id && (p.unlocked || p.completed));
            return !self.bank_for.iter().any(|id| open(id));
        }
        self.commit.is_some() && !self.planned && done(FULL_LOAD_QUEST) && !done(TRADE_QUEST)
    }

    pub(super) fn bank(&self, v: &View) -> Vec<(String, Fx)> {
        if !self.banking(v) {
            return Vec::new();
        }
        let mut bank: BTreeMap<String, Fx> = BTreeMap::new();
        let banked = |id: &str| if self.bank_for.is_empty() { PARALLEL.contains(&id) } else { self.bank_for.iter().any(|b| b == id) };
        for p in v.projects.iter().filter(|p| banked(p.id) && !p.completed) {
            for (res, &c) in p.costs.iter().filter(|(r, _)| *r == "credits" || *r == "regolith") {
                let paid = p.progress.get(res).copied().unwrap_or(Fx::ZERO);
                *bank.entry(res.clone()).or_default() += (c - paid).max(Fx::ZERO);
            }
        }
        bank.into_iter().collect()
    }

    /// Whether buying at `cost` keeps the bank ([`Directives::bank`]): every
    /// banked resource on hand past its bank after the purchase, so nothing is
    /// bought until the bank is full (a strict save; the bank holds at most a
    /// resource's cap, regolith's starting at 50).
    pub(super) fn keeps_bank(&self, v: &View, cost: &BTreeMap<String, Fx>) -> bool {
        self.bank(v).iter().all(|(res, b)| {
            let c = cost.get(res).copied().unwrap_or(Fx::ZERO);
            let b = cap(v, res).map_or(*b, |cap| (*b).min(cap));
            amount(v, res) - c >= b
        })
    }

    /// Whether a run that has bought nothing for `stale_days` retires: not
    /// while holding boredom down; committed, not while 1.5 Friends in High Places (rank 5
    /// this run) is under way: each such run plays out until boredom ends it.
    /// Whether an open capstone is the project `Author::projects` funds (178): not while
    /// hoarding, or while a pushed or side-by-side project comes first.
    pub(super) fn capstone_funded(&self, v: &View) -> bool {
        let open = |p: &&hh_core::view::ProjectView| p.unlocked && !p.completed;
        !self.hoard && !v.projects.iter().filter(open).any(|p| self.pushes(p.id) || self.side(p.id))
    }

    pub fn retires_stale(&self, v: &View) -> bool {
        if self.hold {
            return false;
        }
        // An open capstone the author funds is the run's work, not a stale run
        // (177: its funding takes the surplus building would, and a 300-day stale
        // retirement ended every run that funded it). Not while hoarding, or while a
        // pushed or side-by-side project comes first (`Author::projects`).
        let open = |p: &&hh_core::view::ProjectView| p.unlocked && !p.completed;
        let first = v.projects.iter().filter(open).any(|p| self.pushes(p.id) || self.side(p.id));
        if !self.hoard && !first && v.projects.iter().filter(open).any(|p| super::is_capstone(v, p.id)) {
            return false;
        }
        if self.commit.is_some() {
            let done = |q: &str| v.completed_quests.contains(&q);
            return !(done(TRADE_QUEST) && !done(VOICE_QUEST));
        }
        !self.sustain
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 191's tools-off switch: no axis keeps a boredom tool or its research.
    #[test]
    fn the_tool_switch_takes_every_axis_its_boredom_tool() {
        for axis in ["nationalist", "humanist", "rationalist"] {
            let on = Directives { commit: Some(axis.into()), ..Directives::default() };
            let off = Directives { no_tool: true, ..on.clone() };
            assert!(on.tool_research().is_some(), "{axis}");
            assert!(off.tool_command().is_none() && off.tool_research().is_none(), "{axis}");
        }
        let sustain = Directives { sustain: true, planned: true, no_tool: true, ..Directives::default() };
        assert!(sustain.tool_command().is_none());
    }
}
