//! The agent ladder (docs/agents.md): sim players that act only through the engine's
//! actions, as the web client does, most of them reading only its view.
//!
//! An agent gets a [`Player`], which hands out the view and applies actions (the planner
//! also reads the session: the privileged seat). Each agent's randomness is its own stream, keyed
//! by the game seed and the agent's kind, so the same seed, config and agent
//! give the same game. Agents use integers and `Fx` only (no floats), so a
//! decision can't differ between native and wasm builds.

use std::collections::{BTreeMap, BTreeSet};
use std::sync::atomic::{AtomicBool, Ordering};

use hh_core::action::{classify, Refusal};
use hh_core::state::Entry;
use hh_core::{Action, Fx, Rules, Session, View};

pub mod arc;
pub mod author;
pub mod builder;
pub mod buy;
pub mod generalist;
pub mod handsoff;
pub mod loadout;
pub mod plan;
pub mod planner;
pub mod random;
pub mod roles;
pub mod side;
pub mod strategy;

/// Sim players read the full view instead of their own (process-wide; the drift test that
/// plays the pinned careers on both views, `tests/cli.rs`).
static FULL_VIEW: AtomicBool = AtomicBool::new(false);

/// Every [`Player`] in this process reads the full view (`true`) or the sim players' view.
pub fn set_full_view(full: bool) {
    FULL_VIEW.store(full, Ordering::Relaxed);
}

/// The seat an agent plays from: the view, and actions. (The generalist and `side` also
/// read the session's config and state: [`Player::session`], [`Player::state`].)
pub struct Player<'a> {
    s: &'a mut Session,
    view: Option<View>,
    /// Actions applied (accepted) during this look.
    pub applied: u32,
    /// The refusals of this look, when a watch asked for them ([`Player::record_refusals`]):
    /// each refused action, its kind and apply's text. A read only: play never sees it.
    refused: Option<Vec<(Action, Refusal, String)>>,
    /// The look's view is kept after an accepted action ([`Player::set_seat`]; the generalist's
    /// `one_view`) until [`Player::refresh`].
    hold: bool,
    /// Views are built with no day played on a copy (`Rules::agent_view_no_peek`; the
    /// generalist's `no_peek`).
    no_peek: bool,
    /// Under `hold`: an action was accepted since `view` was built.
    stale: bool,
    /// Under `hold`, the true view a watch asked for while `view` was stale
    /// ([`Player::watch_view`]); play never reads it.
    watch: Option<View>,
}

impl<'a> Player<'a> {
    pub fn new(s: &'a mut Session) -> Self {
        // 564 (Matt): no sim player plays for the main quests that teach a person to run the base
        // by program: one completes as the player next looks.
        while hh_core::modules::events::active_quest(&s.state).is_some_and(hh_core::modules::events::sim_completes) {
            s.apply(&Action::Cheat { cheat: hh_core::Cheat::SimQuest }).expect("the main quest is one it completes");
        }
        Player { s, view: None, applied: 0, refused: None, hold: false, no_peek: false, stale: false, watch: None }
    }

    fn build_view(&self) -> View {
        let (r, g) = (&self.s.rules, &self.s.state);
        if FULL_VIEW.load(Ordering::Relaxed) {
            r.view(g)
        } else if self.no_peek {
            r.agent_view_no_peek(g)
        } else {
            r.agent_view(g)
        }
    }

    /// The current view (rebuilt after an action changed the game; under `hold`, the one built
    /// before the look's actions until [`Player::refresh`]): the sim players' view
    /// (`Rules::agent_view`, docs/rulings/sim.md *View*), or the full one under
    /// [`set_full_view`].
    pub fn view(&mut self) -> &View {
        if self.view.is_none() {
            self.view = Some(self.build_view());
        }
        self.view.as_ref().expect("just built")
    }

    /// How this seat's views are kept and built (394, the generalist's speed knobs; a player
    /// sets it in [`Agent::seat`] and at its look's start): `hold`, the view stays as built
    /// after an accepted action; `no_peek`, views come from `Rules::agent_view_no_peek`. A
    /// view built the other way is dropped.
    pub fn set_seat(&mut self, hold: bool, no_peek: bool) {
        if self.no_peek != no_peek || (self.stale && !hold) {
            (self.view, self.watch, self.stale) = (None, None, false);
        }
        (self.hold, self.no_peek) = (hold, no_peek);
    }

    /// Drops a view kept past an accepted action, so the next [`Player::view`] is built from
    /// the state as it is; nothing otherwise (without `hold` no view is ever stale).
    pub fn refresh(&mut self) {
        if self.stale {
            (self.view, self.watch, self.stale) = (None, None, false);
        }
    }

    /// The view of the state as it is, for a watch that measures after the player acted:
    /// [`Player::view`] unless that one is kept past an action, then one built aside, which
    /// play never reads.
    pub fn watch_view(&mut self) -> &View {
        if !self.stale {
            return self.view();
        }
        if self.watch.is_none() {
            self.watch = Some(self.build_view());
        }
        self.watch.as_ref().expect("just built")
    }

    /// The view with the rules and state (326: the generalist's alert rank, project worths
    /// and building pick read more than the view shows, as its prices do).
    pub fn view_rules_state(&mut self) -> (&View, &Rules, &hh_core::GameState) {
        self.view();
        (self.view.as_ref().expect("just built"), &self.s.rules, &self.s.state)
    }

    /// The whole state, for the watches that measure a game (`axes`, the searches,
    /// `checkpoints`, `trace`), and `side`'s reveal and quest checks.
    pub fn state(&self) -> &hh_core::GameState {
        &self.s.state
    }

    /// The planner's seat (the rules, config and state its model is built from,
    /// docs/rulings/sim-expert.md) and the watches': the session.
    pub fn session(&self) -> &Session {
        self.s
    }

    /// Applies an action; an illegal one changes nothing and returns its error.
    pub fn apply(&mut self, a: &Action) -> Result<(), String> {
        let r = self.s.apply(a);
        match &r {
            Ok(()) => {
                if self.hold && self.view.is_some() {
                    self.stale = true;
                } else {
                    self.view = None;
                }
                self.watch = None;
                self.applied += 1;
            }
            // A refused action left the state as it was: classified on it.
            Err(e) => {
                if let Some(v) = self.refused.as_mut() {
                    v.push((a.clone(), classify(&self.s.rules, &self.s.state, a), e.clone()));
                }
            }
        }
        r
    }

    /// Records this look's refused actions from here on (`hh-sim trace --refusals`).
    pub fn record_refusals(&mut self) {
        self.refused.get_or_insert_with(Vec::new);
    }

    /// The refusals recorded so far this look, taken.
    pub fn take_refusals(&mut self) -> Vec<(Action, Refusal, String)> {
        self.refused.as_mut().map(std::mem::take).unwrap_or_default()
    }

    /// Puts `entries` in a program through the loadout library, as a player
    /// keeping their programs across retirements would: a saved loadout with
    /// these lines is loaded; otherwise the lines are written, and, when
    /// `keep` names a role, saved to the slot of that name (overwritten when it
    /// differs, else a new slot). Returns whether it loaded.
    pub fn put_program(&mut self, program: u32, entries: Vec<Entry>, keep: Option<&str>) -> bool {
        let v = self.view();
        if let Some(i) = v.library.iter().position(|l| l.entries == entries) {
            if self.apply(&Action::LoadLoadout { loadout: i as u32, program }).is_ok() {
                return true;
            }
        }
        let set = self.apply(&Action::SetProgram { program, entries: entries.clone() });
        // (519: a refused program left the old lines running and nothing said so.)
        debug_assert!(set.is_ok(), "program {program} refused ({set:?}): {entries:?}");
        if let Some(name) = keep.filter(|_| !entries.is_empty()) {
            let v = self.view();
            if v.programs.get(program as usize).is_some_and(|p| p.entries == entries) {
                let slot = v.library.iter().position(|l| l.name == name).map(|i| i as u32);
                let _ = self.apply(&Action::SaveLoadout { program, slot, name: name.to_string() });
            }
        }
        false
    }

    /// Sets each program's processors from `cur` to `want`: lowered first, then raised,
    /// so the free pool covers each raise.
    pub fn set_seats(&mut self, cur: &[u32], want: &[u32]) {
        for i in (0..want.len()).filter(|&i| want[i] < cur[i]) {
            let _ = self.apply(&Action::SetProcessors { program: i as u32, processors: want[i] });
        }
        for i in (0..want.len()).filter(|&i| want[i] > cur[i]) {
            let _ = self.apply(&Action::SetProcessors { program: i as u32, processors: want[i] });
        }
    }
}

/// A sim player. It plays in game time only: at each look it acts, then says
/// how many ticks to skip before its next look ([`Agent::next_look`]), so it
/// looks whenever a decision is useful and skips stretches that need none
/// (docs/agents.md, *When it looks*).
pub trait Agent: Send {
    /// Sets up the look's seat before any view is built ([`Player::set_seat`]); the career
    /// loop (`career::drive`) calls it ahead of its watch. By default nothing.
    fn seat(&self, _p: &mut Player) {}

    /// One look at the game: read the view, act.
    fn act(&mut self, p: &mut Player);

    /// Ticks until the next look (at least 1), asked once after each `act`.
    fn next_look(&mut self, p: &mut Player) -> u64;

    /// What it is working toward, for `hh-sim trace` (empty: nothing to say).
    fn note(&self) -> String {
        String::new()
    }

    /// How it weighed ATLAS's next action at its last look (601); none for a player that doesn't.
    fn weighed(&self) -> Option<&generalist::Weighed> {
        None
    }

    /// What it plays this timeline for and its ideology (659); none for a player with no plan, or before Act 2.
    fn objective(&self) -> Option<(&'static str, &'static str)> {
        None
    }
}

/// An axis knob's axis (`commit`, `axis`: 1 Nationalist, 2 Humanist, 3
/// Rationalist, `hh_core::content::AXES` order; 0 or else none).
pub fn axis_knob(n: i64) -> Option<&'static str> {
    usize::try_from(n - 1).ok().and_then(|i| hh_core::content::AXES.get(i)).copied()
}

/// Knobs from a spec (`kind:key=value,...`), integers only.
#[derive(Debug, Clone, Default)]
pub struct Knobs(pub BTreeMap<String, i64>);

impl Knobs {
    /// The knob's value, or `default`. (A knob not in the agent's `KNOBS`
    /// list is refused when the agent is built.)
    pub fn get(&self, key: &str, default: i64) -> i64 {
        self.0.get(key).copied().unwrap_or(default)
    }

    fn check(&self, known: &[&str], kind: &str) -> Result<(), String> {
        let row = |k: &str| kind == "generalist" && generalist::objective::row_knob(k);
        match self.0.keys().find(|k| !known.contains(&k.as_str()) && !row(k)) {
            Some(k) => Err(format!("agent {kind}: unknown knob {k:?} (known: {})", known.join(", "))),
            None => Ok(()),
        }
    }
}

/// The rungs. (The tiers are no rungs of their own: the generalist at [`casual`],
/// [`medium`] and [`skilled`]; the author is the expert, [`expert`].)
///
/// Where each one acts, for a rule that needs every player to make a new move:
/// - `random`: `random.rs` `Random::act`, then [`pick_cargo`] and [`hand_launch`].
/// - `greedy`: `builder.rs` `Greedy::act`: [`pick_cargo`], [`hand_launch`], then
///   one command from `builder::hand_command` (loads, fuels, launches, bridges).
/// - `author`: `author.rs` `Author::act`: [`pick_cargo`], [`hand_launch`];
///   `Author::pads` points extra pads; `Author::programs` writes the program
///   lines from `author/templates.rs` (`hand_plan`, `standing_cycle`,
///   `ship_cycle`, `build_order_program`, `market_program`).
/// - `generalist`: `generalist.rs` `Generalist::act`: [`pick_cargo`] (in Act 2
///   `Generalist::steer_pads`, 484), [`hand_launch`], then its programs (`Generalist::programs`).
/// - `handsoff`: `handsoff.rs` `HandsOff::act`: the expert at medium's looks until `if` opens,
///   then `HandsOff::load` at each reset puts in the loadout file's lines
///   (`configs/sim/handsoff_loadout.txt`, or its `loadout=<path>`): its pads
///   move only by those lines.
/// - Not a sim player: hh-core's golden script (`driver.rs`) has its own hand.
pub const RUNGS: &[(&str, &str)] = &[
    ("random", "uniform over the actions the view offers"),
    ("greedy", "scored build order, one hand-picked command at a time"),
    ("author", "the expert: the planner's picks on searched strategies plus programs written from templates, projects, Dream"),
    ("handsoff", "the expert at medium's looks until `if` opens, then the best known loadout (a file) loaded at each reset; one hand: a stale-run retirement"),
    ("generalist", "the default player: heuristic idle-game play (starve nothing, a bit of everything, excess to the objective), no search"),
];

/// The skilled tier (Matt, 2026-12-03; 221): the generalist (`generalist.rs`) committed to
/// the axis of `commit` (1 Nationalist, 2 Humanist, 3 Rationalist; none: the first). Every
/// skilled read, the live autoplayer's skilled player and Set current quest are this spec
/// (the checkpoints are medium's, 625).
///
/// With an axis named it is the ideology of every timeline (`one_axis`); with none each timeline's objective
/// brings its own (659, Matt). [`SKILLED_PLAN`] says what each timeline is for.
pub fn skilled(commit: Option<usize>) -> String {
    planning(commit, SKILLED_PLAN)
}

/// What each tier plays its timelines for (659; docs/generalist-plans.md): the `plan` knob's digits, an objective a
/// timeline ([`generalist::objective::OBJECTIVES`]), the last one held.
pub const SKILLED_PLAN: i64 = 23;
pub const MEDIUM_PLAN: i64 = 13;
/// Casual has no plan: Fleet, every timeline.
pub const CASUAL_PLAN: i64 = generalist::objective::FLEET;

/// The generalist on `plan`, committed to the axis of `commit` throughout, or to each objective's own.
fn planning(commit: Option<usize>, plan: i64) -> String {
    let axis = if commit.is_some() { ",one_axis=1" } else { "" };
    format!("generalist:commit={}{axis},plan={plan}", commit.unwrap_or(SKILLED_AXIS))
}

/// `--knobs` (273): more of the player's knobs after a spec's own (a later one wins), so an
/// A/B variant needs no env switch; an unknown knob is the player's build error. The one
/// home for every read's `--knobs` and the knobs a read adds itself; an empty `k` adds nothing.
pub fn add_knobs(spec: &mut String, k: &str) {
    if k.is_empty() {
        return;
    }
    spec.push(if spec.contains(':') { ',' } else { ':' });
    spec.push_str(k);
}

/// The expert (Matt, 2026-12-03; 221): today's search-then-play player, the planner under
/// the author (docs/planner.md) on its one-run Act 1 plan and the career strategies
/// searched for its axis when stored (`strategy::career_key`), else the first axis's.
/// Run only when Matt asks (`hh-sim strategy`, the toolbar's expert, `--agents`).
/// Fund gets three seats (191).
pub fn expert(commit: Option<usize>) -> String {
    let own = strategy::career_key(commit);
    expert_on(commit, if stored(&own) { &own } else { strategy::CAREER })
}

fn expert_on(commit: Option<usize>, start: &str) -> String {
    let commit = commit.map_or(String::new(), |k| format!("commit={k},fund_procs=3,"));
    format!("author:econ=1,cond=0,{commit}plan={},strat={start}", plan::ECON_ARC)
}

/// The generalist's looks (433): one every this many ticks, a pace a person could keep
/// (player strategy): skilled's and medium's. Since 433 (Matt, 2026-12-21) the tiers differ by
/// what the player knows to do ([`MEDIUM_KNOBS`], [`CASUAL_KNOBS`]), not by how often it
/// looks. Before, skilled looked every 1 to 10 ticks and read no stronger for it.
pub const LOOK_GAP: u32 = 15;
/// The looks of the expert before `if` in the hands-off read ([`expert_medium`]; 200).
pub const MEDIUM_GAP: u32 = 15;
/// Casual's looks (433; 110 before, when the looks were its handicap): at least this many
/// ticks apart. With casual's knobs alone it read within one SE of medium at the same looks,
/// so its place under medium also rests on these (experiments/results/433_sim_player_overhaul).
pub const CASUAL_GAP: u32 = 45;
/// What medium does not know to do (433): the ship rules past the simple one (one ship of
/// the shortest color; no late-run rule: the generalist's `simple_ships`), and
/// skilled's talent order (449: a plain one, `simple_talents`), nor seats of its own for the pads'
/// loads and launches (519, `quay`).
pub const MEDIUM_KNOBS: &str = "simple_ships=1,simple_talents=1,quay=0,projects=2,insight_procs=2";
/// What casual does not know to do (433): medium's, and plain-line programs only (`plain`),
/// no speculator counters (no Arbitrage Engines, no Promote, neither Trade Promotion nor
/// Speculator Analysis: `engines=0,promote=0`; since 498 nor Market Awareness, which in Act 2 has
/// nothing left to return without them); and (519) energy bought from Earth as a daily source and a maker weighed against what it
/// would save buying (`grid=0,save=0`), and a rank worth playing for once the quests ask none (`act2_rank=0`).
/// It does sell whatever pays best, as medium (Matt, Dec 28; 545), and pay a second ship beside the first once
/// credits pile up (545).
pub const CASUAL_KNOBS: &str =
    "simple_ships=1,simple_talents=1,quay=0,projects=1,save=0,grid=0,act2_rank=0,plain=1,engines=0,promote=0,insight_procs=1,appease=0";
/// The deliberately simple player like Matt's own (484): two pads on the loading order's first
/// good (Helium-3), one processor on Promote, no Arbitrage Engines, one ship at a time;
/// the rest as casual, at medium's looks. (`cheap=100` buys the small items before growing on; 250, Market
/// Awareness's price, starves its growth.)
pub const SIMPLE_KNOBS: &str =
    "simple_ships=1,simple_talents=1,quay=0,projects=1,beside=0,save=0,grid=0,act2_rank=0,plain=1,engines=0,steer=0,pads=2,cheap=100,insight_procs=1,appease=0";

/// The medium tier (200, 221; by knowledge since 433): the generalist on
/// [`MEDIUM_PLAN`] with [`MEDIUM_KNOBS`], at skilled's looks.
pub fn medium(commit: Option<usize>) -> String {
    format!("{},{MEDIUM_KNOBS}", planning(commit, MEDIUM_PLAN))
}

/// [`expert`] at medium's looks ([`MEDIUM_GAP`]): the hands-off read's comparison row
/// (`experiments/handsoff.json`'s `author`, held to it by a test).
pub fn expert_medium(commit: Option<usize>) -> String {
    format!("{},min_gap={MEDIUM_GAP}", expert(commit))
}

/// The casual tier (200, 221; by knowledge since 433): the generalist on
/// [`CASUAL_PLAN`] with [`CASUAL_KNOBS`], looking at most every [`CASUAL_GAP`] ticks.
pub fn casual(commit: Option<usize>) -> String {
    format!("{},min_gap={CASUAL_GAP},{CASUAL_KNOBS}", planning(commit, CASUAL_PLAN))
}

/// The simple player (484; [`SIMPLE_KNOBS`]): a measuring player for `hh-sim`, not a tier and not
/// among the live autoplayer's (`live::PLAYERS`).
pub fn simple(commit: Option<usize>) -> String {
    format!("{},{SIMPLE_KNOBS}", planning(commit, CASUAL_PLAN))
}

/// The strong tier (354): the live autoplayer's default, [`skilled`] itself since 369 (its one
/// knob, `table_hold`, is every tier's default now). The name stays so the toolbar's default
/// and a browser's kept choice still mean a player.
pub fn strong(commit: Option<usize>) -> String {
    skilled(commit)
}

/// Skilled leaning on helping Earth build (551): Industry alone ticked, the Orbital Drydock
/// while it returns three quarters of its price, and ships of its own with what is left. A measuring player, not a tier (docs/generalist-ships.md, *The two specialists*).
pub const EARTH_FIRST_KNOBS: &str = "deep=1,yards=75";
/// Skilled leaning on ships of its own (551): no Drydock, the credits it saves going to
/// ships. A measuring player, not a tier.
pub const OWN_SHIPS_KNOBS: &str = "yards=0";

/// The Earth-first specialist ([`EARTH_FIRST_KNOBS`]): Fleet every timeline, as the next (659: both lean within it).
pub fn earth_first(commit: Option<usize>) -> String {
    format!("{},{EARTH_FIRST_KNOBS}", planning(commit, generalist::objective::FLEET))
}

/// The own-ships specialist ([`OWN_SHIPS_KNOBS`]).
pub fn own_ships(commit: Option<usize>) -> String {
    format!("{},{OWN_SHIPS_KNOBS}", planning(commit, generalist::objective::FLEET))
}

/// The players by name, each a spec for an axis (`None`: the first): what each name means
/// wherever a player is named (the autoplayer, `hh-sim generalist --tiers`, and a bare tier name
/// as an `--agents` spec, [`build`]).
pub const TIERS: &[(&str, Tier)] = &[
    ("simple", simple),
    ("casual", casual),
    ("medium", medium),
    ("skilled", skilled),
    ("strong", strong),
    ("earth-first", earth_first),
    ("own-ships", own_ships),
    ("expert", expert),
];

/// A tier: its spec for an axis (`None`: the first).
pub type Tier = fn(Option<usize>) -> String;

/// The tier named `name` ([`TIERS`]).
pub fn tier(name: &str) -> Option<Tier> {
    TIERS.iter().find(|t| t.0 == name).map(|t| t.1)
}

/// Every tier's name ([`TIERS`]), for an error that lists them.
pub fn tier_names() -> String {
    TIERS.iter().map(|t| t.0).collect::<Vec<_>>().join(", ")
}

/// Whether strategies are stored for `start`.
fn stored(start: &str) -> bool {
    strategy::File::built_in().starts.contains_key(start)
}

/// The expert ([`expert`]) on the strategies `runs` instead of a stored start's:
/// what `hh-sim strategy` searches with and reads.
pub fn expert_with(commit: Option<usize>, runs: BTreeMap<u32, strategy::Strategy>) -> Result<author::Author, String> {
    let mut a = expert_author(commit, &Knobs::default())?;
    a.strategies = runs;
    Ok(a)
}

/// The expert's author ([`expert`]'s knobs, built in one place) with no strategies yet:
/// `econ=1`, `cond=0`, and for an axis `commit` with Fund's three seats, each under the
/// knobs of `extra` (a knob given wins), on the one-run Act 1 plan. The caller sets its
/// strategies (`strategy::File::career_runs`, or a search's own). [`expert_on`]'s spec
/// string says the same, kept because specs are recorded in checkpoints and reads.
pub fn expert_author(commit: Option<usize>, extra: &Knobs) -> Result<author::Author, String> {
    let mut k = extra.clone();
    let mut base = vec![("econ", 1), ("cond", 0)];
    if let Some(c) = commit {
        base.extend([("commit", c as i64), ("fund_procs", 3)]);
    }
    for (key, v) in base {
        k.0.entry(key.to_string()).or_insert(v);
    }
    Ok(author::Author::new(&k).with_plan(plan::econ_arc()?))
}

/// The axis a skilled player with no axis named commits to in Act 1, before its plan's objectives bring their own
/// (659; vs-human's, the live autoplayer's with no ideology), and Set current quest's throughout: the
/// Nationalist, the first axis (a default, 191).
pub const SKILLED_AXIS: usize = 1;

/// A player's name and its agent spec: `name=kind[:key=value,...]` names a
/// player (`slow=author:min_gap=110`); a bare spec is its own name.
pub fn named(player: &str) -> (&str, &str) {
    let head = player.split(':').next().unwrap_or(player);
    match head.split_once('=') {
        Some((name, _)) => (name, &player[name.len() + 1..]),
        None => (player, player),
    }
}

/// A player's agent kind: `author` for `slow=author:min_gap=110`.
pub fn kind(player: &str) -> &str {
    let spec = named(player).1;
    spec.split_once(':').map_or(spec, |x| x.0)
}

/// Builds an agent from its spec (`[name=]kind[:key=value,...]`) for a game
/// seed.
///
/// Knob values are integers but for the author's `plan=` and `strat=`, the generalist's
/// `talents=` and `handsoff`'s `loadout=<path>`, which plays
/// another loadout file instead of the built-in one (from disk, or the farm's tree: a loadout
/// sweep is one ladder of named variants, no rebuild; the path can't hold a
/// `,`, the knob separator).
pub fn build(player: &str, seed: u64) -> Result<Box<dyn Agent>, String> {
    let spec = named(player).1;
    // A bare tier name (`expert`, `skilled`, ...) is that tier's spec with no axis named.
    if let Some(t) = tier(spec) {
        // (659: its plan brings each timeline's; the expert has no plan, so the first axis.)
        return build(&t((spec == "expert").then_some(SKILLED_AXIS)), seed);
    }
    let (kind, rest) = spec.split_once(':').unwrap_or((spec, ""));
    // `side:<author knobs>`: the autopilot's side-content driver over that author (206).
    if kind == "side" {
        return Ok(Box::new(side::Side::new(build(&format!("author:{rest}"), seed)?)?));
    }
    let mut knobs = BTreeMap::new();
    let mut loadout_path = None;
    let mut plan = None;
    let mut strat = None;
    let mut talents = None;
    for kv in rest.split(',').filter(|s| !s.is_empty()) {
        let (k, v) = kv.split_once('=').ok_or_else(|| format!("agent {spec:?}: expected key=value, got {kv:?}"))?;
        if kind == "handsoff" && k == "loadout" {
            loadout_path = Some(v);
            continue;
        }
        // `plan=<name>`: `econ_arc` (`plan.rs`), or a path to a plan's JSON (disk, or the farm's tree).
        if kind == "author" && k == "plan" {
            plan = Some(read_plan(v)?);
            continue;
        }
        // `talents=<id>+<id#part>...`: a talent order in place of the table's (450).
        if kind == "generalist" && k == "talents" {
            talents = Some(generalist::cases::read_order(v)?);
            continue;
        }
        // `plan=<objective>+<objective>...`: what each timeline is for (659), or the digits that name them.
        if kind == "generalist" && k == "plan" && v.parse::<i64>().is_err() {
            knobs.insert(k.to_string(), generalist::objective::plan_of(v)?);
            continue;
        }
        // `strat=<start>`: the strategies stored for that start (`strategy.rs`). The
        // career's may be absent (the model's own defaults then play); any other start
        // must be stored.
        if kind == "author" && k == "strat" {
            let file = strategy::File::built_in();
            strat = Some(match file.starts.get(v) {
                Some(f) => f.runs.clone(),
                None if strategy::is_career(v) => BTreeMap::new(),
                None => {
                    return Err(format!("agent {spec:?}: no strategies stored for start {v:?} ({})", strategy::PATH))
                }
            });
            continue;
        }
        let v: i64 = v.parse().map_err(|_| format!("agent {spec:?}: {k}={v} is not an integer"))?;
        knobs.insert(k.to_string(), v);
    }
    let knobs = Knobs(knobs);
    match kind {
        "random" => {
            knobs.check(random::KNOBS, kind)?;
            Ok(Box::new(random::Random::new(seed, &knobs)))
        }
        "greedy" => {
            knobs.check(builder::KNOBS, kind)?;
            Ok(Box::new(builder::Greedy::new(&knobs)))
        }
        "author" => {
            let known: Vec<&str> = author::KNOBS.iter().chain(planner::under::KNOBS).copied().collect();
            knobs.check(&known, kind)?;
            if knobs.get("econ", 1) == 0 {
                return Err(format!(
                    "agent {spec:?}: econ=0 was the plain author, removed (200): every author plays the planner"
                ));
            }
            let mut a = author::Author::new(&knobs);
            a.strategies = strat.unwrap_or_default();
            Ok(Box::new(match plan {
                Some(p) => a.with_plan(p),
                None => a,
            }))
        }
        "generalist" => {
            knobs.check(generalist::KNOBS, kind)?;
            Ok(Box::new(generalist::Generalist::new(&knobs).with_talents(talents)))
        }
        "handsoff" => {
            // 328: `var_<name>` knobs set the loadout's variables (`HandsOff::new` checks them).
            let plain =
                Knobs(knobs.0.iter().filter(|(k, _)| !k.starts_with("var_")).map(|(k, v)| (k.clone(), *v)).collect());
            plain.check(&handsoff::knobs(), kind)?;
            let text = loadout_path.map(read_loadout).transpose()?;
            let file = loadout_path.zip(text.as_deref());
            Ok(Box::new(handsoff::HandsOff::new(&knobs, file)?))
        }
        _ => {
            Err(format!("unknown agent {kind:?} (rungs: {})", RUNGS.iter().map(|r| r.0).collect::<Vec<_>>().join(", ")))
        }
    }
}

/// A `plan=<name>` knob's plan: [`plan::ECON_ARC`], else a plan JSON file at that path
/// (from disk, or the farm's tree in a farm run).
fn read_plan(name: &str) -> Result<plan::Plan, String> {
    if name == plan::ECON_ARC {
        return plan::econ_arc();
    }
    if !name.ends_with(".json") {
        return Err(format!(
            "plan={name}: not {} nor a .json path (the tier plans went with the plain author, 200)",
            plan::ECON_ARC
        ));
    }
    // From the working directory (the repo root), else from this crate's checkout:
    // tests run in the crate.
    let text = read_loadout(name)
        .or_else(|e| read_loadout(&format!("../../{name}")).map_err(|_| e))
        .map_err(|e| e.replace("loadout=", "plan="))?;
    serde_json::from_str(&text).map_err(|e| format!("plan={name}: {e}"))
}

/// A `loadout=<path>` knob's file (from disk, or the farm's tree in a farm run).
fn read_loadout(path: &str) -> Result<String, String> {
    crate::files::read(path).map_err(|e| format!("loadout={e}"))
}

/// Whether a project can take funding now: unlocked, and not completed unless repeatable
/// (299: the Ships group's classes stay open after a completion). The one test for an
/// open project wherever a player funds or counts its draw.
pub fn fundable(p: &hh_core::view::ProjectView) -> bool {
    p.unlocked && (!p.completed || p.repeatable)
}

/// ATLAS's share of new Insight (477): `percent` of it goes to him until his price is met,
/// set at a look when it isn't that already. Strategy.
pub fn appease_atlas(p: &mut Player, percent: u32) {
    let v = p.view();
    if v.atlas.as_ref().is_some_and(|a| a.share_blocked.is_none() && a.share != percent) {
        let _ = p.apply(&Action::SetAtlasShare { percent });
    }
}

/// Every sim player's fixed hand on pads (the golden script, `hh_core::driver`,
/// keeps its own, deliberately unlike this one; see its comment there): a No-cargo pad carries the first
/// good a pad may carry now (`pad_goods`: Titanium during Smelting and First Shipment, then the
/// loading priority's first, He-3 at baseline), and so does a first pad on
/// another good (their Titanium pad turns to He-3 after First Shipment): empty, or loaded when its cargo fits back in the stockpile
/// (a switch returns it; a pad reloaded with Titanium in the look that
/// launched First Shipment's otherwise kept it all run, buying Titanium to ship
/// it: 121). Player strategy, not a rule (docs/agents.md).
pub fn pick_cargo(p: &mut Player) {
    let v = p.view();
    let first = v.pad_goods.first().cloned();
    let picks: Vec<Action> = (0..v.pads.len())
        .filter(|&i| {
            let pad = &v.pads[i];
            let fits = pad.good.as_deref().is_some_and(|g| cap(v, g).is_none_or(|c| amount(v, g) + pad.cargo <= c));
            pad.good.is_none() || (i == 0 && pad.good != first && (pad.cargo == Fx::ZERO || fits))
        })
        .map(|i| Action::SetPadGood { pad: i as u32, good: first.clone() })
        .collect();
    let mut picked = false;
    for a in picks {
        picked |= p.apply(&a).is_ok();
    }
    if picked {
        // A kept view (`Player::set_seat`) would pick the same pads again.
        p.refresh();
    }
}

/// A reached "Pick one" Earth Tech branch gives nothing until picked (it no longer holds up its
/// track, 293):
/// the player takes each waiting branch's first part at once (258; free). Player strategy.
pub fn pick_branches(p: &mut Player) {
    let picks: Vec<Action> = hh_core::content::content()
        .earth_tech
        .iter()
        .filter(|t| hh_core::modules::earth_tech::waiting(&p.session().state, t))
        .filter_map(|t| {
            t.parts
                .iter()
                .flatten()
                .next()
                .map(|part| Action::EarthTechPick { upgrade: t.id.clone(), part: part.id.clone() })
        })
        .collect();
    for a in picks {
        let _ = p.apply(&a);
    }
}

/// The cargo the active `launch_cargo` quest asks one launch to carry.
fn launch_ask(v: &View) -> Option<Fx> {
    v.quest.as_ref().filter(|q| q.kind == "launch_cargo").and_then(|q| q.progress.as_ref()).map(|x| x.target)
}

/// (405) Before Launch Pads opens (the hand launches of First Shipment and Full Load, [`hand_launch`]), a pad
/// holds what it would launch (full, or the active `launch_cargo` quest's ask) and its fuel,
/// but the energy on hand is short of a launch's draw: the player lets energy gather for it.
/// Later, on every full pad, the same pause cost the skilled player Act 1's Telescope (405's
/// tier test). Player strategy.
pub fn launch_waits_on_energy(v: &View) -> bool {
    if command_unlocked(v, roles::launch()) {
        return false;
    }
    let ask = launch_ask(v);
    v.pads.iter().any(|p| {
        p.active
            && p.good.is_some()
            && p.cooldown == 0
            && p.fueled
            && !p.powered
            && (p.cargo >= p.capacity || ask.is_some_and(|t| p.cargo >= t))
    })
}

/// (406) The author's launch hold, in any act: a full, fueled pad back from its trip waits
/// only on the energy a launch draws, and energy isn't gathering toward it by itself (its
/// rate at most 0, or more than [`LAUNCH_ENERGY_DAYS`] days off). Gated so, it doesn't fire
/// while energy comes anyway (405: an ungated hold on every full pad cost the generalist's
/// Telescope). Player strategy.
pub fn launch_energy_short(v: &View) -> bool {
    let have = amount(v, "energy");
    let r = rate(v, "energy");
    v.pads.iter().any(|p| energy_waiting(p) && ticks_to(have, p.energy, r).is_none_or(|t| t > LAUNCH_ENERGY_DAYS))
}

/// (406) A full, fueled pad back from its trip waits only on a launch's energy, however fast
/// that energy comes ([`launch_energy_short`] without its rate gate; the author's hold, once
/// on, lasts while this holds).
pub fn launch_energy_waits(v: &View) -> bool {
    v.pads.iter().any(energy_waiting)
}

fn energy_waiting(p: &hh_core::view::PadView) -> bool {
    p.active && p.good.is_some() && p.cooldown == 0 && p.fueled && !p.powered && p.cargo >= p.capacity
}

/// Days of energy gathering on its own that [`launch_energy_short`] waits out before holding
/// (player strategy).
const LAUNCH_ENERGY_DAYS: u64 = 10;

/// Before Launch Pads opens (Full Load's completion), a player launches pads by
/// hand from their cards: a full one, or one carrying what the active
/// `launch_cargo` quest asks for (First Shipment's 20 titanium). Player strategy.
pub fn hand_launch(p: &mut Player) {
    let v = p.view();
    if command_unlocked(v, roles::launch()) {
        return;
    }
    let ask = launch_ask(v);
    let pads: Vec<u32> = (0..v.pads.len())
        .filter(|&i| {
            let pad = &v.pads[i];
            pad.can_launch && (pad.cargo >= pad.capacity || ask.is_some_and(|t| pad.cargo >= t))
        })
        .map(|i| i as u32)
        .collect();
    let launched = !pads.is_empty();
    for pad in pads {
        let _ = p.apply(&Action::Launch { pad });
    }
    // An emptied pad takes its cargo now: left for the next look, the standing
    // cycle loaded the old good again and the switch to He-3 never came (154).
    if launched {
        // On the emptied pads, not a kept view's (`Player::set_seat`).
        p.refresh();
        pick_cargo(p);
    }
}

// Research lists in `builder.rs`, kept out of the name-tested files: `buys_research` (what a sim
// player may buy) and `BLUEPRINTS` (the committed author's Fund research check,
// `Directives::fund_research`).
pub use builder::{buys_research, BLUEPRINTS};

// Shared view readers (`amount` and `command_cost` wrap `View`'s own, shared with
// `driver.rs`).

pub fn amount(v: &View, id: &str) -> Fx {
    v.amount(id)
}

/// A building's next credits price (0 if it costs none).
pub fn credits_price(b: &hh_core::view::BuildingView) -> Fx {
    b.cost.get("credits").copied().unwrap_or(Fx::ZERO)
}

/// Whether some active building makes `res`.
pub fn made(v: &View, res: &str) -> bool {
    v.buildings.iter().any(|x| x.active > 0 && x.produces.contains_key(res))
}

pub fn cap(v: &View, id: &str) -> Option<Fx> {
    v.resources.iter().find(|r| r.id == id).and_then(|r| r.cap)
}

/// Whether `res` sits at (or past) its cap; never for an uncapped resource.
pub fn at_cap(v: &View, res: &str) -> bool {
    cap(v, res).is_some_and(|c| amount(v, res) >= c)
}

/// Whether an active pad on `res` has room for more of it and can load now (403: not one
/// returning from a launch).
pub fn pad_takes(v: &View, res: &str) -> bool {
    v.pads.iter().any(|p| p.active && p.cooldown == 0 && p.good.as_deref() == Some(res) && p.cargo < p.capacity)
}

/// A resource's net change a day in the view.
pub fn rate(v: &View, res: &str) -> Fx {
    v.resources.iter().find(|r| r.id == res).map_or(Fx::ZERO, |r| r.change_per_day)
}

/// The upkeep resources input-starved buildings are short of (on hand below
/// what their active copies need).
pub fn starved_inputs(v: &View) -> BTreeSet<&str> {
    let mut starved = BTreeSet::new();
    for b in &v.buildings {
        if b.active > 0 && b.stall == Some(hh_core::state::Stall::InputStarved) {
            for (res, need) in b.upkeep {
                if amount(v, res) < need.mul_int(b.active as i64) {
                    starved.insert(res.as_str());
                }
            }
        }
    }
    starved
}

pub fn command_unlocked(v: &View, id: &str) -> bool {
    v.commands.iter().any(|c| c.id == id && c.unlocked)
}

pub fn command_cost(v: &View, id: &str, res: &str) -> Fx {
    v.command_cost(id, res)
}

/// Whole ticks for `have` to reach `need` growing `rate` a day: 0 if it
/// already has, `None` if it doesn't grow.
pub fn ticks_to(have: Fx, need: Fx, rate: Fx) -> Option<u64> {
    if have >= need {
        return Some(0);
    }
    if rate <= Fx::ZERO {
        return None;
    }
    // Whole ticks, rounded up (at least one: it isn't there yet).
    Some(((need - have) / rate).ceil_int().max(1) as u64)
}

/// Ticks until every cost of `cost` is on hand: credits at `credit_rate`
/// (the player's own reading of its income), anything else at its view rate.
/// `None` when some cost doesn't grow.
pub fn ticks_to_afford(v: &View, cost: &BTreeMap<String, Fx>, credit_rate: Fx) -> Option<u64> {
    let mut most = 0u64;
    for (res, &need) in cost {
        let rate = if res == "credits" { credit_rate } else { rate(v, res) };
        most = most.max(ticks_to(amount(v, res), need, rate)?);
    }
    Some(most)
}

/// A player's reading of its credit income: credits earned this run between
/// two looks, a day.
#[derive(Debug, Clone, Default)]
pub struct Income {
    last: Option<(u32, u64, Fx)>,
    pub rate: Fx,
}

impl Income {
    pub fn read(&mut self, v: &View) {
        let now = (v.run, v.tick, v.run_stats.credits_earned);
        if let Some((run, tick, earned)) = self.last {
            if run == now.0 && now.1 > tick {
                self.rate = (now.2 - earned) / Fx::from_int((now.1 - tick) as i64);
            } else if run != now.0 {
                self.rate = Fx::ZERO;
            }
        }
        self.last = Some(now);
    }
}

#[cfg(test)]
mod tiers {
    use crate::career::{play, Game, GameResult};
    use crate::milestones::Milestones;

    const BASELINE: &str = include_str!("../../../../configs/baseline.json");

    fn career(agent: &str, seed: u64, config: &str) -> GameResult {
        let config = hh_core::Config::from_json(config).unwrap();
        let ms = Milestones::from_json(include_str!("../../../../configs/sim/milestones.json")).unwrap();
        let g = Game {
            config: &config,
            seed,
            scenario: None,
            agent,
            retirements: 3,
            // 289: casual's Telescope came on day 6,767 (seed 1) once Deep Core Survey went.
            max_ticks: 8000,
            milestones: &ms,
            objectives: &[],
            trace: false,
        };
        play(&g).unwrap()
    }

    /// How far a career got: quests done, then its best rank on the axis it funds. (417,
    /// Matt: no Act 1 length tie-break; the order allows ties. 537: quests, not projects paid. A
    /// player may now decline or put off a project, and casual, which counts only credits, pays its
    /// first a run before the tiers that also build with theirs, then earns half as much.)
    fn reach(r: &GameResult) -> (usize, i64) {
        (r.quests.len(), r.best_ranks.values().copied().max().unwrap_or(0))
    }

    /// A spec's knobs (`key=value`) less the axis and the look gap: what a tier does not know
    /// to do. By name: `projects` is how much of the judge a tier knows, and both lower tiers set it.
    fn unknown(spec: &str) -> std::collections::BTreeSet<&str> {
        let knobs = spec.split_once(':').expect("a spec with knobs").1;
        let names = knobs.split(',').map(|k| k.split_once('=').expect("key=value").0);
        names.filter(|k| !["commit", "min_gap", "one_axis", "plan"].contains(k)).collect()
    }

    /// The tiers differ by what the player knows to do (433, Matt): skilled knows everything,
    /// and what medium does not know, casual does not either.
    #[test]
    fn each_tier_knows_what_the_one_below_does() {
        let (c, m, s) = (super::casual(Some(1)), super::medium(Some(1)), super::skilled(Some(1)));
        assert!(unknown(&s).is_empty(), "{s}");
        assert!(unknown(&m).is_superset(&unknown(&s)) && unknown(&m) != unknown(&s), "{m}");
        assert!(unknown(&c).is_superset(&unknown(&m)) && unknown(&c) != unknown(&m), "{c}");
    }

    /// A regression guard, not the tiers' measure: on one seed and three runs, no tier gets
    /// farther than the one above it (ties pass). The measure is the fleet held at the
    /// arrival over timelines 2-4 on paired seeds (433, Matt; `scripts/farm_pair.py`,
    /// docs/rulings/sim-players.md): too long for a test. An economy change that turns this
    /// red calls for `the_guard_over_many_seeds`, then that read, never for tuning the
    /// players to seed 1. Casual also still buys research in run 1.
    #[test]
    #[ignore = "slow lane: three careers of three runs (~2 s)"]
    fn no_tier_passes_the_one_above_it() {
        // Side by side (286): three independent careers, the test's time is its longest.
        let (c, m, s) = std::thread::scope(|sc| {
            let one = |agent: String| career(&agent, 1, BASELINE);
            let c = sc.spawn(move || one(super::casual(Some(1))));
            let m = sc.spawn(move || one(super::medium(Some(1))));
            let s = one(super::skilled(Some(1)));
            (c.join().unwrap(), m.join().unwrap(), s)
        });
        assert!(
            reach(&c) <= reach(&m) && reach(&m) <= reach(&s),
            "casual {:?}, medium {:?}, skilled {:?}",
            reach(&c),
            reach(&m),
            reach(&s)
        );
        assert!(
            c.runs.first().is_some_and(|r| r.research >= 2),
            "casual's run 1 research: {:?}",
            c.runs.first().map(|r| r.research)
        );
    }

    /// The guard above over seeds 1 to N, a line a seed: whether its red is one seed's noise or
    /// a stall the new rules cause (511; 501's was red on 7 of 16 seeds, 0 with the old pads).
    /// A read on request (docs/rules-changes.md, the tiers' guard): `HH_TIER_SEEDS=16 cargo
    /// test-fast -p hh-sim the_guard_over -- --ignored --nocapture`, with
    /// `HH_TIER_CONFIG=<config file, absolute>` for another config's side. The full lane skips it unset.
    #[test]
    #[ignore = "a read, on request: HH_TIER_SEEDS=16 (its doc)"]
    fn the_guard_over_many_seeds() {
        let Ok(seeds) = std::env::var("HH_TIER_SEEDS") else { return };
        let seeds: usize = seeds.parse().expect("HH_TIER_SEEDS is a count");
        let config = std::env::var("HH_TIER_CONFIG").map_or_else(
            |_| BASELINE.to_string(),
            |f| std::fs::read_to_string(&f).unwrap_or_else(|e| panic!("{f}: {e}")),
        );
        let tiers = [super::casual(Some(1)), super::medium(Some(1)), super::skilled(Some(1))];
        let played = crate::pool::par_map(seeds * 3, crate::THREADS, |i| {
            reach(&career(&tiers[i % 3], (i / 3 + 1) as u64, &config))
        });
        let mut reds = 0;
        for (i, x) in played.chunks(3).enumerate() {
            let red = x[0] > x[1] || x[1] > x[2];
            reds += usize::from(red);
            let mark = if red { ": RED" } else { "" };
            println!("seed {}: casual {:?}, medium {:?}, skilled {:?}{mark}", i + 1, x[0], x[1], x[2]);
        }
        println!("red on {reds} of {seeds} seeds");
    }

    /// A bare tier name is an agent spec (229: `trace --agents expert`).
    #[test]
    fn a_tier_name_builds_its_tier() {
        for (name, _) in super::TIERS {
            super::build(name, 1).unwrap_or_else(|e| panic!("{name}: {e}"));
        }
        assert!(super::build("expert:commit=2", 1).is_err(), "a tier name takes no knobs");
    }
}
