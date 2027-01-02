//! `hh-sim timelines`: a career through Act 2's timelines (216). A live player (the
//! debug autoplayer's, `live::spec`) plays from a new game until N timelines have
//! ended; each end prints its calendar, its runs, its records' measures, the
//! arrival's waves as the rules fought them (232: each wave's record, read, not played
//! again) and the timeline records passed down.
//! Every rule is hh-core's; this reads files, plays and prints.

use std::collections::BTreeMap;
use std::fmt::Write as _;

use hh_core::record::Session;
use hh_core::state::TimelineEnd;
use hh_core::Fx;
use serde::Serialize;

use crate::agents::generalist::priced;
use crate::career::{drive, Watch};
use crate::{agents, live, load_config, usage, Fail, BASELINE};

mod achievements;
use achievements::AchievementRead;
pub use achievements::Earned;
mod market;
pub use market::MarketRead;
mod report;
pub use report::text;
mod science;
pub use science::ScienceRead;
mod player_fleet;
mod ship_funding;
mod tools;
pub use player_fleet::{AtlasRead, Choices, FleetRead, RunLand};
pub use ship_funding::ShipFunding;
pub use tools::{warnings, ToolUse};

/// The projects a fall's `done` line reports by year: Artificial Cognition (258) and the
/// rank-5 ideology projects (291), AEGIS (296: the hands-free programs fund it) and the Deep
/// Space Telescope's rebuild (325: its alert level; timeline 1's stands from the reveal).
const TRACKED_PROJECTS: [&str; 6] =
    ["artificial_cognition", "power_exchange", "ai_consciousness", "research_archive", "aegis", "deep_space_telescope"];

/// The repeatable projects whose every completion the read lists (448, 550).
const REPEATED: [&str; 2] = ["science_institute_grant", "orbital_drydock"];

/// [`REPEATED`]'s completions now.
fn repeated(g: &hh_core::GameState) -> [u32; REPEATED.len()] {
    let c = hh_core::content::content();
    REPEATED.map(|id| c.project(id).map_or(0, |p| hh_core::modules::projects::completions(g, p)))
}

pub const USAGE: &str = "\
  hh-sim timelines [--seed S] [--timelines N] [--player casual|medium|skilled|strong|expert|simple|earth-first|own-ships] [--ideology AXIS|none] [--plan O,O,...] [--spec SPEC]
                   [--max-ticks T] [--config F] [--set module.key=value]... [--json] [--earth-tech PERCENT,PG[,TRACK+TRACK]] [--knobs k=v,...]
                   [--from STATE [--row ROW]] [--save STATE] [--lean] [--stop-won]
                                                   a career from a new game through N timelines (default 3): each fall's
                                                   calendar, runs, credits, investment, arrival battle and the records after;
                                                   --plan credits,insight,fleet (659): an objective a timeline, the last one held
                                                   (credits, insight, fleet), in place of the tier's own plan;
                                                   --ideology AXIS holds for every timeline, none (the default) takes each objective's;
                                                   --spec SPEC: any agent's spec (docs/agents.md), in place of --player and --ideology (282);
                                                   --knobs: more of the player's knobs (the generalist's, `generalist::KNOBS`),
                                                   after the tier's and --earth-tech's, a later one winning;
                                                   --earth-tech: in Act 2 the player also sends PERCENT of its science and
                                                   keeps PG Proving Grounds (246's read: can it triple Earth's own science?);
                                                   with tracks (255: industry+space), it ticks them, so what it sends goes there;
                                                   --set: a config param changed, as `compare --set` (394; with --from the state
                                                   plays on under the read's config so changed);
                                                   --save STATE: the state as the career stops, written to STATE (366);
                                                   --from STATE: play on from that saved state, N more timelines, under its own
                                                   config or, with --config, that one (375); `{seed}` in STATE or --save's
                                                   path is the seed, so a farm plays one state a seed (states under a farm/);
                                                   --row ROW: an Earth Tech row given at its first tick, by the cheat (537);
                                                   --lean (with --json only): the watch skips its ship-funding, achievement,
                                                   Earth Tech, market, science and projects-paid reads (429: `ab` passes it for its arms): the same
                                                   career, its record marked `lean` with those parts left empty;
                                                   --stop-won: the career ends with its first won timeline (545)
";

/// One fall, as the command prints it.
#[derive(Debug, Clone, Serialize)]
pub struct Fall {
    /// 659: what the player played the timeline for and its ideology (empty for a player with no plan), the year
    /// the alert bar filled, if it did, and the alert Warn Earth added.
    pub objective: String,
    pub ideology: String,
    pub alert_full: Option<i64>,
    pub warned: Fx,
    pub end: TimelineEnd,
    /// The year the timeline's calendar started.
    pub from_year: i64,
    /// The calendar's first year (calendar day 0) and its days a year.
    pub start_year: i64,
    pub days_per_year: i64,
    /// Runs played in the timeline (retirements + the run the fall ended).
    pub runs: u32,
    /// Career ticks the timeline took (gaps aren't ticks).
    pub ticks: u64,
    /// The arrival's waves fought (232), in order.
    pub battles: Vec<BattleSummary>,
    /// The credit multiplier and each axis's record rank after the fall.
    pub credit_mult: Fx,
    pub ranks: BTreeMap<String, i64>,
    /// (345) Every record after the fall with its source timeline and wave bonus.
    pub records: Vec<RecordRead>,
    /// The Cortex (223): the most talent points spent at once in the timeline, and its
    /// retirements with a setup held: how many kept setup and Insight, and how many didn't.
    pub cortex: CortexRead,
    /// Earth Tech at the arrival (237): each open track's rows reached and its points.
    pub earth_tech: EarthTechRead,
    /// What the timeline completed and the year (258): each quest, then each of
    /// [`TRACKED_PROJECTS`] as `project:<id>`, and each completion of [`REPEATED`]'s (448). Every other
    /// project: `end.chronicle.pins`.
    pub done: Vec<(String, i64)>,
    /// The timeline's launches (each weighted by how full) as each quest completed, and
    /// `end` at its end (299: Feed the Shipyards' read).
    pub launches: Vec<(String, i64)>,
    /// Ships-group completions over the timeline (299: the player's own warships).
    pub ships_built: u32,
    /// Buildings bought over the timeline (277): copies and credits, by building (timeline
    /// 1 from the reveal).
    pub spent: BTreeMap<String, Spent>,
    /// 307: the fleet at the arrival split by who made it, each run's land owned, and ATLAS.
    pub fleet: FleetRead,
    pub runs_land: Vec<RunLand>,
    pub atlas: AtlasRead,
    /// 604: days with a building short of its upkeep.
    pub short_days: crate::short_days::ShortDays,
    /// 310: credits by source, the speculators' take and the counters' costs.
    pub market: MarketRead,
    /// 498: science by source and use, research bought by item, full launches' relief.
    pub science: ScienceRead,
    /// 317: the program entries the player holds in its tabs (every tab, notes and `var` lines
    /// not counted), the mean over the timeline's ticks: the simplicity prior's length.
    pub program_len: Fx,
    /// 340: the timeline's ship-project funding ([`ShipFunding`]).
    pub ship_funding: ShipFunding,
    /// 537: what each project was paid over the timeline, by resource, unfinished ones too (what a super
    /// timeline carried in counted). When each was done: `end.chronicle.pins`.
    pub projects_paid: BTreeMap<String, BTreeMap<String, Fx>>,
    /// 613: how much of `projects_paid` was excess production (`Run.project_excess`, summed a day at a
    /// time); the rest came by a set rate. A run's last day is missed: its takes go with the run.
    pub projects_excess: BTreeMap<String, BTreeMap<String, Fx>>,
}

/// Earth Tech at a timeline's end (237's pacing read): per track `(id, rows reached, rows,
/// points)`, and whether the player intervened at any point in the timeline (a funnel
/// above 0, a track ticked, or a Proving Grounds owned).
#[derive(Debug, Clone, Default, Serialize)]
pub struct EarthTechRead {
    pub tracks: Vec<(String, u32, u32, Fx)>,
    pub intervened: bool,
    /// At the same tick (246): the timeline's Earth Tech made (Active) and Earth Tech
    /// control (Focus's share).
    pub made: Fx,
    pub control: Fx,
    /// The most control (Focus's share) any tick of the timeline up to the arrival had.
    pub control_peak: Fx,
    /// The most Proving Grounds owned at once up to the arrival (248: the `--earth-tech`
    /// knob's buys can be refused all timeline; the report says so).
    pub proving_grounds_peak: u32,
    /// What Focus gave each track up to the arrival, after its gain multiplier (447): every
    /// day's share as the day began, a gap's days at the last day's. The rest of a track's
    /// points is what Earth kept there, what was sent and what projects and Funds granted.
    pub focused: BTreeMap<String, Fx>,
    /// Days up to the arrival each track was ticked (575).
    pub ticked: BTreeMap<String, u32>,
}

/// Tracks' ids and points.
type TrackPoints = Vec<(&'static str, Fx)>;

/// What `done` finished copies of project `p` cost in `res`, each at its own price.
fn copies_paid(r: &hh_core::Rules, g: &hh_core::GameState, p: &hh_core::content::Project, res: &str, done: u32) -> Fx {
    let cost = |k| hh_core::modules::projects::cost_after(r, g, p, res, k);
    match &p.repeat {
        // (The Orbital Drydock and the Science Institute Grant: each copy dearer.)
        Some(x) if x.cost_growth != Fx::ONE => (0..done).fold(Fx::ZERO, |a, k| a.saturating_add(cost(k))),
        _ if done == 0 => Fx::ZERO,
        _ => cost(0).mul_int(i64::from(done)),
    }
}

/// What each project has been paid this timeline (537): its completions at what each cost, and its progress.
fn projects_paid(r: &hh_core::Rules, g: &hh_core::GameState) -> BTreeMap<String, BTreeMap<String, Fx>> {
    use hh_core::modules::projects;
    let mut out = BTreeMap::new();
    for p in &hh_core::content::content().projects {
        let (done, begun) = (projects::completions(g, p), projects::progress(g, p));
        if done == 0 && begun.is_none() {
            continue;
        }
        let paid = p
            .costs
            .keys()
            .map(|res| {
                let whole = copies_paid(r, g, p, res, done);
                (res.clone(), whole.saturating_add(begun.and_then(|m| m.get(res)).copied().unwrap_or(Fx::ZERO)))
            })
            .collect();
        out.insert(p.id.clone(), paid);
    }
    out
}

/// What Focus gives each track over a day from this state (447).
fn focus_gain(r: &hh_core::Rules, g: &hh_core::GameState) -> TrackPoints {
    use hh_core::modules::earth_tech as et;
    et::passive_split(r, g, et::focus_now(r, g))
        .into_iter()
        .filter(|x| x.2 > Fx::ZERO)
        .map(|(t, _, f)| (t, f * et::gain_mult(r, g, t)))
        .collect()
}

/// Each open track's rows reached and in all, and its points, into `out`, reusing its entries
/// (305: read every tick to the arrival).
fn earth_tech_read_into(r: &hh_core::Rules, g: &hh_core::GameState, out: &mut Vec<(String, u32, u32, Fx)>) {
    use hh_core::modules::earth_tech as et;
    use std::sync::OnceLock;
    let c = hh_core::content::content();
    // Each track's rows, in content order, found once.
    static ROWS: OnceLock<Vec<Vec<&'static hh_core::content::EarthTech>>> = OnceLock::new();
    let rows = ROWS.get_or_init(|| {
        c.earth_tech_tracks.iter().map(|t| c.earth_tech.iter().filter(|u| u.track == t.id).collect()).collect()
    });
    let mut k = 0;
    for (t, rows) in c.earth_tech_tracks.iter().zip(rows).filter(|(t, _)| et::track_open(r, g, t)) {
        let reached =
            rows.iter().filter(|u| et::held(g, &u.id) || et::waiting(g, u) || et::picked(g, u).is_some()).count();
        let all = rows.iter().filter(|u| et::exists(g, u)).count();
        let row = (reached as u32, all as u32, et::points(g, &t.id));
        match out.get_mut(k) {
            Some(e) if e.0 == t.id => (e.1, e.2, e.3) = row,
            Some(e) => *e = (t.id.clone(), row.0, row.1, row.2),
            None => out.push((t.id.clone(), row.0, row.1, row.2)),
        }
        k += 1;
    }
    out.truncate(k);
}

fn intervening(g: &hh_core::GameState) -> bool {
    g.saga.earth_tech.funnel > 0
        || !g.saga.earth_tech.ticked.is_empty()
        || g.run.buildings.get("proving_grounds").is_some_and(|h| h.owned > 0)
}

/// What a timeline did with the Cortex (`hh-sim timelines`, 223).
#[derive(Debug, Clone, Default, Serialize)]
pub struct CortexRead {
    pub peak_spent: u32,
    pub retirements_kept: u32,
    pub retirements_lost: u32,
    /// After the fall: whether the setup was empty, the next timeline's starting Insight,
    /// and `timeline_carry` × the Insight record it should be.
    pub wiped: bool,
    pub start_insight: Fx,
    pub carry_due: Fx,
}

#[derive(Debug, Clone, Serialize)]
pub struct BattleSummary {
    pub outcome: String,
    pub wave: u32,
    /// The calendar year it was fought.
    pub year: i64,
    pub ships_start: u32,
    pub ships_left: u32,
    pub ticks: u64,
    pub fingerprint: String,
    /// The battle's ratio as its summary shows it (`view::battle_summary`; 1.0 an even
    /// fight): 317's main measure while nothing wins.
    pub ratio: Fx,
    /// (345) Earth's fleet strength as the wave began, as the summary shows it
    /// (`earth.strength`; the handsfree line's `str`).
    pub strength: Fx,
}

/// (345) A timeline record after a fall (`timeline::records`): its raw measure, the ended
/// timeline it comes from (0: none yet), that timeline's waves won and wave bonus.
#[derive(Debug, Clone, Serialize)]
pub struct RecordRead {
    /// `credits`, `insight`, `earth_tech`, or an axis for its investment.
    pub name: String,
    pub value: Fx,
    pub timeline: u32,
    pub waves: u32,
    pub bonus: Fx,
}

#[derive(Debug, Clone, Serialize)]
pub struct Career {
    pub seed: u64,
    pub agent: String,
    pub falls: Vec<Fall>,
    /// The tick and timeline the calendar first read 2140 (the forum's year), if it did.
    pub year_2140: Option<(u64, u32)>,
    pub ticks: u64,
    pub wall_s: f64,
    /// 282: the achievement entries earned, in order.
    pub achievements: Vec<Earned>,
    /// 282: each entry's best standing in each timeline (0: Act 1), for calibration.
    pub bests: Vec<(String, u32, Fx)>,
    /// `--lean` (429): the ship-funding, achievement, Earth Tech, market, science and projects-paid parts of this
    /// record were not read and hold their empty values. Written only when true.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub lean: bool,
    /// (575) How much it used of each tool its tier knows ([`tools`]); empty for a player that is no tier.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub tools: Vec<ToolUse>,
    /// (513) Where it stopped, when it fell short of the timelines asked for.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub stopped: Option<Stopped>,
}

/// Where a career that fell short of the timelines asked for stopped (513): out of ticks in
/// timeline `timeline` (0: Act 1), on career day `day`, its main quest `quest`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, serde::Deserialize)]
pub struct Stopped {
    pub timeline: u32,
    pub run: u32,
    pub day: u64,
    pub quest: Option<String>,
    /// Timelines it finished, of those asked for.
    pub ended: u32,
    pub want: u32,
}

impl Stopped {
    /// Where the session stands now, `ended` of `want` timelines finished.
    pub fn at(s: &Session, ended: usize, want: u32) -> Stopped {
        let g = &s.state;
        Stopped {
            timeline: g.saga.timeline.as_ref().map_or(0, |t| t.number),
            run: g.career.retirements + 1,
            day: g.tick,
            quest: hh_core::modules::events::active_quest(g).map(|q| q.id.clone()),
            ended: ended as u32,
            want,
        }
    }

    pub fn line(&self) -> String {
        let place = if self.timeline == 0 { "Act 1".to_string() } else { format!("timeline {}", self.timeline) };
        format!(
            "{} of {} timelines, stopped in {place}, run {}, career day {}, at quest {}",
            self.ended,
            self.want,
            self.run,
            self.day,
            self.quest.as_deref().unwrap_or("none")
        )
    }
}

struct Falls {
    want: u32,
    /// Stop at the first won timeline (294's `handsfree`).
    stop_won: bool,
    falls: Vec<Fall>,
    from_year: i64,
    started_tick: u64,
    /// The career's retirements when this timeline started (timeline 1: at the reveal).
    retirements: u32,
    year_2140: Option<(u64, u32)>,
    cortex: CortexRead,
    /// Earth Tech at the last tick up to the arrival's day, and any intervention.
    earth_tech: EarthTechRead,
    /// The last day read (447): its timeline, calendar day and [`focus_gain`].
    focus_day: Option<(u32, u64, TrackPoints)>,
    /// The last tick's end: timelines ended, retirements, the Cortex setup and Insight (a
    /// voluntary retirement is an action between ticks, so it shows at the next tick's start).
    last: Snapshot,
    /// `--earth-tech`: the funnel's percent, the Proving Grounds kept and the tracks ticked.
    send: Option<Send>,
    /// This timeline's completions so far ([`Fall::done`]), and whether each of
    /// [`TRACKED_PROJECTS`] stands.
    done: Vec<(String, i64)>,
    /// This timeline's launches at each completion so far ([`Fall::launches`]).
    launches: Vec<(String, i64)>,
    /// The most Ships-group completions seen this timeline ([`Fall::ships_built`]).
    ships_built: u32,
    /// [`REPEATED`]'s completions at the last look.
    copies: [u32; REPEATED.len()],
    built: [bool; TRACKED_PROJECTS.len()],
    /// The career's completed quests at the last look.
    quests: std::collections::BTreeSet<String>,
    /// The last tick ended a timeline.
    just_fell: bool,
    /// Resumed from a saved state (`--from`, 366): the first tick's new quests are the last
    /// timeline's, dropped.
    resumed: bool,
    /// This timeline's purchases so far ([`Fall::spent`]), and each building's copies owned
    /// and next copy's price (credits alone, and [`priced`]) at the look's start.
    spent: BTreeMap<String, Spent>,
    priced: BTreeMap<String, (u32, Fx, Fx)>,
    /// 282: the achievements read; `None` for a watch whose report never shows it
    /// ([`Chronicle`]: a per-tick read of every entry's standing, 305).
    achievements: Option<AchievementRead>,
    /// 307's reads ([`player_fleet`]).
    reads: player_fleet::Reads,
    /// 659's ([`Fall::objective`] to [`Fall::warned`]).
    plan: (String, String, Option<i64>, Fx),
    /// 310's read ([`market`]).
    market: market::Tracker,
    /// 498's read ([`science`]).
    science: science::Tracker,
    /// 317: this timeline's program entries summed over its ticks, and its ticks
    /// ([`Fall::program_len`]).
    programs: (u64, u64),
    /// 340's read ([`ShipFunding`]).
    ship_funding: ShipFunding,
    projects_paid: BTreeMap<String, BTreeMap<String, Fx>>,
    projects_excess: BTreeMap<String, BTreeMap<String, Fx>>,
    /// `--lean` (429): the ship-funding, achievement, Earth Tech, market, science and projects-paid reads are not
    /// taken (their parts of each [`Fall`] and of the [`Career`] stay empty). Play is the
    /// same: no read acts, and `--earth-tech`'s sending still does.
    lean: bool,
}

/// The program entries in a run's tabs, notes and (524) `var` lines not counted (317's length).
pub fn program_entries(g: &hh_core::GameState) -> u64 {
    use hh_core::state::Op;
    let steps = g.run.programs.iter().flat_map(|p| &p.entries);
    steps.filter(|e| !matches!(e.op, Op::Note { .. } | Op::Var { .. })).count() as u64
}

/// One building's purchases over a timeline (277's balance read): copies bought, the
/// credits they cost, and their whole cost at buy prices ([`priced`]). Copies bought at one
/// look are priced along the price growth between the look's first price and the next
/// copy's after it.
#[derive(Debug, Clone, Default, Serialize)]
pub struct Spent {
    pub copies: u32,
    pub credits: Fx,
    pub worth: Fx,
}

/// The price of `k` copies from `first` (the first copy's) to `next` (the copy after them).
fn copies_cost(first: Fx, next: Fx, k: u32) -> Fx {
    if k == 1 || first <= Fx::ZERO {
        return first.mul_int(i64::from(k));
    }
    // s is the price growth per copy, so s^k is next/first by construction: no power taken.
    // The root goes through hh-core's libm wrapper (native = wasm: farmed records match).
    let ratio = next.to_f64() / first.to_f64();
    let s = hh_core::math::root_f64(ratio, k);
    let sum = if (s - 1.0).abs() < 1e-9 { f64::from(k) } else { (ratio - 1.0) / (s - 1.0) };
    Fx::from_f64(first.to_f64() * sum)
}

/// The `--earth-tech` knob's setting (player strategy): the funnel's percent, the Proving
/// Grounds kept and the tracks ticked (none: what it sends spreads over every open track).
#[derive(Debug, Clone, PartialEq)]
pub struct Send {
    pub percent: u32,
    pub pg: u32,
    pub ticks: Vec<String>,
}

impl Falls {
    /// Counts a retirement since `before` (same timeline) that held a setup: kept (every
    /// rank still held, picks and theorems too, and no Insight lost: points the player
    /// spent in the same look may add to it) or lost.
    fn retired(&mut self, before: &Snapshot, g: &hh_core::GameState) {
        let (ended, retirements, setup, insight) = before;
        if g.saga.ended == *ended && g.career.retirements > *retirements && !setup.is_empty() {
            let now = &g.career.cortex;
            let ranks = setup.ranks.iter().all(|(id, k)| now.ranks.get(id).is_some_and(|n| n >= k));
            let picks = setup.picks.iter().all(|(id, p)| now.picks.get(id) == Some(p));
            if ranks
                && picks
                && setup.theorems.is_subset(&now.theorems)
                && g.amount(hh_core::modules::cortex::INSIGHT) >= *insight
            {
                self.cortex.retirements_kept += 1;
            } else {
                self.cortex.retirements_lost += 1;
            }
        }
    }
}

/// The `--earth-tech` knob (player strategy, 246): while Earth Tech runs, the funnel at
/// `percent`, up to `pg` Proving Grounds (its Charter first, land as needed) and, 255, the
/// `ticks` tracks ticked once open. Branch picks are the player's own (258).
fn send_earth_tech(s: &mut Session, send: &Send) {
    use hh_core::Action;
    let (percent, pg) = (send.percent, send.pg);
    if !hh_core::modules::earth_tech::active(&s.state) {
        return;
    }
    for t in &send.ticks {
        if !s.state.saga.earth_tech.ticked.contains(t) {
            // A locked track is refused; ticked once it opens.
            let _ = s.apply(&Action::SetEarthTechTrack { track: t.clone(), on: true });
        }
    }
    // (The player picks "Pick one" branches itself: the generalist by its table, 272, others
    // by `agents::pick_branches`, 258.)
    if s.state.saga.earth_tech.funnel != percent {
        // A percent off the funnel's step is refused at parse time (248).
        s.apply(&Action::SetEarthTechFunnel { percent }).expect("a percent in the funnel's steps");
    }
    let _ = s.apply(&Action::Research { research: "proving_grounds_charter".into() });
    // Short of land, it buys all the land one needs at once (248: one land a tick lost the race
    // with the player's own building, so the Proving Grounds rarely came).
    if s.state.run.buildings.get("proving_grounds").map_or(0, |h| h.owned) < pg
        && s.apply(&Action::Buy { building: "proving_grounds".into() }).is_err()
    {
        let need = hh_core::content::content().building("proving_grounds").map_or(0, |b| b.land as i64);
        while s.state.amount("land") < Fx::from_int(need) && s.apply(&Action::BuyLand).is_ok() {}
        let _ = s.apply(&Action::Buy { building: "proving_grounds".into() });
    }
}

/// What [`Falls::retired`] compares across a tick: falls, retirements, the Cortex setup and
/// Insight.
type Snapshot = (u32, u32, hh_core::state::CortexSetup, Fx);

/// Brings `s` up to `g` (the setup copied only when it changed: 305, every tick).
fn snapshot_into(s: &mut Snapshot, g: &hh_core::GameState) {
    s.0 = g.saga.ended;
    s.1 = g.career.retirements;
    if s.2 != g.career.cortex {
        s.2 = g.career.cortex.clone();
    }
    s.3 = g.amount(hh_core::modules::cortex::INSIGHT);
}

impl Watch for Falls {
    fn before(&mut self, p: &mut agents::Player) {
        let v = p.view();
        self.priced = v
            .buildings
            .iter()
            .map(|b| (b.id.to_string(), (b.owned, agents::credits_price(b), priced(&b.cost))))
            .collect();
    }

    fn acted(&mut self, p: &mut agents::Player, agent: &dyn agents::Agent) {
        self.reads.weighed(&p.session().state, agent.weighed());
        if let Some((objective, ideology)) = agent.objective() {
            (self.plan.0, self.plan.1) = (objective.into(), ideology.into());
        }
        if !self.lean {
            self.ship_funding.looked(&p.session().rules, &p.session().state, &agent.note());
        }
        // A view's `owned` is the state's: with no copy bought, no view to build (305).
        let g = p.state();
        if !self.priced.iter().any(|(id, &(had, _, _))| g.owned(id) > had) {
            return;
        }
        // The true view, whatever the player kept (`one_view`).
        let v = p.watch_view();
        for b in &v.buildings {
            let Some(&(had, credits, whole)) = self.priced.get(b.id) else { continue };
            if b.owned <= had {
                continue;
            }
            let k = b.owned - had;
            let e = self.spent.entry(b.id.to_string()).or_default();
            e.copies += k;
            e.credits += copies_cost(credits, agents::credits_price(b), k);
            e.worth += copies_cost(whole, priced(&b.cost), k);
        }
    }

    fn tick(&mut self, s: &mut Session) -> Result<(), String> {
        let ended = s.state.saga.ended;
        let retirements = s.state.career.retirements;
        let had = s.state.saga.timeline.is_some();
        // The last tick's end, then (the agent may have acted since) this tick's start.
        let mut before = std::mem::take(&mut self.last);
        self.retired(&before, &s.state);
        snapshot_into(&mut before, &s.state);
        self.reads.start(&s.state);
        // Read up to the arrival's day (the waves after it fight on for a while).
        if let Some((day, arrival)) = s.state.saga.timeline.as_ref().map(|t| (t.day, t.arrival)).filter(|(d, a)| d <= a)
        {
            // The arrival's own day starts after wave 1 is fought: the fleet read stops the day before (600).
            if day < arrival {
                self.reads.before_arrival(&s.rules, &s.state);
            }
            if !self.lean {
                earth_tech_read_into(&s.rules, &s.state, &mut self.earth_tech.tracks);
                self.earth_tech.intervened |= intervening(&s.state);
                for t in &s.state.saga.earth_tech.ticked {
                    match self.earth_tech.ticked.get_mut(t) {
                        Some(days) => *days += 1,
                        None => {
                            self.earth_tech.ticked.insert(t.clone(), 1);
                        }
                    }
                }
                self.earth_tech.made = s.state.saga.timeline.as_ref().map_or(Fx::ZERO, |t| t.earth_tech_made);
                self.earth_tech.control = hh_core::modules::earth_tech::focus_share(&s.rules, &s.state);
                self.earth_tech.control_peak = self.earth_tech.control_peak.max(self.earth_tech.control);
                let pg = s.state.run.buildings.get("proving_grounds").map_or(0, |h| h.owned);
                self.earth_tech.proving_grounds_peak = self.earth_tech.proving_grounds_peak.max(pg);
                let now = s.state.saga.timeline.as_ref().map_or((0, 0), |t| (t.number, t.day));
                if let Some((_, day, gains)) = self.focus_day.take().filter(|x| x.0 == now.0) {
                    let days = now.1.saturating_sub(day) as i64;
                    for (t, f) in gains {
                        let e = self.earth_tech.focused.entry(t.to_string()).or_default();
                        *e = e.saturating_add(f.mul_int(days));
                    }
                }
                self.focus_day = Some((now.0, now.1, focus_gain(&s.rules, &s.state)));
            }
            if let Some(send) = &self.send {
                send_earth_tech(s, send);
            }
        }
        if self.lean {
            s.advance(1);
        } else {
            // (The book as the day began: a timeline's end clears it. What the last day itself paid is left out.)
            if s.state.saga.timeline.is_some() {
                self.projects_paid = projects_paid(&s.rules, &s.state);
                for (p, takes) in &s.state.run.project_excess {
                    let sums = self.projects_excess.entry(p.clone()).or_default();
                    for (res, n) in takes {
                        *sums.entry(res.clone()).or_default() += *n;
                    }
                }
            }
            let ships_before = ShipFunding::before(&s.rules, &s.state);
            let (credits0, rate0) = (s.state.amount("credits"), ShipFunding::rate_set(&s.state));
            s.advance(1);
            self.ship_funding.after(ships_before, credits0, rate0, &s.rules, &s.state);
        }
        self.retired(&before, &s.state);
        snapshot_into(&mut before, &s.state);
        self.last = before;
        let r = &s.rules;
        let g = &s.state;
        // A timeline's day (timeline 1 from the reveal).
        if !self.lean {
            let counted = g.saga.timeline.is_some();
            self.market.day(g, counted);
            self.science.day(r, g, counted);
        }
        if let Some(t) = g.saga.timeline.as_ref() {
            if self.plan.2.is_none() && hh_core::modules::scouts::alert_full(r, g) {
                self.plan.2 = hh_core::modules::timeline::year(r, g);
            }
            if let Some(n) = t.swarm.concern_from.get(hh_core::modules::scouts::WARN_KEY) {
                self.plan.3 = *n;
            }
            self.programs.0 += program_entries(g);
            self.programs.1 += 1;
        }
        let cx = &mut self.cortex;
        cx.peak_spent = cx.peak_spent.max(hh_core::modules::cortex::spent(&g.career.cortex));
        if let Some(y) = hh_core::modules::timeline::year(r, g) {
            self.ships_built = self.ships_built.max(hh_core::modules::projects::ships_built(g));
            if std::mem::take(&mut self.resumed) {
                self.quests = g.career.completed_quests.clone();
            }
            if g.career.completed_quests.len() != self.quests.len() {
                let new: Vec<String> = g.career.completed_quests.difference(&self.quests).cloned().collect();
                // The quest a win completes lands on the tick the timeline ends (609), with the next
                // timeline begun; what else the end brings about (a fall's) lands on the next tick.
                // Both are the ended timeline's, at its end year.
                let over = g.saga.history.last().filter(|_| g.saga.ended > ended);
                match self.falls.last_mut().filter(|_| self.just_fell) {
                    Some(f) => f.done.extend(new.into_iter().map(|q| (q, f.end.year))),
                    None => {
                        let (at, l) = match over {
                            Some(e) => (e.year, e.launches.floor_int()),
                            None => (y, g.saga.timeline.as_ref().map_or(0, |t| t.launches.floor_int())),
                        };
                        for q in new {
                            self.launches.push((q.clone(), l));
                            self.done.push((q, at));
                        }
                    }
                }
                self.quests = g.career.completed_quests.clone();
            }
            self.just_fell = false;
            for (i, id) in TRACKED_PROJECTS.iter().enumerate() {
                let built = hh_core::modules::projects::completed(g, id);
                if built && !self.built[i] {
                    self.done.push((format!("project:{id}"), y));
                }
                self.built[i] = built;
            }
            let copies = repeated(g);
            for (i, id) in REPEATED.iter().enumerate() {
                for _ in self.copies[i]..copies[i] {
                    self.done.push((format!("project:{id}"), y));
                }
            }
            self.copies = copies;
        }
        // Timeline 1 starts at the reveal (Act 2's year), not with Act 1.
        if !had && self.falls.is_empty() {
            if let Some(y) = hh_core::modules::timeline::year(r, g) {
                (self.from_year, self.started_tick, self.retirements) = (y, g.tick, g.career.retirements);
                self.spent.clear();
                self.market.clear();
                self.science.clear();
                self.programs = (0, 0);
                self.reads.clear(g);
            }
        }
        if let Some(a) = self.achievements.as_mut() {
            a.read(r, g);
        }
        if self.year_2140.is_none() {
            if let (Some(y), Some(t)) = (hh_core::modules::timeline::year(r, g), g.saga.timeline.as_ref()) {
                if y >= 2140 {
                    self.year_2140 = Some((g.tick, t.number));
                }
            }
        }
        if g.saga.ended > ended {
            let end = g.saga.history.last().cloned().expect("a fall is recorded");
            self.launches.push(("end".into(), end.launches.floor_int()));
            let v = r.view(g).saga;
            let battles = end
                .battles
                .iter()
                .map(|w| {
                    let sum = hh_core::view::battle_summary(r, w);
                    BattleSummary {
                        outcome: w.outcome.clone(),
                        wave: w.wave,
                        year: hh_core::modules::timeline::year_of(r, w.day),
                        ships_start: w.start.ships.len() as u32,
                        ships_left: w.ships_left,
                        ticks: w.ticks,
                        fingerprint: w.fingerprint.clone(),
                        ratio: sum.ratio,
                        strength: sum.earth.strength,
                    }
                })
                .collect();
            self.reads.met(end.fleet_strength, end.fleet.len() as u32);
            let (fleet, runs_land, atlas, short_days) = self.reads.take(g);
            let rec = hh_core::modules::timeline::records(r, g);
            let ranks = hh_core::content::AXES
                .iter()
                .map(|&a| {
                    let v = rec.invested.get(a).map_or(Fx::ZERO, |x| x.value);
                    (a.to_string(), hh_core::modules::timeline::record_rank_for(r, v))
                })
                .collect();
            let read = |name: &str, x: &hh_core::modules::timeline::Record| RecordRead {
                name: name.to_string(),
                value: x.value,
                timeline: x.timeline,
                waves: x.waves,
                bonus: x.bonus,
            };
            let mut records = vec![read("credits", &rec.credits)];
            records.extend(rec.invested.iter().map(|(a, x)| read(a, x)));
            records.push(read("insight", &rec.insight));
            records.push(read("earth_tech", &rec.earth_tech));
            let (objective, ideology, alert_full, warned) = std::mem::take(&mut self.plan);
            self.falls.push(Fall {
                objective,
                ideology,
                alert_full,
                warned,
                end,
                from_year: self.from_year,
                start_year: v.start_year,
                days_per_year: v.days_per_year,
                runs: retirements - self.retirements + 1,
                ticks: g.tick - self.started_tick,
                battles,
                credit_mult: hh_core::modules::timeline::credit_mult(r, g),
                ranks,
                records,
                cortex: CortexRead {
                    wiped: g.career.cortex.is_empty(),
                    start_insight: g.amount(hh_core::modules::cortex::INSIGHT),
                    carry_due: hh_core::modules::cortex::carry_due(r, g),
                    ..std::mem::take(&mut self.cortex)
                },
                earth_tech: std::mem::take(&mut self.earth_tech),
                done: std::mem::take(&mut self.done),
                launches: std::mem::take(&mut self.launches),
                ships_built: std::mem::take(&mut self.ships_built),
                spent: std::mem::take(&mut self.spent),
                fleet,
                runs_land,
                short_days,
                atlas,
                market: self.market.take(),
                science: self.science.take(),
                program_len: {
                    let (sum, ticks) = std::mem::take(&mut self.programs);
                    Fx::from_int(sum as i64).mul_ratio(1, ticks.max(1) as i64)
                },
                ship_funding: std::mem::take(&mut self.ship_funding),
                projects_paid: std::mem::take(&mut self.projects_paid),
                projects_excess: std::mem::take(&mut self.projects_excess),
            });
            self.just_fell = true;
            self.from_year = v.year.unwrap_or(v.start_year);
            self.started_tick = g.tick;
            self.retirements = 0;
        }
        Ok(())
    }
    fn done(&self, s: &Session) -> bool {
        s.state.saga.ended >= self.want || (self.stop_won && self.falls.last().is_some_and(|f| f.end.outcome == "won"))
    }
}

/// The timelines' watch for another command (294's `handsfree`): it reads each ended
/// timeline as `hh-sim timelines` does, over `want` timelines, stopping at the first won one
/// when `stop_won`.
pub struct Chronicle(Falls);

impl Chronicle {
    pub fn new(s: &Session, want: u32, stop_won: bool) -> Self {
        let mut f = falls(s, want, None);
        f.stop_won = stop_won;
        // Its caller reports the falls alone, never the achievements read (533: a resumed one does).
        f.achievements = None;
        Chronicle(f)
    }

    /// (533) [`Chronicle::new`] for a saved state played on (`handsfree --from`): its first fall
    /// counts from the state, and each entry's best standing is read, by timeline.
    pub fn resumed(s: &Session, want: u32) -> Self {
        let mut f = resumed(s, falls(s, want, None));
        // The other reads aren't wanted here, and they are most of a tick.
        f.lean = true;
        Chronicle(f)
    }

    /// (533) Each entry's best standing by timeline (empty unless [`Chronicle::resumed`]).
    pub fn bests(&mut self) -> Vec<(String, u32, Fx)> {
        self.0.achievements.take().map(|a| a.into_parts().1).unwrap_or_default()
    }

    /// The timelines ended so far.
    pub fn falls(&self) -> &[Fall] {
        &self.0.falls
    }

    /// The timelines it plays at most.
    pub fn want(&self) -> u32 {
        self.0.want
    }
}

impl Watch for Chronicle {
    fn before(&mut self, p: &mut agents::Player) {
        self.0.before(p)
    }
    fn acted(&mut self, p: &mut agents::Player, agent: &dyn agents::Agent) {
        self.0.acted(p, agent)
    }
    fn tick(&mut self, s: &mut Session) -> Result<(), String> {
        self.0.tick(s)
    }
    fn done(&self, s: &Session) -> bool {
        self.0.done(s)
    }
}

/// [`Falls`] for a resumed state (`--from`, 366): the first fall counts from the state's
/// year, tick and retirements, and the quests and tracked projects it already holds are not
/// its own.
fn resumed(s: &Session, mut w: Falls) -> Falls {
    let g = &s.state;
    if let Some(y) = hh_core::modules::timeline::year(&s.rules, g) {
        w.from_year = y;
    }
    (w.started_tick, w.retirements) = (g.tick, g.career.retirements);
    w.quests = g.career.completed_quests.clone();
    for (i, id) in TRACKED_PROJECTS.iter().enumerate() {
        w.built[i] = hh_core::modules::projects::completed(g, id);
    }
    w.copies = repeated(g);
    // The Insight the state holds was not gained in the resumed timeline.
    w.reads.clear(g);
    // Quests a fall completes land on the tick after it (`Falls::tick`), and a state is saved
    // on the falling tick: those are the last timeline's, not the resumed one's.
    w.resumed = true;
    w
}

fn falls(s: &Session, want: u32, send: Option<Send>) -> Falls {
    Falls {
        want,
        stop_won: false,
        falls: Vec::new(),
        from_year: s.rules.view(&s.state).saga.start_year,
        started_tick: 0,
        retirements: 0,
        year_2140: None,
        cortex: CortexRead::default(),
        earth_tech: EarthTechRead::default(),
        focus_day: None,
        last: (0, 0, Default::default(), Fx::ZERO),
        send,
        done: Vec::new(),
        launches: Vec::new(),
        ships_built: 0,
        copies: [0; REPEATED.len()],
        built: [false; TRACKED_PROJECTS.len()],
        quests: Default::default(),
        just_fell: false,
        resumed: false,
        spent: BTreeMap::new(),
        priced: BTreeMap::new(),
        achievements: Some(AchievementRead::default()),
        reads: Default::default(),
        plan: Default::default(),
        market: Default::default(),
        science: Default::default(),
        programs: (0, 0),
        ship_funding: ShipFunding::default(),
        projects_paid: BTreeMap::new(),
        projects_excess: BTreeMap::new(),
        lean: false,
    }
}

/// Plays one career through `want` timelines.
pub fn career(config: &hh_core::Config, seed: u64, spec: &str, want: u32, max_ticks: u64) -> Result<Career, String> {
    career_from(config, seed, spec, want, max_ticks, None, &Frozen::default())
}

/// A frozen state to play from and to (366's boredom-tools read): `from`, a state file
/// (`GameState::to_json`) played on in place of a new game, its `want` timelines counted
/// from the ones it has ended; `save`, the state written there once the career stops. In
/// either path `{seed}` stands for the career's seed (375: one saved state a seed, so a
/// `--from` read farms, its states under `experiments/results/<item>/farm/`).
#[derive(Clone, Default)]
pub struct Frozen {
    pub from: Option<String>,
    pub save: Option<String>,
    /// `--row` (537): an Earth Tech row given at the saved state's first tick by the cheat, as `late-row` does,
    /// for what a late row's project returns once reached.
    pub row: Option<String>,
    /// `--config` given beside `--from` (375): the state plays on under the read's config in
    /// place of the one it was saved with. Without it, the state's own config.
    pub config_given: bool,
    /// `--lean` (429): the watch without its ship-funding, achievement, Earth Tech, market, science and projects-paid
    /// reads: the same career, those parts of its record left empty.
    pub lean: bool,
    /// `--stop-won` (545): the career ends with its first won timeline.
    pub stop_won: bool,
}

/// `path` with `{seed}` as `seed`.
fn seeded(path: &str, seed: u64) -> String {
    path.replace("{seed}", &seed.to_string())
}

/// The session a career plays: a new game, or the `--from` state (read through the farm's
/// tree when one is set, `files.rs`) under its own config or, with `--config`, the read's.
/// Its timelines to play counted from the career's start.
pub(crate) fn start(config: &hh_core::Config, seed: u64, want: u32, frozen: &Frozen) -> Result<(Session, u32), String> {
    let Some(f) = &frozen.from else { return Ok((Session::new(config, seed, None)?, want)) };
    let f = seeded(f, seed);
    let json = crate::files::read(&f).map_err(|e| format!("--from {e}"))?;
    let mut state = hh_core::GameState::from_json(&json).map_err(|e| format!("--from {f}: {e}"))?;
    if frozen.config_given {
        state.config = std::sync::Arc::new(config.clone());
    }
    let ended = state.saga.ended;
    Ok((Session::resume(state).map_err(|e| format!("--from {f}: {e}"))?, ended + want))
}

/// [`career`], the player also sending Earth Tech (`send`, `--earth-tech`), from a frozen
/// state and saving one ([`Frozen`]), under the lean watch when it says so.
pub fn career_from(
    config: &hh_core::Config,
    seed: u64,
    spec: &str,
    want: u32,
    max_ticks: u64,
    send: Option<Send>,
    frozen: &Frozen,
) -> Result<Career, String> {
    #[cfg(not(target_arch = "wasm32"))]
    let start_time = std::time::Instant::now();
    let asked = want;
    let (mut s, want) = start(config, seed, want, frozen)?;
    let mut agent = agents::build(spec, seed)?;
    let mut w = falls(&s, want, send);
    w.stop_won = frozen.stop_won;
    if frozen.lean {
        (w.lean, w.achievements) = (true, None);
    }
    if let Some(row) = &frozen.row {
        s.apply(&hh_core::Action::Cheat { cheat: hh_core::action::Cheat::EarthTechRow { upgrade: row.clone() } })?;
    }
    if frozen.from.is_some() {
        w = resumed(&s, w);
    }
    drive(&mut s, agent.as_mut(), max_ticks, &mut w)?;
    let stopped = (!w.done(&s)).then(|| Stopped::at(&s, w.falls.len(), asked));
    if let Some(f) = &frozen.save {
        let f = &seeded(f, seed);
        let dir = std::path::Path::new(f).parent().filter(|d| !d.as_os_str().is_empty());
        dir.map_or(Ok(()), std::fs::create_dir_all)
            .and_then(|()| std::fs::write(f, s.state.to_json()))
            .map_err(|e| format!("--save {f}: {e}"))?;
    }
    #[cfg(not(target_arch = "wasm32"))]
    let wall_s = start_time.elapsed().as_secs_f64();
    #[cfg(target_arch = "wasm32")]
    let wall_s = 0.0;
    // None under `--lean`: no achievement read was taken.
    let (achievements, bests) = w.achievements.map(AchievementRead::into_parts).unwrap_or_default();
    Ok(Career {
        seed,
        agent: spec.into(),
        falls: w.falls,
        year_2140: w.year_2140,
        ticks: s.state.tick,
        wall_s,
        achievements,
        bests,
        lean: frozen.lean,
        tools: Vec::new(),
        stopped,
    })
}

/// A `timelines` read: its options, parsed and checked (the seed is `run`'s; the farm
/// plays a range of them, `farm.rs`).
pub struct Read {
    pub seed: u64,
    pub want: u32,
    pub max_ticks: u64,
    pub player: String,
    /// The player when it is a tier, whose tools the read watches (575); none under `--spec`.
    pub tier: Option<&'static str>,
    pub config: hh_core::Config,
    pub spec: String,
    pub json: bool,
    pub send: Option<Send>,
    /// `--from` / `--save` (366) and `--lean` (429).
    pub frozen: Frozen,
}

impl Read {
    /// One seed's career. A bad spec (an unknown knob) is bad input, found before it plays.
    pub fn play(&self, seed: u64) -> Result<Career, Fail> {
        agents::build(&self.spec, seed).map_err(Fail::Usage)?;
        let mut c =
            career_from(&self.config, seed, &self.spec, self.want, self.max_ticks, self.send.clone(), &self.frozen)
                .map_err(Fail::Check)?;
        c.tools = tools::uses(self, &c.falls);
        Ok(c)
    }
}

pub fn run(args: &[String]) -> Result<String, Fail> {
    let Some(r) = parse(args)? else { return Ok(USAGE.into()) };
    let c = r.play(r.seed)?;
    let unused = warnings([c.tools.as_slice()]);
    if r.json {
        // Beside the JSON, never in it.
        eprint!("{unused}");
        return Ok(serde_json::to_string_pretty(&c).expect("serializes"));
    }
    Ok(text(&r, &c, true) + &unused)
}

/// `timelines`' options; `None` for `help`.
pub fn parse(args: &[String]) -> Result<Option<Read>, Fail> {
    let (mut seed, mut want, mut max_ticks) = (1u64, 3u32, 2_000_000u64);
    let (mut player, mut ideology) = ("skilled".to_string(), "none".to_string());
    let (mut config, mut json) = (BASELINE.to_string(), false);
    let (mut send, mut knobs, mut plan) = (None, None, None);
    let mut sets: Vec<String> = Vec::new();
    let mut spec_given: Option<String> = None;
    let mut frozen = Frozen::default();
    let mut it = args.iter();
    while let Some(a) = it.next() {
        let mut val = || it.next().cloned().ok_or_else(|| Fail::Usage(format!("{a} needs a value")));
        let num = |v: String| crate::number(a, &v);
        match a.as_str() {
            "--seed" => seed = num(val()?)?,
            "--timelines" => want = num(val()?)? as u32,
            "--max-ticks" => max_ticks = num(val()?)?,
            "--player" => player = val()?,
            // 282: any agents spec (`handsoff`, the fixed program estimate), in place of
            // --player and --ideology.
            "--spec" => spec_given = Some(val()?),
            "--ideology" => ideology = val()?,
            "--config" => {
                config = val()?;
                frozen.config_given = true;
            }
            "--json" => json = true,
            "--lean" => frozen.lean = true,
            "--stop-won" => frozen.stop_won = true,
            "--knobs" => knobs = Some(val()?),
            // 659: an objective a timeline, `credits,insight,fleet`; the last holds.
            "--plan" => plan = Some(crate::agents::generalist::objective::plan_of(&val()?).map_err(Fail::Usage)?),
            "--set" => sets.push(val()?),
            "--from" => frozen.from = Some(val()?),
            "--save" => frozen.save = Some(val()?),
            "--row" => frozen.row = Some(val()?),
            "--earth-tech" => {
                let v = val()?;
                let bad = || Fail::Usage(format!("--earth-tech: PERCENT,PG, not {v}"));
                let mut parts = v.split(',');
                let (Some(p), Some(n)) = (parts.next(), parts.next()) else { return Err(bad()) };
                let ticks = parts.next().map_or(Vec::new(), |t| t.split('+').map(str::to_string).collect());
                if parts.next().is_some()
                    || ticks.iter().any(|t| hh_core::content::content().earth_tech_tracks.iter().all(|x| &x.id != t))
                {
                    return Err(bad());
                }
                send = Some(Send { percent: p.parse().map_err(|_| bad())?, pg: n.parse().map_err(|_| bad())?, ticks });
            }
            "help" | "--help" => return Ok(None),
            s => return usage(format!("timelines: unknown argument {s}")),
        }
    }
    let mut config = load_config(&config)?;
    if !sets.is_empty() {
        // 394: a config arm. A `--from` state then plays on under this config, not its own.
        config = crate::experiment::apply_set(&config, &sets).map_err(Fail::Usage)?;
        frozen.config_given = true;
    }
    if let Some(p) = send.as_ref().map(|s| s.percent) {
        // The funnel moves in its steps: 25 with steps of 10 would be refused and read as 0%.
        let step = config.module("earth_tech").map_or(1, |m| m.int("funnel_step").max(1)) as u32;
        if p > 100 || p % step != 0 {
            return usage(format!("--earth-tech: PERCENT must be a multiple of {step}, 0 to 100, not {p}"));
        }
    }
    let tier = tools::TIERS.into_iter().find(|t| *t == player && spec_given.is_none());
    let mut spec = match spec_given {
        Some(s) => s,
        None => live::spec(&player, &ideology).map_err(Fail::Usage)?,
    };
    if send.is_some() && spec.starts_with("generalist") {
        // The sending player leaves the funnel and ticks to `--earth-tech` (`et=0`, 272: it sets
        // its own otherwise).
        crate::agents::add_knobs(&mut spec, "et=0");
    }
    if let Some(n) = plan {
        crate::agents::add_knobs(&mut spec, &format!("plan={n}"));
    }
    if let Some(k) = knobs {
        crate::agents::add_knobs(&mut spec, &k);
    }
    // The text report prints every read: under `--lean` it would show the skipped ones as zeros.
    if frozen.lean && !json {
        return Err(Fail::Usage("--lean needs --json: the text report would print the reads it skips as zeros".into()));
    }
    Ok(Some(Read { seed, want, max_ticks, player, tier, config, spec, json, send, frozen }))
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use super::*;
    use crate::files::{self, Tree};

    /// (429) `--lean` drops reads, never play: the same days under either watch, and the lean
    /// one's skipped reads left empty.
    #[test]
    fn the_lean_watch_plays_the_same_game() {
        let root = std::path::PathBuf::from("../..");
        let base =
            hh_core::Config::from_json(&std::fs::read_to_string(root.join("configs/baseline.json")).unwrap()).unwrap();
        let spec = live::spec("skilled", "none").unwrap();
        let play = |lean: bool| {
            let mut s = Session::new(&base, 7, None).unwrap();
            let mut agent = agents::build(&spec, 7).unwrap();
            let mut w = falls(&s, 1, None);
            if lean {
                (w.lean, w.achievements) = (true, None);
            }
            drive(&mut s, agent.as_mut(), 250, &mut w).unwrap();
            (s.state.fingerprint(), s.state.tick, w.spent.len(), w.ship_funding.line())
        };
        let (full, lean) = (play(false), play(true));
        assert_eq!((&full.0, full.1, full.2), (&lean.0, lean.1, lean.2), "play and the spending read are the same");
        assert_eq!(lean.3, ShipFunding::default().line(), "the lean watch takes no ship-funding read");
        let cfg = ["--config".to_string(), root.join("configs/baseline.json").to_string_lossy().into_owned()];
        let flag = |more: &[&str]| {
            let args: Vec<String> = cfg.iter().cloned().chain(more.iter().map(|a| a.to_string())).collect();
            parse(&args).map(|r| r.unwrap().frozen.lean).map_err(|_| ())
        };
        assert_eq!((flag(&["--json", "--lean"]), flag(&[])), (Ok(true), Ok(false)));
        assert!(flag(&["--lean"]).is_err(), "the text report prints every read: --lean is for --json");
    }

    /// (669) The quest a win completes is the won timeline's, at its end year: the next timeline has
    /// begun by the tick the watch sees it.
    #[test]
    fn a_wins_quest_is_recorded_in_the_won_timeline() {
        let mut s = Session::resume(crate::checkpoints::test_game("act2_start")).unwrap();
        s.state.saga.timeline.as_mut().unwrap().number = 2; // Timeline 1's wave 2 can't be beaten.
        for cheat in [hh_core::Cheat::Warships { count: 400 }, hh_core::Cheat::ToArrival] {
            s.apply(&hh_core::Action::Cheat { cheat }).unwrap();
        }
        let mut agent = agents::build(&live::spec("simple", "none").unwrap(), 7).unwrap();
        let mut w = falls(&s, 1, None);
        drive(&mut s, agent.as_mut(), 40_000, &mut w).unwrap();
        let f = &w.falls[0];
        let won = f.done.iter().find(|(q, _)| q == "qsilenced").expect("the battle was won");
        assert_eq!(won.1, f.end.year);
    }

    /// (375) `--from` reads its state through the farm's tree, `{seed}` naming one state a
    /// seed, and plays on under the state's config, or the read's when `--config` is given.
    #[test]
    fn from_reads_a_seeded_state_under_the_given_config() {
        let root = std::path::PathBuf::from("../..");
        let mut tree = Tree::from_disk(&root).unwrap();
        let base = hh_core::Config::from_json(&tree.0["configs/baseline.json"]).unwrap();
        let mut s = Session::new(&base, 7, None).unwrap();
        s.advance(5);
        tree.0.insert("experiments/results/t/farm/g7.json".into(), s.state.to_json());
        let alt = hh_core::Config { name: "alt".into(), ..base.clone() };
        files::with_tree(Some(Arc::new(tree)), || {
            let mut frozen =
                Frozen { from: Some("experiments/results/t/farm/g{seed}.json".into()), ..Frozen::default() };
            let (s, want) = start(&alt, 7, 2, &frozen).unwrap();
            assert_eq!((s.state.tick, s.rules.config.name.as_str(), want), (5, base.name.as_str(), 2));
            frozen.config_given = true;
            let (s, _) = start(&alt, 7, 2, &frozen).unwrap();
            assert_eq!(s.rules.config.name, "alt", "--config replaces the saved config");
            let missing = start(&alt, 8, 2, &frozen).err().unwrap_or_default();
            assert!(missing.contains("g8.json"), "seed 8 has no state: {missing}");
        });
    }
}
