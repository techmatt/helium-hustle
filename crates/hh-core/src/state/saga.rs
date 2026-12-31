//! The saga's state (split from `state.rs`): the calendar and timeline, the swarm, its
//! scouts and Earth's warships, the arrival's battle, Earth Tech, and the chronicle the
//! Timeline view reads.

use super::*;

/// Draft (042): the timelines above the career. A timeline ends when the swarm
/// arrives and the mind is sent back: a hard reset of the career
/// (`timeline::end_timeline`).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Saga {
    /// The current timeline; `None` until the reveal (no calendar).
    pub timeline: Option<Timeline>,
    /// Earth Tech's settings and what the mind remembers of it (earth_tech.md): a
    /// fall keeps them; the timeline's own Earth Tech is `Timeline::earth_tech`.
    pub earth_tech: EarthTechCareer,
    /// Timelines ended so far, and the swarm repelled (false victories).
    pub ended: u32,
    pub repelled: u32,
    /// The swarm learned entanglement (after the first false victory).
    pub entangled: bool,
    /// The vault's stock (Act 4), by resource.
    pub vault: BTreeMap<String, Fx>,
    /// Resources kept across a retirement inside a super timeline.
    pub carry: BTreeMap<String, Fx>,
    /// The ending was reached.
    pub victory: bool,
    /// Every finished timeline, oldest first (display: the Timeline view). Shared, copied
    /// only when changed (305: the view's day-on copy and an action's trial copy share it).
    pub history: Arc<Vec<TimelineEnd>>,
    /// The arrival waves beaten in any timeline (290: the wave achievements), never cleared.
    #[serde(default, skip_serializing_if = "BTreeSet::is_empty")]
    pub waves_beaten: BTreeSet<u32>,
    /// Each axis's highest rank in any timeline (283): never cleared, so an Ideologies
    /// milestone once reached stays revealed (the career's bests clear at a timeline's end).
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub ideology_record: BTreeMap<String, i64>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Timeline {
    /// 1-based.
    pub number: u32,
    /// The calendar day: days since the first day of `timeline.start_year`
    /// (every timeline starts at `act2_year`'s, timeline 1 at the discovery); each
    /// retirement's gap counts too.
    pub day: u64,
    /// The calendar day the swarm arrives.
    pub arrival: u64,
    /// Earth Tech made this timeline: what was sent (funnel, Proving Grounds), not the
    /// tracks' passive growth.
    pub earth_tech_made: Fx,
    /// A super timeline (Act 4): vault spent, resources and projects survive retirements.
    pub super_timeline: bool,
    /// This timeline's Earth Tech: kept through retirements, wiped by a fall.
    pub earth_tech: EarthTechProgress,
    /// This timeline's scouts, intel and Earth's warships (225): wiped by a fall.
    pub swarm: Swarm,
    /// The battle at its arrival (232, arrival.md): its waves so far.
    pub battle: ArrivalBattle,
    /// Credits earned this timeline, counted from its start (timeline 1's: the reveal, so
    /// Act 1's runs are not in it; 234).
    pub credits_earned: Fx,
    /// (550) Those credits before the credit record's own multiplier (`timeline::credit_mult`): the
    /// credit record's measure. Absent while 0.
    #[serde(default, skip_serializing_if = "is_default")]
    pub credits_base: Fx,
    /// (377) Insight paid to ATLAS this timeline, across its runs (Generous Neighbor).
    /// Absent while 0.
    #[serde(default, skip_serializing_if = "is_default")]
    pub atlas_paid: Fx,
    /// Positive investment in each ideology axis this timeline, from its start (Fund
    /// pushes; what funding another axis takes is ignored): the investment
    /// record's measure (timeline.md). Absent while empty.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub invested: BTreeMap<String, Fx>,
    /// What the Timeline view draws (243, display only).
    pub chronicle: Chronicle,
    /// Launches this timeline, the Mass Driver's among them, each weighted by how full it was (a full pad 1; 270:
    /// shipments build Earth's industry, `scouts::launch_factor`). Kept through retirements,
    /// wiped by a fall.
    pub launches: Fx,
    /// (363) Of `launches`, those made while the active quest's condition was
    /// `quest_launches` (Feed the Shipyards): what that condition counts. Kept through
    /// retirements, wiped by a fall. Absent while 0.
    #[serde(default, skip_serializing_if = "is_default")]
    pub quest_launches: Fx,
    /// A super timeline's `timeline`-scope project completions carried in from the timeline
    /// before (322: Ships-group ones; 330: every one): Full Roster and `projects_completed`
    /// (Conscience Vote) count only completions in this one. Absent while empty.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub projects_carried: BTreeMap<String, u32>,
    /// (532) Insight made this timeline, across its runs, less what ATLAS takes (Self-Taught, and the
    /// Insight record). Absent while 0.
    #[serde(default, skip_serializing_if = "is_default")]
    pub insight_made: Fx,
    /// (532) The Insight its first run started with, carried in from the record. Absent while 0.
    #[serde(default, skip_serializing_if = "is_default")]
    pub insight_start: Fx,
    /// (532) Its first run (`Career::run_number`; timeline 1's is Act 2's first): that run's first
    /// day is the one a hands-free timeline is set up on.
    #[serde(default)]
    pub first_run: u32,
    /// (532) What the player first did by hand after that day that a program line can do: the
    /// timeline is no longer hands-free (`achievements::timeline_hands_free`). Absent while it is.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub hand: Option<HandStep>,
}

/// A timeline's battle at the arrival (232, the `arrival` module): one tick battle a wave,
/// the calendar running between them.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ArrivalBattle {
    /// The swarm has arrived: its waves are due or fought.
    pub begun: bool,
    /// The calendar day the next wave comes (none before the arrival, and once it's over).
    pub next: Option<u64>,
    /// Each wave fought, in order: what it started with and how it went (the view replays
    /// each from its start).
    pub fights: Vec<WaveFight>,
    /// The waves beaten here for the first time in any timeline (290: its wave
    /// achievements), for the timeline's summary.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub firsts: Vec<u32>,
}

/// One arrival wave fought: a battle of that one wave, on calendar day `day`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct WaveFight {
    /// 1-based, of the battle config's waves.
    pub wave: u32,
    pub day: u64,
    /// Everything that decides it: the fleet (each ship's hull), both sides' strengths,
    /// the seed.
    pub start: crate::battle::BattleStart,
    /// `won` (wiped out, or the mothership destroyed), `lost` (Earth's fleet wiped out) or
    /// `unfinished` (undecided at the battle's tick limit: Earth falls all the same).
    pub outcome: String,
    pub ships_left: u32,
    /// How many times the wave came again before the fight ended (605: timeline 1's first wave,
    /// `BattleStart::endless`), for the battle summary.
    #[serde(default, skip_serializing_if = "is_default")]
    pub came_again: u32,
    /// Battle ticks it took, and its result's fingerprint (the view's replay must agree).
    pub ticks: u64,
    pub fingerprint: String,
    /// What built the fleet, as the fight began (278: the battle summary's production-side
    /// levers); none in a fight played outside a timeline (`hh-sim odds`).
    pub levers: Option<FightLevers>,
}

impl WaveFight {
    /// Earth beat this wave (its outcome `won`).
    pub fn won(&self) -> bool {
        self.outcome == "won"
    }
}

/// Earth's production-side levers on a fight's day (278,
/// docs/ui/battle-summary.md): each now and the most this timeline could still reach (`scouts::levers`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FightLevers {
    /// The alert level's fill (the shipyards run at this share of their output; at most 1).
    pub alert_fill: Fx,
    /// Shipyard output's level multiplier (`earth_production_mult`), and its most.
    pub shipyard: Fx,
    pub shipyard_most: Fx,
    /// Earth ship tech (`warship_strength_mult`), and its most.
    pub ship_tech: Fx,
    pub ship_tech_most: Fx,
    /// (528) The rest of what the battle summary says of the day, kept here since the day before
    /// can differ (a retirement's gap may run up to the arrival).
    pub day: FightDay,
}

/// What stood behind Earth's fleet as a wave began (528, docs/ui/battle-summary.md). Display only.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FightDay {
    /// The sources of ship tech and of shipyard output's multiplier, by display name.
    pub ship_tech_parts: Vec<(String, Fx)>,
    pub shipyard_parts: Vec<(String, Fx)>,
    /// Full shipyard output a year (`scouts::points_per_year`), and the alert level's points.
    pub points_per_year: Fx,
    pub concern: Fx,
    /// Ship points Earth's output made this timeline, and what a full alert level all along
    /// would have made (`Swarm::made`, `Swarm::made_full`).
    pub made: Fx,
    pub made_full: Fx,
    /// The fleet strength a ship point buys, before combat strength (`scouts::strength_per_point`).
    pub per_point: Fx,
    /// Credits held, and the credits of the cheapest ship the player could build (none open: none).
    pub credits: Fx,
    pub cheapest_ship: Option<Fx>,
    /// The Swarm Jammer was met before and doesn't stand; the Cortex is open and its talent on
    /// intel isn't held.
    pub jammer: bool,
    pub vigilance: bool,
}

/// A place round Earth in the battle field's units, Earth at the origin (241: scouts and
/// warships move between points, no named sites).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Point {
    pub x: Fx,
    pub y: Fx,
}

/// One timeline's swarm scouts, its intel and Earth's warships (225, scouts.md). Places
/// are points round Earth (241); days are calendar days.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Swarm {
    /// Rises with every scout alive each day; its rank strengthens the swarm against
    /// human ships.
    pub intel: Fx,
    /// Waves come so far, and the calendar day the next is due.
    pub waves: u32,
    pub next_wave: u64,
    /// Scouts come so far (the last one's number), and destroyed.
    pub arrived: u32,
    pub destroyed: u32,
    /// Scouts teleported away, before 608: read from an older save and dropped.
    #[serde(default, skip_serializing, deserialize_with = "crate::battle::dropped")]
    pub escaped: (),
    /// The scouts here now, in the order they came.
    pub scouts: Vec<Scout>,
    /// Scouts gone, in the order they went.
    pub gone: Vec<ScoutGone>,
    /// Earth concern (226): rises each day from the timeline's first, up to `concern_max`, never
    /// falls; its fill scales Earth's warship output.
    pub concern: Fx,
    /// `concern` by what built it (Matt, Dec 14; the Space view's alert hover): `start` (the
    /// bar's opening fill), `telescope`, `rank:<axis>`, `scouts` (each day's rise split over
    /// that day's terms by their share, its multipliers folded in) and `talents` (a talent's
    /// one-off add). Display only: no rule reads it.
    pub concern_from: BTreeMap<String, Fx>,
    /// Ship points made and not yet drawn by a ship under construction (250: the bank a new
    /// keel is laid from).
    pub points: Fx,
    /// (528) Ship points Earth's output made this timeline, and what it would have made with the
    /// alert level full all along: the battle summary's alert line. Display only.
    #[serde(default, skip_serializing_if = "is_default")]
    pub made: Fx,
    #[serde(default, skip_serializing_if = "is_default")]
    pub made_full: Fx,
    /// (526) The part of them retired runs' last credits gave; absent while none did.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sent: Option<SentPoints>,
    /// Ship points Earth's yards have spent on each type this timeline (542): each new ship is
    /// of the open type with the fewest (`battle::fleet::next_type`).
    pub spent: BTreeMap<String, Fx>,
    /// Ships under construction (250), oldest keel first.
    pub building: Vec<Keel>,
    /// Earth production (255, docs/rules/production.md): its ship points a year before level
    /// multipliers as set on calendar day `production_day` (the timeline's first).
    pub production: Fx,
    pub production_day: u64,
    /// Earth's warships, in the order they joined (the fleet is cumulative).
    pub ships: Vec<Warship>,
}

/// (526) The ship points retired runs' last credits gave this timeline: all of them, and
/// those still in `Swarm::points`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SentPoints {
    pub total: Fx,
    pub left: Fx,
}

/// A warship under construction (250, docs/rules/production.md): its type, the day its keel
/// was laid and the ship points it has drawn so far (it joins the fleet at its cost).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Keel {
    pub kind: String,
    pub laid: u64,
    pub done: Fx,
}

/// A scout here now. It is at point `at` from day `land` (on its way from `from` since
/// `depart` before that) and darts to a new point on day `leave`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Scout {
    pub number: u32,
    /// Its row in the battle config's enemies.
    pub kind: String,
    pub wave: u32,
    pub hull: Fx,
    pub max_hull: Fx,
    pub arrived: u64,
    pub from: Point,
    pub at: Point,
    pub depart: u64,
    pub land: u64,
    pub leave: u64,
}

/// A scout `destroyed` on calendar day `left` (in a timeline's record, also one still `here` at its end).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ScoutGone {
    pub number: u32,
    pub kind: String,
    pub wave: u32,
    pub arrived: u64,
    pub left: u64,
    pub outcome: String,
}

/// One of Earth's warships: on scout `target` from day `land` (on its way from `from` since
/// `depart` before that), wherever the scout is: `at` is its point, moved with it (596). With no
/// target, home at Earth (the origin) from `land`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Warship {
    /// Its row in the battle config's ships.
    pub kind: String,
    pub from: Point,
    pub at: Point,
    pub depart: u64,
    pub land: u64,
    pub target: Option<u32>,
    /// Hull left (232): full when built; an arrival wave takes from it and the calendar
    /// mends it (arrival.md). Kept before Earth ship tech (250): a battle multiplies it by
    /// the tech's strength, so a later upgrade lifts ships already built.
    pub hull: Fx,
    /// Built by the player's own project, not Earth's yards (542, the fleet mix's split).
    /// Display only.
    pub yours: bool,
}

/// One timeline's Earth Tech (earth_tech.md): each track's points (they never
/// decay), and the upgrades reached with the calendar day each was (a "Pick one"
/// branch when its points came, each part picked when it was).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct EarthTechProgress {
    pub tracks: BTreeMap<String, Fx>,
    pub reached: BTreeMap<String, u64>,
}

/// Earth Tech's settings and memory, kept through falls (earth_tech.md): the
/// funnel's percent of a day's unspent new science, the tracks ticked, each upgrade or part
/// first reached (the timeline's number).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct EarthTechCareer {
    pub funnel: u32,
    pub ticked: BTreeSet<String>,
    pub seen: BTreeMap<String, u32>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TimelineEnd {
    pub number: u32,
    /// The calendar day it ended on, and its year.
    pub days: u64,
    pub year: i64,
    /// Earth Tech made in it.
    pub earth_tech_made: Fx,
    /// `fell` (the swarm won), `won` (232: the arrival's last wave beaten, the mothership
    /// destroyed), `super` (spent the vault), `victory`.
    pub outcome: String,
    /// Credits earned in all its runs.
    pub credits_earned: Fx,
    /// (550) Those credits before the credit record's own multiplier (the record's measure).
    /// Absent while 0.
    #[serde(default, skip_serializing_if = "is_default")]
    pub credits_base: Fx,
    /// Positive investment in each ideology axis over it (the record's measure).
    pub invested: BTreeMap<String, Fx>,
    /// The arrival's waves fought (232; a fall's last one lost, the view replays it),
    /// Earth's warships as they met the arrival (in the order they joined; at the end if no
    /// wave was fought), the swarm's intel rank and the strength it gives against human
    /// ships (225).
    pub battles: Vec<WaveFight>,
    pub fleet: Vec<String>,
    /// That fleet's strength estimate (258, `scouts::fleet_strength`) as it met the
    /// arrival (at its end if no wave was fought), so timelines compare.
    pub fleet_strength: Fx,
    pub intel_rank: u32,
    pub swarm_strength: Fx,
    /// Its scouts, in the order they came: each gone one's outcome, `here` for those
    /// still here at its end.
    pub scouts: Vec<ScoutGone>,
    /// Insight made in it, none it started with (534: `Timeline::insight_made`; the Insight
    /// record's measure, cortex.md).
    pub insight: Fx,
    /// (532) What it started with ([`Timeline::insight_start`]). Absent while 0.
    #[serde(default, skip_serializing_if = "is_default")]
    pub insight_start: Fx,
    /// Its launches, weighted by how full each was (270, `Timeline::launches`).
    pub launches: Fx,
    /// Its runs, gaps, chart samples and milestones (243, display only).
    pub chronicle: Chronicle,
    /// The wave achievements it earned (290: waves beaten for the first time), display only.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub wave_achievements: Vec<u32>,
}

/// A moment on a timeline's run bar (243): a calendar day, or in timeline 1's Act 1 (no
/// calendar) a day of the career counted over its runs and gaps (`Chronicle::act1_days`).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct When {
    pub day: u64,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub act1: bool,
}

/// What the Timeline view draws of one timeline (243): display only, no rule reads it.
/// Kept through retirements; a timeline's end archives it in its `TimelineEnd`.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Chronicle {
    /// Timeline 1: Act 1's length in its own days (runs and gaps), set at the reveal.
    #[serde(default, skip_serializing_if = "is_default")]
    pub act1_days: u64,
    /// Every run, oldest first; the last is open (no `end`) while it plays. (These three are
    /// shared, copied only when changed: 305.)
    pub runs: Arc<Vec<RunMark>>,
    /// The chart's samples, oldest first: one a calendar year, and one at each retirement
    /// and each run's start (so a gap's ends show).
    pub samples: Arc<Vec<Sample>>,
    /// Milestones: an Earth Tech upgrade reached, a quest, a scout wave, a research, a
    /// project completed.
    pub pins: Arc<Vec<PinMark>>,
}

/// One run on the bar (243).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RunMark {
    /// The career's run number (from 1 in each timeline).
    pub run: u32,
    pub start: When,
    /// None while it plays.
    pub end: Option<When>,
    /// Its own days, credits earned, Helium-3 shipped and bests (filled when it ends).
    pub days: u64,
    pub credits: Fx,
    pub he3: Fx,
    pub shipments: u32,
    pub best_launch: Fx,
    pub peak_energy: Fx,
    pub buildings: u32,
    /// Why it ended: `retired`, `forced_retirement`, `act1_end` (288), or the timeline's
    /// outcome (`fell`, ...).
    pub ended: Option<String>,
}

/// One point of the Timeline view's chart (243): calendar day, Earth Tech (every track's
/// points summed), Earth's fleet strength estimate (281: `scouts::fleet_strength`, before
/// it the ships' costs summed), credits earned this
/// timeline, and each ideology axis's score (empty inside a gap: no run).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Sample {
    pub day: u64,
    pub earth_tech: Fx,
    pub fleet: Fx,
    pub credits: Fx,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub ideology: BTreeMap<String, Fx>,
}

/// A milestone pin (243): its log kind (`earth_tech`, `quest`, `scouts`, `research`,
/// `project`) and id, and when.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PinMark {
    pub at: When,
    pub kind: String,
    pub id: String,
}
