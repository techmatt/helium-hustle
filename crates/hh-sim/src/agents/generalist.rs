//! `generalist`: the default sim player (Matt, 2026-12-03; 221). A skilled idle-game
//! player who doesn't know this game: it does okay, not great, and keeps doing okay when
//! the rules move, with no search and nothing to regenerate. The rules it plays by, at
//! each look (one every 15 days since 433, `agents::LOOK_GAP`), in order (docs/generalist.md):
//!
//! 0. **Objective:** the main quest's ask ([`aim`]); in Act 2, with a free one, rank
//!    `ACT2_RANK` on the committed axis (272: a Nationalist rank adds Earth concern a day).
//! 1. **Hands:** the pads' shared hand (`pick_cargo`, `hand_launch`); **Earth Tech**
//!    ([`Generalist::earth_tech`], 272): the table's picks, the tracks ticked and the funnel.
//! 2. **Research** ([`next_research`]): cheap research first (its science worth at most
//!    `RESEARCH_FIRST` credits), then the objective's (a rank's Fund research; the quest
//!    building's, 272), then the table's rows, then the cheapest; it saves for that one
//!    rather than buying another. With `charter` (on by default), the Proving Grounds
//!    Charter first once a lab is owned.
//! 3. **What to buy next** (its target, [`Generalist::pick`]), the first that applies:
//!    - the building the main quest asks for, or a science maker while it waits on research;
//!    - energy storage while the Mass Driver's pulse is past the energy cap (272);
//!    - **starve nothing:** the input whose makers cover the least of what owned buildings,
//!      the Mass Driver and the programs eat (content rates), worst first, gets its cheapest
//!      maker, unless buying it beats making it ([`buy_instead`], 272);
//!    - in Act 2, with the boredom tool running, processors up to `dream_procs` (378, 8);
//!    - boredom at `cap_at`% of its cap (20 since 365): a building that raises the cap (not
//!      under a project). Once the Dome is researched (no copy limit) this always
//!      returns from `cap_at` on, so a rule placed after it is skipped while boredom is that high;
//!    - the objective's line: a cargo quest's pad and its good's maker; a rank's second
//!      processor, labs while its Fund research is locked, a third processor; a project's
//!      second processor (processors: the granting building cheapest per processor);
//!    - the export line (a pad, a maker of what pads carry; none under a rank or a project
//!      in Act 1 when the table says so; in Act 2 under every aim, 310, and with `shipper`,
//!      335, right after a bottleneck's maker once the pad's materials are made); in Act 2 the
//!      table's `Build` counts up to `pg_run` (332; 8 Proving Grounds every run since 335, a
//!      project aim too); an unlocked credit command's missing input maker; a
//!      project objective's cost makers; the table's make-once-shipping rows; an outlet
//!      pad for a good at its cap; a pad's good's maker;
//!    - the table's `Build` counts (297: up to 12 Proving Grounds once open; none under a
//!      project);
//!    - **a bit of everything:** the useful building of fastest payback (its worth over
//!      a day's gain; a Mass Driver segment's day is its cargo at the pads' price, 272),
//!      waiting while cheap research is bought; under a rank only within `payback` days;
//!      none under a project.
//!
//!    The target gives way to energy when it would eat more than is spare, to a maker when
//!    buying an input not made past what owned buildings eat would cost more than the
//!    maker, and to storage when its price is past a cap (storage that fits under the caps:
//!    the Lava-Tube Vault past the Depot ceiling, 272). Bought while affordable (land
//!    first); short of a material a command buys, the main program buys it.
//! 4. **Excess to the one objective:** past what the target needs, credits and goods
//!    fund the table's project while it is open (its credits ahead of every building's),
//!    else the main quest's project, and processors run Fund for a rank quest (paused
//!    while saving for a processor or while the table's project is open). In Act 2 a ship
//!    class is funded beside it, only one it can finish by the arrival (`ship_reach`, 378).
//!    **Glutted makers idle** ([`glutted`], 249): one eating a material into goods all at
//!    their cap, with no pad or Mass Driver room and no owned building eating them, is set
//!    inactive (and eats nothing in the starve-nothing count) until one of its goods has
//!    somewhere to go. The Mass Driver carries the good made most in credits (272).
//! 5. **Programs:** the main program loads and launches pads, buys what is short (a pad
//!    half full or more waiting on fuel: its fuel first, 249; an input cheaper bought, 272;
//!    with the funnel all to Earth, idle credits' science, 272; with `idle_ships`, on by
//!    default since 332, none while a ship class is open, 330; with `energy_hold`, 335, in
//!    Act 2 no energy-eating line while the target's energy gathers), then
//!    runs the best credit command (the table's earner first under a project), then the
//!    table's Introspect once it is open (its share against the earner's days, rounded
//!    down: 4 beside 10 at 33%). A line runs once per processor on its tab a day and its
//!    count is days (430): unit counts and the earner's 10 runs are divided by main's
//!    processors, rounded up (science down, so it never dips into the target's credits);
//!    while looks come sooner than a pass ends, each look edits the
//!    lines in place. A second runs Fund while a rank is the objective (433: for Act 2's
//!    own rank its line is `fund <axis> up to rank K`, `rank_line`); a third
//!    runs the boredom tool when it is a command (Theorize for the Rationalist, 245; Dream
//!    for the Humanist, and with `dream_tool`, on for the Humanist since 367, on enough seats
//!    to meet the day's growth, a buyable Meditation Garden instead of the Dome), from `tool_at`% of boredom's cap, on
//!    up to `tool_procs` processors (one for a tool whose step relieves at least a day's
//!    growth), never the last main or Fund seat, and not under a project. Its research
//!    is the rank's second focus, after Fund's; its inputs count as eaten (the starve-
//!    nothing step). The Nationalist's other tool is the Dome, a building (step 3). With
//!    `theorems` (on since 367) the Abstract Theorems' tiers up to Class A are the focus
//!    research in Act 2 once the table's research rows are bought.
//! 6. **Cortex:** free talent points go along the table's path, each open node to full rank
//!    (a split's part named after `#`, else its first), after learning the first Grand
//!    Theorem its free Axioms buy. **ATLAS** (307): once his rate can be set, each look sets
//!    it to `appease`% of his ask then (100: the engine's follow-the-ask setting); between
//!    looks the rate stays put (enough for the most calm at the shipped numbers).
//! 7. **Retirement:** once nothing has moved (buildings, research, project progress,
//!    ideology scores, science on hand, Earth Tech sent) for `stale_days`. Labs and Fund
//!    move those most looks, so in practice boredom ends most runs.
//!
//! It reads the view, and content for what rows do. No building, command or research is
//! named outside `cases.rs` (the Mass Driver aside: hh-core's `shipments::MASS_DRIVER`).
//! Integers and `Fx` only, so it plays alike natively and in wasm.

use std::collections::BTreeMap;

use hh_core::content::{content, BuildingEffect, Condition, ProjectReward};
use hh_core::modules::shipments::MASS_DRIVER;
use hh_core::state::{Entry, Op};
use hh_core::view::BuildingView;
use hh_core::{Action, Fx, Rules, View};

use super::buy::try_buy;
use super::{amount, at_cap, axis_knob, cap, command_unlocked, credits_price, roles, Agent, Income, Knobs, Player};

pub mod cases;
mod view;
pub(crate) use view::daily_relief;
use view::*;
pub use view::{priced, unit_price};

/// The knobs a generalist spec may carry. `acts` is accepted and ignored: the live
/// autoplayer's spec appends `acts=9` to every tier (`live::spec`), and the generalist plays
/// every act alike.
pub const KNOBS: &[&str] = &[
    "commit",
    "min_gap",
    "max_gap",
    "stale_days",
    "patience",
    "payback",
    "table_hold",
    "fund_share",
    "tool_at",
    "tool_procs",
    "acts",
    "charter",
    "et",
    "bar",
    "ships",
    "appease",
    "engines",
    "promote",
    "engine_days",
    "telescope",
    "introspect_share",
    "act2_rank",
    "idle_ships",
    "industry",
    "fallback",
    "funnel_day",
    "pg_run",
    "charter_wait",
    "shipper",
    "ship_finish",
    "energy_hold",
    "ship_day",
    "fuel_line",
    "proj_payback",
    "scope_first",
    "cap_at",
    "rush_day",
    "dream_tool",
    "theorems",
    "dream_any",
    "dream_extra",
    "both",
    "ship_reach",
    "ship_share",
    "ship_band",
    "theorem_max",
    "rank_procs",
    "idle_reserve",
    "dream_procs",
    "boredom_value",
    "roster_band",
    "lean",
    "lean_n",
    "ship_only",
    "ship_pref",
    "rank_force",
    "one_view",
    "no_peek",
    "launch_first",
    "outlet_hold",
    "return_room",
    "plain",
    "simple_ships",
    "simple_talents",
    "cells",
    "faded",
    "overclock",
    "rank_line",
    "build_line",
    "ifs",
    "fringe",
    "fringe_alone",
    "fringe_years",
    "research_projects",
    "grant",
];

/// The tracks a ship-focused timeline ticks (`ships`, 278): shipyard output's and ship tech's.
const SHIP_TRACKS: [&str; 2] = ["industry", "space"];

/// The main program's slot, the Fund program's and the boredom tool's.
const MAIN: u32 = 0;
const FUND: u32 = 1;
const TOOL: u32 = 2;
/// The Overclock program's slot (`overclock`, 433).
const CLOCK: u32 = 3;
/// Repeats of the credit command's line, so a cycle mostly earns.
const EARN_COUNT: u32 = 10;
/// Credits a unit of energy is worth to the payback order (strategy).
const ENERGY_VALUE: i64 = 1;
/// Processors a rank objective buys toward whatever they cost (strategy; the `rank_procs`
/// knob's default since 378).
const RANK_PROCESSORS: u32 = 3;
/// The most load steps a program line asks for at once.
const MAX_LOADS: i64 = 40;
/// Research whose missing science costs at most this many credits is bought before any
/// more growth (strategy).
const RESEARCH_FIRST: i64 = 300;
/// The dearest Abstract Theorems tier `theorems` makes the focus (367): Class S (priced past
/// what pays off in Act 2, 361) is never saved for.
const THEOREM_MAX: i64 = 10_000; // the `theorem_max` knob's default since 378
/// A material it makes is valued at this percent of its buy price (strategy).
const MADE_SHARE: i64 = 25;
/// What a resource no command buys is valued at, in credits a unit, when pricing a
/// building in credits (strategy).
const UNPRICED: i64 = 20;
/// Of an input's makers, the percent of its use they must cover before the input is
/// not a bottleneck (strategy).
const COVER: i64 = 100;
/// An input whose next maker is worth more than this many days of buying what it makes is
/// bought, not made (strategy, 272).
const BUY_DAYS: i64 = 150;
/// Days of an input's shortfall a buy line covers at once (strategy, 272).
const BUY_COVER_DAYS: i64 = 10;
/// Credits kept on hand before idle credits buy science for Earth Tech, and the most
/// science one look's line buys (strategy, 272).
const IDLE_RESERVE: i64 = 1000; // the `idle_reserve` knob's default since 378
const MAX_SEND: i64 = 200;
/// The rank on the committed axis an Act 2 run plays for when the main quest asks nothing
/// it can work on (strategy, 272: a Nationalist rank raises Earth concern a day). 3 since
/// 327 (5 before): at its prices, Alert and wave scale, 3 and 5 tie on the first fall, both
/// well ahead of 0, and 3 still builds ships of its own (327's write-up).
const ACT2_RANK: i64 = 3;
/// The first timeline whose Earth Tech ticks Industry alone (strategy, 330: the hands-free
/// set's focus then; since 331 it turns to Aerospace past the capstone): shipyard output's track, where every track's rows split what is sent. 330's
/// read (seeds 4907-4930, scale 2.0): the first mothership fall −1.46 (SE 0.53) timelines
/// against the nearest-row ticks, about 5 more ships at the arrival.
const INDUSTRY_FROM: i64 = 2;
/// Credits an Insight is worth to the rank-5 project test (strategy, 291): unpriced, as
/// a resource no command buys is ([`UNPRICED`]).
const INSIGHT_VALUE: i64 = UNPRICED;
/// The fewest run days `keep_research`'s worth is spread over (strategy, 291): early in a
/// run, the research done so far over a few days would read as a fortune a day; about half
/// an Act 2 run (1,000-1,500 days in the reads).
const RUN_DAYS_FLOOR: i64 = 600;
/// A timeline project's payback bar, in buildings' `payback`s (strategy, 291): a building
/// lasts its run (about 1,000-1,500 days in the reads) and must pay back in 100 days, about a
/// twelfth of that; a timeline project lasts the timeline's runs (10-11 runs, 12,000-18,000
/// days), so the same share is about 15 times the days.
const LASTING_PAYBACK: i64 = 15;
/// Days an Act 1 project's slowest material may take, at what its makers spare, before its
/// credits paid buy another maker of it (strategy, 430).
const SLOW_COST_DAYS: i64 = 100;
/// Days of a maker's upkeep counted in its price when makers of one resource are compared
/// (strategy, 277).
const UPKEEP_DAYS: i64 = 100;
/// Research whose science is past what is on hand plus this many days of the labs' output
/// leaves the funnel open to Earth Tech (strategy, 272).
const RESEARCH_REACH_DAYS: i64 = 100;

/// What the main quest asks for, read from its content condition.
#[derive(Debug, Clone, PartialEq)]
enum Aim {
    Build(String),
    Ship(String),
    Trade,
    Rank,
    Project(String),
    Free,
}

pub struct Generalist {
    axis: &'static str,
    min_gap: u64,
    max_gap: u64,
    stale_days: u64,
    patience: u64,
    payback: u64,
    /// The table's project (the Blueprint Archive, AEGIS) holds back the target's credits and the
    /// next research's science like any other project (`table_hold=1`, the default in every
    /// tier since 369; 0: it takes them all). Strategy, not a rule.
    table_hold: bool,
    fund_share: i64,
    /// `cap_at` (365; 20, was 50): boredom at this percent of its cap or past buys a building
    /// that raises it (the Dome, with its daily cut since 361). Strategy, not a rule; its read:
    /// experiments/results/365_sim_player_pass.
    cap_at: i64,
    /// Boredom, in percent of its cap, from which the axis's tool command runs.
    tool_at: i64,
    /// The most processors the tool command takes.
    tool_procs: u32,
    /// Saves science for the Proving Grounds Charter first (`charter=1`, 248; on by default
    /// since 272, `charter=0` off).
    charter: bool,
    /// Sets the Earth Tech funnel and ticks itself (`et=1`, the default, 272); `et=0` only
    /// takes the picks and leaves the funnel and ticks to the caller (`timelines --earth-tech`).
    et: bool,
    /// A building it never buys (`bar=N`, content's Nth building, 1-based; 277: a read's
    /// A/B of buying against barring). Not strategy: a measuring switch.
    bar: Option<&'static str>,
    /// The first ship-focused timeline (`ships=N`, 278; 0, the default: none): from it on the
    /// passive tracks ticked are Industry and Aerospace (shipyard output, ship tech and the
    /// warship types), not the nearest row's. Strategy, not a rule.
    ships: u32,
    /// The Telescope's rebuild (the table's `Rebuild` rows) is funded in Act 2 in a ship's
    /// place when it is worth as much a credit as the best class ([`view::ship_project`]: its
    /// Alert as Earth's ships, its science ×1.1 as credits) (`telescope`, 326; `telescope=6`
    /// on, `telescope=0` never: off by default since 366, beside `rush_day` the rebuild's
    /// credits being worth more as ships, as the hands-free set never rebuilds it). Strategy,
    /// not a rule; its reads: experiments/results/326_telescope_rate_and_player_pass, 366_winning_generalist.
    telescope: bool,
    /// Introspect's share of the main program's steps, percent (`introspect_share=N`, 326; 0, the
    /// default: the table's `Introspect` row's). Strategy, not a rule.
    introspect: i64,
    /// The rank an Act 2 run plays for while the quest asks nothing it can work on
    /// (`act2_rank=N`, 326, measuring; [`ACT2_RANK`] by default): Fund's credits buy fewer
    /// warships as Alert than as ships, so a low rank fells the mothership sooner. Strategy,
    /// not a rule; its reads: experiments/results/326_telescope_rate_and_player_pass, 327_wave_strength_scale.
    act2_rank: i64,
    /// Idle credits wait for a ship rather than going to Earth Tech as science while a ship
    /// class is open (`idle_ships`, 330; on by default since 332, `idle_ships=0` off;
    /// [`Self::programs`]): the hands-free set's Cutters from spare credits. Strategy, not a
    /// rule; its read: experiments/results/332_skilled_earth_tech_and_set_rebase.
    idle_ships: bool,
    /// Fringe is ticked until this many of its rows are reached (`fringe=N`, 447; 1, its first
    /// row, before and by default; 0 only when no other track is worth ticking). Strategy,
    /// not a rule.
    fringe: u32,
    /// While Fringe is ticked for its rows, no other track is (`fringe_alone`, 447, off): the
    /// first row, credits +10%, comes in half the time. Strategy, not a rule.
    fringe_alone: bool,
    /// Fringe is ticked for its rows only while the next one is within this many calendar years
    /// at half of what is directed now, Focus's pool and what is sent ([`directed_a_day`])
    /// (`fringe_years=N`, 447; 20 by default, 0 always): since 444 its first row is ten times
    /// as many points and what is sent isn't, so it took half of what Industry gets for a row
    /// it came to late or never. Strategy, not a rule; its read:
    /// experiments/results/447_earth_x10_consequences.
    fringe_years: u64,
    /// The projects that raise Earth's own research (444: a content reward, no name here) take a
    /// ship's place in Act 2 while at least this many calendar years are left before the
    /// arrival, the cheapest first (`research_projects=N`, 447; 0 off): what they add is worth
    /// the days left, gaps included. Strategy, not a rule.
    research_projects: u64,
    /// A repeatable project that raises Earth's own research and Focus (448, the Science
    /// Institute Grant: read off its rewards, no name here) takes a ship's place while this
    /// percent of what it is worth to the fleet ([`grant_strength`]: the points it adds over the
    /// years left) comes to at least the best class's strength at its price (`grant=N`, 448; 100
    /// by default, 0 off). At 100 it never does: bought anyway, a grant cost the fleet about 6%
    /// of its strength. Strategy, not a rule; its reads: experiments/results/448_institutes_and_swarm_cut.
    grant: i64,
    /// The grant funded at the last look, if any: while it owes science the funnel stays shut
    /// (its science is worth more there than as Earth Tech).
    granting: Option<&'static str>,
    /// The first timeline whose Earth Tech ticks Industry alone (`industry=N`, 330;
    /// [`INDUSTRY_FROM`] by default, 0 none). Strategy, not a rule.
    industry: u32,
    /// Past Industry's capstone the Industry focus gives way to the table's next row
    /// (Aerospace, to AEGIS), else the nearest (`fallback`, 331; on by default since 332,
    /// `fallback=0` off): points past the capstone buy nothing. Strategy, not a rule; its
    /// reads: experiments/results/331_handsfree_retune_and_skilled_fallback, 332_skilled_earth_tech_and_set_rebase.
    fallback: bool,
    /// The run day from which waiting research no longer shuts the funnel, from timeline 2
    /// (`funnel_day=N`, 331; 600 by default since 332, 0 never): the hands-free set's `send
    /// science 100%` from its `FUNNEL_DAY`. Strategy, not a rule; its reads:
    /// experiments/results/332_skilled_earth_tech_and_set_rebase.
    funnel_day: u64,
    /// The table's `Build` rows (Proving Grounds) up to N in every Act 2 run, after the export
    /// line's rows in [`Self::pick`]'s order, under every aim that reaches them (not the
    /// quest's building, a bottleneck, the boredom cap or a rank's or project's processors,
    /// which come first) (`pg_run=N`, 332; 8 by default since 335, 0 none): the hands-free
    /// set's few a run, where the table's own row, behind the project aim, bought about one
    /// and a half a run. Growth goes first. Strategy, not a rule; its reads:
    /// experiments/results/332_skilled_earth_tech_and_set_rebase, 335_skilled_launches_and_fleet_funding.
    pg_run: u32,
    /// From timeline 2 the funnel stays shut while the run's Proving Grounds Charter shows
    /// undone, `funnel_day` too (`charter_wait`, 335; on by default, `charter_wait=0` off):
    /// with the funnel forced open first, the run's science (bought science too) went to
    /// Earth, the Charter never came and the run built no Proving Grounds (Matt, Dec 11).
    /// Strategy, not a rule; its read: experiments/results/335_skilled_launches_and_fleet_funding.
    charter_wait: bool,
    /// In Act 2 the export line (a pad, then its good's maker) comes right after a
    /// bottleneck's maker in [`Self::pick`], ahead of the boredom cap and a rank's processors
    /// and labs, and the pads' fuel is bought whenever a pad holds cargo, not only once half
    /// full (`shipper`, 335; `shipper=0` off): the hands-free set's economy builds its He-3
    /// pad first and its shipper keeps a launch's propellant on hand. Launches are bounded by
    /// the cargo made, and under a rank the pad used to come after the processors and labs.
    /// The early export line waits for makers of the pad's own materials (the Smelter's
    /// titanium): before them a pad and its Refinery ate the energy the titanium's buys needed
    /// and runs stalled. Strategy, not a rule; its read: experiments/results/335_skilled_launches_and_fleet_funding.
    shipper: bool,
    /// A ship class already paid into is funded until done before another
    /// ([`started_ship`]; `ship_finish`, 335; `ship_finish=0` off): the pick used to move on
    /// as classes opened and leave the others part paid. Strategy, not a rule; its read:
    /// experiments/results/335_skilled_launches_and_fleet_funding.
    ship_finish: bool,
    /// `ship_day=N` (340; 1200 by default, 0 off): in Act 2, from run day N with a Ships-group
    /// class open, the pick skips a bottleneck's maker and stops after the boredom cap's
    /// building, `pg_run`'s Proving Grounds excepted (the picks ahead of the cap's, the export
    /// line's among them, stand), so the credits gather: the ship takes its cap from what is on
    /// hand (the excess over the gap), and the idle credits past [`IDLE_RESERVE`] go to Earth
    /// Tech again (`idle_ships` holds them earlier). Before, every look saved for the next
    /// building and the ship got the rest; the hands-free set funds its Cutters at the cap once
    /// its economy is built. Strategy, not a rule; its read:
    /// experiments/results/340_skilled_spending_and_launches.
    ship_day: u64,
    /// This look is past `ship_day` with a class open.
    late: bool,
    /// `rush_day=D` (366; 1400 by default, 0 off): in Act 2, from run day D with a Ships-group
    /// class open, the ship takes its most a day of each cost on hand (every cost, as the
    /// hands-free set's `fund ship_cutter max`), and idle credits stop buying science for Earth
    /// Tech: they wait for the ship. Strategy, not a rule. An early day starves the run; the
    /// days read and the variants dropped: experiments/results/366_winning_generalist.
    rush_day: u64,
    /// This look is past `rush_day` with a class open.
    rush: bool,
    /// `dream_tool` (366; on for the Humanist since 367): Dream is the tool command for any
    /// axis, from `tool_at`% on enough seats to meet the day's growth (at most `tool_procs`),
    /// and a buyable Meditation Garden is bought instead of the Dome. Off for the Nationalist
    /// (its base already Dreams, 277) and the Rationalist (its tool stays Theorize); its read:
    /// experiments/results/367_dream_and_theorems_boost.
    dream: bool,
    /// `theorems` (366; on since 367): the escalation research (the Abstract Theorems'
    /// tiers to `THEOREM_MAX`) is the focus research ahead of every other, science bought
    /// for it. Its read: experiments/results/367_dream_and_theorems_boost.
    theorems: bool,
    /// `dream_any` (370, on): Dream as another axis's tool while it pays (277); off, a
    /// Nationalist or Rationalist without `dream_tool` never Dreams (370's no-tool base). The
    /// Humanist's own tool is Dream, so it still Dreams on the plain tool seat (245) unless
    /// `tool_at=100` too.
    dream_any: bool,
    /// `dream_extra` (370, 0): Dream seats past those meeting the day's growth (as another
    /// axis's tool; with `dream_tool`, still within `tool_procs`), so boredom falls (370's arms).
    dream_extra: u32,
    /// `both` (370, off): with `dream_tool`, the tool program also runs the axis's own tool
    /// command (Theorize) beside Dream once it is open, on twice the seats (370's arms).
    both: bool,
    /// `fuel_line` (340, on): in Act 2 the first active pad's fuel is always wanted (cargo or
    /// none), and its buy line is written whatever the look's credits (they ran short between
    /// looks, and a pad waited for its fuel). Strategy, not a rule; its read:
    /// experiments/results/340_skilled_spending_and_launches.
    fuel_line: bool,
    /// `proj_payback` (358; 0, the default, off): in Act 2, under a project, the bit of
    /// everything still buys a building that pays itself back within this many days, so a
    /// run funding a project keeps growing (off, a project's run buys nothing past its
    /// basics). Strategy, not a rule; in no tier (358's reads: Feed the Yards earlier,
    /// Artificial Cognition unmoved).
    proj_payback: u64,
    /// `scope_first` (358; 0 off; only with `telescope=6`, off by default since 366, which
    /// weighs the rebuild): in Act 2 the Telescope's rebuild row, once open, is
    /// funded like the table's project, right after it (ahead of the objective's and the
    /// ships'): its Alert runs from the day it stands, so every year earlier counts.
    scope_first: bool,
    /// In Act 2, while the target costs more energy than is on hand ([`energy_short`]), the
    /// lines that eat energy pause: loads, Promote, Introspect, Fund, buys but the pads' fuel
    /// and the target's own materials, and an energy-eating credit command; the boredom
    /// tool's seat runs on (`energy_hold`, 335; `energy_hold=0` off): without it those lines
    /// held energy at 0 for whole runs and a target waited on its energy. Strategy, not a
    /// rule; its read (and the variants dropped): experiments/results/335_skilled_launches_and_fleet_funding.
    energy_hold: bool,
    /// ATLAS's Insight rate (307; `appease=N`, percent of his ask, 120 by default: over
    /// `atlas_calm_max / atlas_calm_per_ask` of the ask, so the most calm at the shipped numbers).
    /// `appease=-1` (433, casual's): `None`, his rate is never set, so it stays as the engine
    /// starts it.
    appease: Option<u32>,
    /// `plain=1` (433, casual's; off): plain-line programs only, so no `up to rank K` on the
    /// Fund line and no `if` or `up to` line whatever `ifs` and `build_line` say. Strategy,
    /// not a rule: what a tier knows to do (Matt, 2026-12-21).
    plain: bool,
    /// `simple_ships=1` (433, casual's and medium's; off): the simple ship rule. The open
    /// class of most strength per price is funded (one already paid into is still finished
    /// first, `ship_finish`), with no band or roster pick (`ship_band`, `roster_band`), no
    /// late-run rules (`ship_day`, `rush_day`) and no reach test
    /// (`ship_reach`). Strategy, not a rule.
    simple_ships: bool,
    /// `simple_talents=1` (449, casual's and medium's; off): the simple talent order in place of
    /// skilled's ([`cases::cortex_path`]). Strategy, not a rule.
    simple_talents: bool,
    /// `talents=a+b#1+...` (450, an A/B's): this talent order in place of the table's
    /// ([`cases::read_order`]), so a tuning arm needs no row in the table.
    talents: Option<Vec<String>>,
    /// `cells=1` (433, off): Earth Tech's Electrochemistry pick takes the Fuel Cell Array
    /// ([`cases::cells_pick`]) in place of the table's credits; the array is still bought only
    /// as energy's cheapest maker (its `Skip` row).
    cells: bool,
    /// `faded` (433, on; `faded=0` off): a credit command's step is priced at the engine's
    /// figure now (310's fade over a run's command sales), not content's
    /// ([`view::step_credits`]), with the boredom price as 378 set it (`boredom_value` 300).
    /// 317 read the faded figure worse at the plain boredom price and left the retune open.
    /// Its read (dev seeds 6597-6620, fleet strength at the arrival over timelines 2-4,
    /// against content's credits): Humanist +22.6 (SE 4.7), Nationalist +1.7 (SE 5.6);
    /// experiments/results/433_sim_player_overhaul.
    faded: bool,
    /// `overclock=N` (433; 0 off): in Act 2, once the Overclock commands are open, up to N
    /// seats run them on their own tab (processing's; from 4 seats extraction's too).
    overclock: u32,
    /// `rank_line` (433, on): a Fund line written for a rank the run plays to carries `up to
    /// rank K`, so Fund stops at the rank between looks.
    rank_line: bool,
    /// `build_line` (433; off): once program logic is open, the main program ends its buys
    /// with the target's own purchase (`buy land up to N` when land is short, then `build
    /// <target> up to n+1`), so a sparse-look player's target is bought between looks.
    build_line: bool,
    /// `ifs=1` (433; off): in Act 2 it buys Programming and funds Conditional Logic once,
    /// then guards the pad fuel's buy line with an `if` (never with `plain`).
    ifs: bool,
    /// The rank this look's Fund line plays to, when it is the run's own goal (`rank_line`).
    rank_goal: Option<i32>,
    /// `ship_reach=N` (378; percent, 0 off): a Ships-group class is funded, and a part-paid
    /// one finished first (`ship_finish`), only while what it still owes in credits is within
    /// N% of what the timeline's earning pace (credits earned so far over its days, gaps
    /// counted) brings by the arrival, plus the credits on hand. Before it, a class the
    /// pick moved to late (a Dreadnought, the one least built) sat part paid at the arrival:
    /// 28% of the ship credits in the 378 baseline. Strategy, not a rule.
    ship_reach: i64,
    /// `ship_share=N` (378; percent): the least share of a day's credits a ship class gets
    /// (`fund_share` before 378, which still sets the rank-5 project's). Strategy.
    ship_share: i64,
    /// `ship_band=N` (378; percent, 80: 319's 4/5): a ship class within N% of the best
    /// strength per price is as good a buy, and the one built least of those is funded.
    ship_band: i64,
    /// `theorem_max=N` (378; [`THEOREM_MAX`] by default): the dearest Abstract Theorems tier
    /// `theorems` makes the focus research, in science.
    theorem_max: i64,
    /// `rank_procs=N` (378; [`RANK_PROCESSORS`] by default): the processors a rank objective
    /// buys toward whatever they cost; past them, only within `patience`.
    rank_procs: u32,
    /// `idle_reserve=N` (378; [`IDLE_RESERVE`] by default): credits kept on hand before
    /// idle credits buy science for Earth Tech.
    idle_reserve: i64,
    /// `dream_procs=N` (378; 8 by default, 0 off): in Act 2, with the boredom tool running (from `tool_at`),
    /// processors up to N whatever they cost, ahead of the boredom cap's building, so the tool's
    /// seats come on top of main's and Fund's. Strategy, not a rule.
    dream_procs: u32,
    /// `boredom_value=N` (378; percent, 300 by default, 100 the plain price): the boredom price ([`boredom_price`]: the run's
    /// credits a day over the day's boredom) × N / 100, wherever a point is priced (Dream as
    /// another axis's tool, the credit command's boredom, a Dome's daily cut, a Garden).
    /// The run average undervalues a day of the run's end, which a point of boredom costs:
    /// at 100 the Nationalist's Dream almost never paid, so its tool never ran. Its read
    /// (with `dream_procs`): experiments/results/378_stronger_parameterized_generalist.
    boredom_value: i64,
    /// `roster_band=N` (378; percent, 33: 326's third): once the career has felled the
    /// mothership and until Full Roster, a class not built this timeline within N% of the
    /// best strength per price comes first.
    roster_band: i64,
    /// `lean=N` (385; content's Nth building, 1-based; 0 off): a specialist leaning on one
    /// building owns up to `lean_n` of it ahead of the bit of everything and the table's
    /// counts (not under a project), past the table's skip of it, and each Earth Tech "Pick
    /// one" takes the part that opens it. A measuring switch for the viability pass, as `bar`.
    lean: Option<&'static str>,
    lean_n: u32,
    /// `ship_only=N` (385; the Ships group's Nth class in content order, 1-based; 0 off):
    /// only that class is funded (AEGIS, the table's project, aside).
    ship_only: Option<&'static str>,
    /// `ship_pref=1` (385, off): `ship_only` holds only once its class is open; before, the
    /// usual pick.
    ship_pref: bool,
    /// `launch_first` (406, on): a launch line before the loads too ([`Self::programs`]).
    launch_first: bool,
    /// `outlet_hold` (406, on): no outlet pad while a full pad on the good waits on a
    /// launch's energy or fuel.
    outlet_hold: bool,
    /// `return_room` (406, on): a pad back within `max_gap` days counts as room for its
    /// good ([`glutted`]'s horizon); off, only a pad loading now (403's).
    return_room: bool,
    /// `rank_force=1` (385, off): its axis's rank-5 project is funded beside the objective
    /// once open ([`Self::fund_project`]'s way: no table project open), whatever its payback.
    /// It opens only on a run playing for rank 5 (`act2_rank=5`). `rank_force=-1`: never
    /// funded (a rank-5 run without its project, the with-and-without read).
    rank_force: i64,
    /// `one_view` (394, on; `one_view=0` off): a speed knob. The look's view is kept after an accepted action
    /// (`Player::set_seat`), so later choices of the look read the game as it was before them;
    /// it is built again only after a purchase (a building, land, research), a hand launch, a
    /// pad's cargo pick, an Earth Tech pick, a Cortex point or a retirement. Off, every
    /// accepted action drops the view and the next read builds it again.
    one_view: bool,
    /// `no_peek=1` (394, off): a speed knob. Its views are built with no day played on a copy
    /// (`Rules::agent_view_no_peek`): the rates are the last played day's. Changes play.
    no_peek: bool,
    /// The speculators' counters (310; each on by default, `engines=0` / `promote=0` off, the
    /// arms of 310's read): Arbitrage Engines bought when they pay back
    /// ([`Self::engine_gain`]), and a Promote line for each good shipped.
    engines: bool,
    promote: bool,
    /// Days of an engine's drain an engine is valued over ([`Self::engine_gain`], 310).
    engine_days: i64,
    /// What one Arbitrage Engine drains from each pool a day (the demand config's; read once, 310).
    engine_drain: Fx,
    income: Income,
    run: u32,
    /// The run day the progress signature last changed, and the signature.
    moved: (u64, Vec<i64>),
    /// The building saved for.
    target: Option<String>,
    /// The main quest's ask at this look.
    aim: Aim,
    gap: u64,
    note: String,
    /// The rank-5 project funded this look, if any ("; funding ..."), after the note.
    side_note: String,
    /// What the pads sell each good for, a unit: the engine's pay for a unit launched now
    /// (`shipments::pay`: 310's `act2_pay_mult` and the good's demand), set at every look
    /// (317: against the config's base values, wave-1 ratio +0.10, SE 0.05).
    prices: BTreeMap<String, Fx>,
    /// The Mass Driver's numbers (271; the shipments config, read once): cargo a segment
    /// loads a day, before modifiers (its pulse and load come from the view).
    driver: Driver,
}

/// The Mass Driver as the generalist plans for it (272), from the shipments config.
#[derive(Clone, Copy, Default)]
pub(super) struct Driver {
    pub per_segment: Fx,
}

impl Generalist {
    /// Its talent points along `order` instead of the table's (the `talents=` knob; none: the
    /// table's).
    pub(super) fn with_talents(mut self, order: Option<Vec<String>>) -> Generalist {
        self.talents = order;
        self
    }

    pub fn new(k: &Knobs) -> Generalist {
        // (433: a look every `LOOK_GAP` days by default, was every 1 to 10.)
        let min_gap = k.get("min_gap", i64::from(super::LOOK_GAP)).max(1) as u64;
        // `simple_ships` (433): the band, roster, late-run and reach rules off, whatever
        // their own knobs say.
        let simple = k.get("simple_ships", 0) > 0;
        let ship_knob = |name: &str, default: i64, off: i64| if simple { off } else { k.get(name, default) };
        Generalist {
            axis: axis_knob(k.get("commit", 1)).unwrap_or(hh_core::content::AXES[0]),
            min_gap,
            max_gap: (k.get("max_gap", 10).max(1) as u64).max(min_gap),
            stale_days: k.get("stale_days", 400).max(1) as u64,
            patience: k.get("patience", 40).max(1) as u64,
            payback: k.get("payback", 100).max(1) as u64,
            table_hold: k.get("table_hold", 1) > 0,
            fund_share: k.get("fund_share", 50).clamp(0, 100),
            cap_at: k.get("cap_at", 20).clamp(0, 100),
            tool_at: k.get("tool_at", 33).clamp(0, 100),
            tool_procs: k.get("tool_procs", 1).clamp(0, 64) as u32,
            charter: k.get("charter", 1) > 0,
            et: k.get("et", 1) > 0,
            bar: usize::try_from(k.get("bar", 0) - 1)
                .ok()
                .and_then(|i| content().buildings.get(i))
                .map(|b| b.id.as_str()),
            ships: k.get("ships", 0).clamp(0, 1000) as u32,
            telescope: k.get("telescope", 0) > 0,
            introspect: k.get("introspect_share", 0).clamp(0, 90),
            act2_rank: k.get("act2_rank", ACT2_RANK).clamp(0, 1000),
            idle_ships: k.get("idle_ships", 1) > 0,
            industry: k.get("industry", INDUSTRY_FROM).clamp(0, 1000) as u32,
            fallback: k.get("fallback", 1) > 0,
            funnel_day: k.get("funnel_day", 600).max(0) as u64,
            pg_run: k.get("pg_run", 8).clamp(0, 1000) as u32,
            charter_wait: k.get("charter_wait", 1) > 0,
            shipper: k.get("shipper", 1) > 0,
            ship_finish: k.get("ship_finish", 1) > 0,
            ship_day: ship_knob("ship_day", 1200, 0).clamp(0, 1_000_000) as u64,
            late: false,
            rush_day: ship_knob("rush_day", 1400, 0).clamp(0, 1_000_000) as u64,
            rush: false,
            dream: k.get("dream_tool", i64::from(axis_knob(k.get("commit", 1)) == Some("humanist"))) > 0,
            theorems: k.get("theorems", 1) > 0,
            dream_any: k.get("dream_any", 1) > 0,
            dream_extra: k.get("dream_extra", 0).clamp(0, 64) as u32,
            both: k.get("both", 0) > 0,
            fuel_line: k.get("fuel_line", 1) > 0,
            proj_payback: k.get("proj_payback", 0).clamp(0, 100_000) as u64,
            scope_first: k.get("scope_first", 0) > 0,
            energy_hold: k.get("energy_hold", 1) > 0,
            appease: u32::try_from(k.get("appease", 120)).ok().map(|n| n.min(400)),
            plain: k.get("plain", 0) > 0,
            simple_talents: k.get("simple_talents", 0) > 0,
            talents: None,
            simple_ships: simple,
            cells: k.get("cells", 0) > 0,
            faded: k.get("faded", 1) > 0,
            overclock: k.get("overclock", 0).clamp(0, 64) as u32,
            rank_line: k.get("rank_line", 1) > 0,
            build_line: k.get("build_line", 0) > 0,
            ifs: k.get("ifs", 0) > 0,
            fringe: k.get("fringe", 1).clamp(0, 1000) as u32,
            fringe_alone: k.get("fringe_alone", 0) > 0,
            fringe_years: k.get("fringe_years", 20).clamp(0, 1000) as u64,
            research_projects: k.get("research_projects", 0).clamp(0, 1000) as u64,
            grant: k.get("grant", 100).clamp(0, 100_000),
            granting: None,
            rank_goal: None,
            ship_reach: ship_knob("ship_reach", 50, 0).clamp(0, 10_000),
            ship_share: k.get("ship_share", k.get("fund_share", 50)).clamp(0, 100),
            ship_band: ship_knob("ship_band", 80, 100).clamp(0, 100),
            theorem_max: k.get("theorem_max", THEOREM_MAX).clamp(0, 1_000_000_000),
            rank_procs: k.get("rank_procs", i64::from(RANK_PROCESSORS)).clamp(0, 64) as u32,
            idle_reserve: k.get("idle_reserve", IDLE_RESERVE).clamp(0, 1_000_000_000),
            dream_procs: k.get("dream_procs", 8).clamp(0, 64) as u32,
            boredom_value: k.get("boredom_value", 300).clamp(0, 10_000),
            roster_band: k.get("roster_band", 33).clamp(0, 100),
            lean: usize::try_from(k.get("lean", 0) - 1)
                .ok()
                .and_then(|i| content().buildings.get(i))
                .map(|b| b.id.as_str()),
            lean_n: k.get("lean_n", 8).clamp(0, 1000) as u32,
            ship_only: usize::try_from(k.get("ship_only", 0) - 1)
                .ok()
                .and_then(|i| content().projects.iter().filter(|p| p.group.as_deref() == Some("ships")).nth(i))
                .map(|p| p.id.as_str()),
            ship_pref: k.get("ship_pref", 0) > 0,
            launch_first: k.get("launch_first", 1) > 0,
            outlet_hold: k.get("outlet_hold", 1) > 0,
            return_room: k.get("return_room", 1) > 0,
            rank_force: k.get("rank_force", 0).clamp(-1, 1),
            one_view: k.get("one_view", 1) > 0,
            no_peek: k.get("no_peek", 0) > 0,
            engines: k.get("engines", 1) > 0,
            promote: k.get("promote", 1) > 0,
            engine_days: k.get("engine_days", 300).clamp(1, 10_000),
            engine_drain: Fx::ZERO,
            income: Income::default(),
            run: 0,
            moved: (0, Vec::new()),
            target: None,
            aim: Aim::Free,
            gap: 1,
            note: String::new(),
            side_note: String::new(),
            prices: BTreeMap::new(),
            driver: Driver::default(),
        }
    }

    /// The next research its speculator counters need (310), open now: the engine's
    /// (Market Awareness) with `engines`; with `promote`, Promote's (Trade Promotion, after
    /// Market Awareness shows it) and Speculator Analysis (which softens how much they weaken
    /// Promote). Only while the speculators have been met (a market's pool has shown) and a good
    /// ships: each run buys them again.
    fn counter_research(&self, v: &View) -> Option<&'static str> {
        let met = v.markets.iter().any(|m| m.speculators.is_some());
        if !Self::act2(v) || !met || Self::shipped(v).is_empty() {
            return None;
        }
        let engine = content()
            .buildings
            .iter()
            .find(|b| b.effects.iter().any(|e| matches!(e, BuildingEffect::SpeculatorDecay)))
            .and_then(|b| roles::research_of_building(&b.id));
        let promote = roles::research_of(roles::promote(Self::shipped(v)[0]));
        let mut want: Vec<&'static str> = Vec::new();
        if self.engines {
            want.extend(engine);
        }
        if self.promote {
            want.extend(promote);
            want.extend(roles::promote_softener());
        }
        want.into_iter().find(|id| v.research.iter().any(|r| r.id == *id && researchable(r)))
    }

    /// The research the objective needs: a rank's Fund command's, then (once that is done)
    /// its axis's tool command's (245).
    fn focus(&self, v: &View) -> Option<&'static str> {
        // The quest's building behind research (272: 2.1's Proving Grounds behind its
        // Charter): that research.
        if let Aim::Build(id) = &self.aim {
            return building_research(v, id);
        }
        // `lean` (385): the lean building's research, once it can be bought.
        if let Some(r) = self
            .lean
            .and_then(|b| building_research(v, b))
            .filter(|id| v.research.iter().any(|r| r.id == *id && researchable(r)))
        {
            return Some(r);
        }
        // `theorems` (366; on since 367): the escalation research first, once open and once the
        // table's rows (the Dome's blueprints among them) are bought: ahead of those, the
        // Rationalist's runs lost the Dome and ran ~300 days shorter. No tier past `THEOREM_MAX`.
        let table_open = || cases::research().any(|x| v.research.iter().any(|r| r.id == x && researchable(r)));
        if self.theorems && Self::act2(v) && !table_open() {
            let tier = |id: &str| {
                v.research.iter().any(|r| r.id == id && researchable(r) && r.cost <= Fx::from_int(self.theorem_max))
            };
            if let Some(r) = roles::escalation_research().find(|id| tier(id)) {
                return Some(r);
            }
        }
        // The speculators' counters' research (310), once they are met and a good ships.
        if let Some(r) = self.counter_research(v) {
            return Some(r);
        }
        if self.aim != Aim::Rank {
            return None;
        }
        let done = |id: &str| v.research.iter().any(|r| r.id == id && r.done);
        let fund = roles::research_of(roles::fund(self.axis));
        match fund {
            Some(f) if !done(f) => Some(f),
            _ => self.tool().and_then(roles::research_of).filter(|t| !done(t)).or(fund),
        }
    }

    /// The committed axis's boredom tool when it is a command (Dream, Theorize; the
    /// Nationalist's is a building, the Dome).
    fn tool(&self) -> Option<&'static str> {
        if self.dream {
            return Some(roles::dream()).filter(|d| !d.is_empty());
        }
        roles::tool_command(self.axis)
    }

    /// The boredom tool it runs: the axis's tool command, else (277) Dream in Act 2 while
    /// a Dream is worth more than an earner's step, boredom priced ([`boredom_price`]).
    fn boredom_tool(&self, v: &View) -> Option<&'static str> {
        self.tool().or_else(|| {
            Some(roles::dream())
                .filter(|d| self.dream_any && !d.is_empty() && v.earth_tech.is_some() && dream_pays(v, d))
        })
    }

    /// The axis's own tool command run beside Dream (`both`, 370): Theorize for the Rationalist.
    fn second_tool(&self) -> Option<&'static str> {
        roles::tool_command(self.axis).filter(|t| self.both && self.dream && Some(*t) != self.tool())
    }

    /// Processors the boredom tool takes now (at most `spare`): none unless it is
    /// open, boredom is at `tool_at`% of its cap or past, and no project is the objective;
    /// one when a step relieves at least a day's growth (or relieves by an effect, as Dream),
    /// else up to `tool_procs`. Dream as another axis's tool (277): enough to meet the day's
    /// growth.
    fn tool_seats(&self, v: &View, aim: &Aim, spare: u32) -> u32 {
        let Some(tool) = self.boredom_tool(v).filter(|t| command_unlocked(v, t)) else { return 0 };
        // Act 1 has no cap (288): no seat on the tool.
        if matches!(aim, Aim::Project(_))
            || v.boredom.cap.is_none_or(|c| v.boredom.amount.mul_int(100) < c.mul_int(self.tool_at))
        {
            return 0;
        }
        // A step it can't pay for fails: no seat until its inputs are on hand.
        if tool_inputs(v, tool).any(|(r, q)| amount(v, r) < q) {
            return 0;
        }
        let relief = -command_boredom(v, tool);
        if self.tool().is_none() && relief > Fx::ZERO {
            // Checked (345): a saturated rate (escalation at `Fx::MAX`) over a relief under 1.
            let seats = v.boredom.rate.checked_div(relief).unwrap_or(Fx::MAX).ceil_int().max(1);
            return u32::try_from(seats).unwrap_or(u32::MAX).saturating_add(self.dream_extra).min(spare);
        }
        // `dream_tool` (367): enough Dreams to meet the day's growth, at most `tool_procs`;
        // with `both` (370) twice that, half the steps the axis's own tool.
        if self.dream && relief > Fx::ZERO {
            let seats = v.boredom.rate.checked_div(relief).unwrap_or(Fx::MAX).ceil_int().max(1);
            let seats = u32::try_from(seats).unwrap_or(u32::MAX).saturating_add(self.dream_extra).min(self.tool_procs);
            // Doubled only once the second tool is open (its line is written then, below).
            let second = self.second_tool().is_some_and(|s| command_unlocked(v, s));
            let seats = if second { seats.saturating_mul(2) } else { seats };
            return seats.min(spare);
        }
        let want = if relief <= Fx::ZERO || relief >= v.boredom.rate { 1 } else { self.tool_procs };
        want.min(spare)
    }

    /// Buys the next research ([`next_research`]) while it can; with `charter` (248: `hh-sim
    /// timelines --earth-tech`'s player; on by default since 272; strategy, not a rule),
    /// the Earth Tech maker's charter first while it shows and a science maker is owned,
    /// saving for it (before one, saving starves the science that pays for it).
    fn research(p: &mut Player, focus: Option<&str>, charter: bool) -> bool {
        let mut any = false;
        let (lab, wanted) = (roles::maker("science"), roles::earth_tech_charter());
        loop {
            let v = p.view();
            let labs = v.building(lab).is_some_and(|b| b.owned > 0);
            let first = if charter && labs {
                v.research.iter().find(|r| r.id == wanted && r.visible && !r.done).map(|r| (r.id, r.cost))
            } else {
                None
            };
            let pick = first
                .or_else(|| next_research(v, focus))
                .filter(|(_, c)| amount(v, "science") >= *c)
                .map(|(id, _)| id.to_string());
            let Some(research) = pick else { return any };
            if p.apply(&Action::Research { research }).is_err() {
                return any;
            }
            // `one_view`: the next pick reads what this one bought.
            p.refresh();
            any = true;
        }
    }

    /// Credits a building's next copy is worth: credits, plus each other cost at its buy
    /// command's price a unit ([`MADE_SHARE`] of it when a building it owns makes it).
    fn worth(v: &View, b: &BuildingView) -> Fx {
        b.cost
            .iter()
            .map(|(r, n)| match r.as_str() {
                "credits" => *n,
                _ if owns_maker(v, r) => (*n * unit_price(r)).mul_int(MADE_SHARE) / Fx::from_int(100),
                _ => *n * unit_price(r),
            })
            .fold(Fx::ZERO, |a, x| a + x)
    }

    /// What a day of one more `b` makes, in credits: each product at the pads' price
    /// when a pad carries it, else at [`MADE_SHARE`] of its buy price (energy at
    /// [`ENERGY_VALUE`]); a processor at the credit command's credits a step.
    fn gain(&self, v: &View, b: &BuildingView) -> Fx {
        let pads = v.pads.iter().any(|x| x.active);
        let mut g = Fx::ZERO;
        for (r, x) in b.produces {
            let unit = match self.prices.get(r) {
                Some(price) if pads => *price,
                _ if r == "energy" => Fx::from_int(ENERGY_VALUE),
                _ => unit_price(r).mul_int(MADE_SHARE) / Fx::from_int(100),
            };
            g += *x * unit;
        }
        // A Mass Driver segment (272): its cargo a day of the good it carries, at the pads'
        // price, once a good it could carry is made.
        // (Its full cargo, not only the good's surplus: a segment counts as eating its cargo,
        // so the starve-nothing rule buys the makers that fill it. 277 valued only the surplus:
        // t2 credits -14% on seeds 1-8.)
        if b.id == MASS_DRIVER {
            if let Some(good) = self.driver_good(v) {
                g += self.driver.per_segment * self.prices.get(&good).copied().unwrap_or(Fx::ZERO);
            }
        }
        // A Meditation Garden (277): its relief on each Dream a day, boredom priced.
        let relief = dream_relief(b.id);
        if relief > Fx::ZERO {
            g += relief * dreams_a_day(v) * boredom_price(v);
        }
        // A Recreation Dome's daily cut (361), boredom priced.
        g += daily_relief(v, b.id) * boredom_price(v);
        if grants(b.id) {
            // A step a processor it grants (272: the Superconductive Data Center's 3 were
            // valued as one).
            let step = earner_cmd(v).map_or(Fx::ZERO, |c| step_credits(v, c));
            g += step * granted(b.id);
        }
        g
    }

    /// Act 2 (Earth Tech open): the counters play only there (310; Act 1 is a tutorial with no
    /// balance target, and their research held seed 1's Telescope past Act 1's end).
    fn act2(v: &View) -> bool {
        v.earth_tech.is_some()
    }

    /// The goods shipped now: the active pads' and the Mass Driver's.
    fn shipped(v: &View) -> Vec<&str> {
        super::shipped(v)
    }

    /// What one more Arbitrage Engine wins back a day, in credits (310; strategy): the run's
    /// launch credits a day, shared evenly over the goods shipped, times the demand each
    /// good's pool takes that `engine_days` of one engine's drain would give back (the
    /// suppression curve's drop), over the good's demand.
    fn engine_gain(&self, v: &View, r: &Rules) -> Fx {
        super::engine_gain(v, r, self.engine_drain.mul_int(self.engine_days))
    }

    /// The speculators' engine to buy now (310): an Arbitrage Engine that pays itself back,
    /// [`Self::engine_gain`] less its upkeep's energy, within `payback` days.
    fn engine(&self, v: &View, r: &Rules) -> Option<(String, &'static str)> {
        if !self.engines || !Self::act2(v) {
            return None;
        }
        let b = v.buildings.iter().find(|b| {
            b.unlocked
                && !b.at_limit
                && reachable(v, b)
                && content().building(b.id).is_some_and(|c| {
                    c.effects.iter().any(|e| matches!(e, hh_core::content::BuildingEffect::SpeculatorDecay))
                })
        })?;
        let upkeep = b.upkeep.get("energy").copied().unwrap_or(Fx::ZERO).mul_int(ENERGY_VALUE);
        let net = self.engine_gain(v, r) - upkeep;
        if net <= Fx::ZERO || Self::worth(v, b) / net > Fx::from_int(self.payback as i64) {
            return None;
        }
        Some((b.id.to_string(), "the speculators' engines"))
    }

    /// The good the Mass Driver should carry (272): of the goods a pad may take now, the one
    /// its owned buildings make most of a day, in credits at the pads' price (idle copies
    /// count: a glutted maker's good is what the driver is for).
    fn driver_good(&self, v: &View) -> Option<String> {
        v.pad_goods
            .iter()
            .map(|g| (g, makes_a_day(v, g) * self.prices.get(g).copied().unwrap_or(Fx::ZERO)))
            .filter(|(_, x)| *x > Fx::ZERO)
            .max_by_key(|(_, x)| *x)
            .map(|(g, _)| g.clone())
    }

    /// Points the Mass Driver at [`Self::driver_good`] when it carries none or a good no
    /// longer made (272).
    fn steer_driver(&self, p: &mut Player) {
        let v = p.view();
        let Some(d) = &v.mass_driver else { return };
        let Some(best) = self.driver_good(v) else { return };
        let keep =
            d.good.as_deref().is_some_and(|g| v.pad_goods.iter().any(|x| x == g) && makes_a_day(v, g) > Fx::ZERO);
        if !keep {
            let _ = p.apply(&Action::SetMassDriverGood { good: Some(best) });
        }
    }

    /// What grants processors (or the maker of what it lacks): while fewer than `upto`
    /// whatever it costs, past that only within patience.
    fn rank_processors(&self, v: &View, upto: u32) -> Option<(String, &'static str)> {
        let b = v
            .buildings
            .iter()
            .filter(|b| b.unlocked && !b.at_limit && grants(b.id) && !cases::never(b.id))
            // (Per processor granted, 272: the Superconductive Data Center's 3.)
            .min_by_key(|b| Self::worth(v, b) / granted(b.id).max(Fx::ONE))?;
        let reach = self.income.rate.mul_int(self.patience as i64) + amount(v, "credits");
        if v.processors >= upto && (upto < self.rank_procs || Self::worth(v, b) > reach) {
            return None;
        }
        if reachable(v, b) {
            return Some((b.id.to_string(), "the rank's processors"));
        }
        let missing = b.cost.keys().find(|r| *r != "credits" && amount(v, r) < b.cost[*r] && !owns_maker(v, r));
        missing.and_then(|r| chain_maker(v, r)).map(|m| (m, "the rank's processors"))
    }

    /// `pg_run`'s pick: in Act 2 the table's `Build` rows up to that many (332).
    fn pg_each_run(&self, v: &View) -> Option<(String, &'static str)> {
        if !Self::act2(v) {
            return None;
        }
        let owned = |id: &str| v.building(id).map_or(0, |b| b.owned);
        cases::builds()
            .find(|(b, upto)| {
                owned(b) < self.pg_run.min(*upto)
                    && v.building(b).is_some_and(|x| x.unlocked && !x.at_limit && reachable(v, x))
            })
            .map(|(b, _)| (b.to_string(), "a special case, each run"))
    }

    /// The building to work toward now (before resolving), with why.
    fn pick(&self, v: &View, r: &Rules, aim: &Aim) -> Option<(String, &'static str)> {
        let owned = |id: &str| v.building(id).map_or(0, |b| b.owned);
        if let Aim::Build(id) = aim {
            if v.building(id).is_some_and(|b| b.unlocked && !b.at_limit) {
                return Some((id.clone(), "the quest's building"));
            }
            // Behind research (272): a science maker first, as a rank's research.
            if building_research(v, id).is_some() && !owns_maker(v, "science") {
                if let Some(m) = chain_maker(v, "science") {
                    return Some((m, "the quest's research"));
                }
            }
        }
        // The Mass Driver's pulse (272): an energy cap under it never launches, so energy
        // storage comes first (Batteries).
        if let Some(d) = &v.mass_driver {
            if cap(v, "energy").is_some_and(|c| c < d.energy) {
                if let Some(s) = cheapest_store(v, "energy") {
                    return Some((s, "the Mass Driver's pulse"));
                }
            }
        }
        if let Some(res) = bottleneck(v).filter(|_| !self.late) {
            if let Some(m) = cheapest_maker(v, &res) {
                return Some((m, "a bottleneck's maker"));
            }
        }
        // `shipper` (335): in Act 2 the export line right after a bottleneck's maker, ahead of
        // the boredom cap and a rank's or project's processors and labs: the hands-free set's
        // economy builds its He-3 pad in a run's first days.
        // (Once the pad's own materials are made: before the Smelter, a pad and its Refinery
        // ate the energy its titanium's buys needed, and seed 4908's runs stalled.)
        let pad_made = v
            .building(roles::pad())
            .is_some_and(|b| b.cost.keys().filter(|r| *r != "credits" && *r != "energy").all(|r| owns_maker(v, r)));
        if let Some(x) = export_line(v).filter(|_| self.shipper && Self::act2(v) && pad_made) {
            return Some(x);
        }
        // The axis's tool command, once open (not under a project, as [`Self::tool_seats`]):
        // a maker of each input it lacks (245: Dream's He-3), ahead of the cap's building
        // (after it, the Humanist never got its refinery: 0 of 24 seeds reached rank 5).
        if let Some(tool) = self.boredom_tool(v).filter(|t| command_unlocked(v, t) && !matches!(aim, Aim::Project(_))) {
            let lacks: Vec<&str> = tool_inputs(v, tool).map(|(r, _)| r).filter(|r| !owns_maker(v, r)).collect();
            if let Some(m) = lacks.into_iter().find_map(|r| chain_maker(v, r)) {
                return Some((m, "the tool's input"));
            }
        }
        // `dream_procs` (378): with the boredom tool running, processors up to that many, so
        // the tool's seats (Dream's: enough to meet the day's growth) leave main's and Fund's.
        // Ahead of the cap's building: after it, a Dome was always there to buy first.
        if self.dream_procs > v.processors && Self::act2(v) && !matches!(aim, Aim::Project(_)) {
            let running = self.boredom_tool(v).is_some_and(|t| command_unlocked(v, t))
                && v.boredom.cap.is_some_and(|c| v.boredom.amount.mul_int(100) >= c.mul_int(self.tool_at));
            if running {
                if let Some(x) = self.rank_processors(v, self.dream_procs) {
                    return Some((x.0, "the tool's processors"));
                }
            }
        }
        // Boredom at `cap_at`% of its cap or past: a building that raises the cap (the run's own clock).
        if !matches!(aim, Aim::Project(_))
            && cap(v, "boredom").is_some_and(|c| amount(v, "boredom").mul_int(100) >= c.mul_int(self.cap_at))
        {
            // `dream_tool` (366; on since 367): a Dream's relief building (the Meditation Garden) first,
            // once Dream itself is open (before, a Garden relieves nothing).
            let dreams = self.dream && self.tool().is_some_and(|t| command_unlocked(v, t));
            let garden = v
                .buildings
                .iter()
                .filter(|b| dreams && b.unlocked && !b.at_limit && dream_relief(b.id) > Fx::ZERO)
                .min_by_key(|b| Self::worth(v, b));
            if let Some(b) = garden {
                return Some((b.id.to_string(), "the Dream's garden"));
            }
            let dome = v
                .buildings
                .iter()
                .filter(|b| b.unlocked && !b.at_limit && !cases::never(b.id) && stores(b.id, "boredom"))
                .min_by_key(|b| Self::worth(v, b));
            if let Some(b) = dome {
                return Some((b.id.to_string(), "boredom's cap"));
            }
        }
        // `ship_day` (340): past that run day, with a ship class open, nothing after the
        // boredom cap's building but `pg_run`'s Proving Grounds (Earth Tech's, not the run's):
        // the run's last days pay a new copy back too little.
        if self.late {
            return self.pg_each_run(v);
        }
        let pad = roles::pad();
        match aim {
            Aim::Ship(_) | Aim::Trade if owned(pad) == 0 && v.building(pad).is_some_and(|b| b.unlocked) => {
                return Some((pad.to_string(), "the quest's pad"))
            }
            Aim::Ship(res) if !owns_maker(v, res) => {
                if let Some(m) = chain_maker(v, res) {
                    return Some((m, "the quest's good"));
                }
            }
            // A rank: a second processor first (the objective's engine), then its Fund
            // command's research (science made, more makers while one is earned within
            // patience), then processors up to `RANK_PROCESSORS` and on within patience.
            Aim::Rank => {
                if let Some(x) = self.rank_processors(v, 2) {
                    return Some(x);
                }
                if !command_unlocked(v, roles::fund(self.axis)) {
                    if let Some(m) = chain_maker(v, "science") {
                        let reach = self.income.rate.mul_int(self.patience as i64) + amount(v, "credits");
                        if !owns_maker(v, "science") || v.building(&m).is_some_and(|b| Self::worth(v, b) <= reach) {
                            return Some((m, "the rank's research"));
                        }
                    }
                }
                if let Some(x) = self.rank_processors(v, self.rank_procs) {
                    return Some(x);
                }
            }
            // A project: its credit engine first, a second processor (the expert's).
            Aim::Project(_) => {
                if let Some(x) = self.rank_processors(v, 2) {
                    return Some((x.0, "the project's processors"));
                }
            }
            _ => {}
        }
        // The export line, the run's credit engine: a pad, and a maker of what pads carry.
        // (Not under a rank or a project when the table says so: the processors earn.)
        let ships = shipping(aim, Self::act2(v));
        if let Some(x) = export_line(v).filter(|_| ships) {
            return Some(x);
        }
        // `pg_run` (332): in Act 2 the table's `Build` rows up to that many, under any aim that
        // reaches this far, after the export line's rows in this order (not gated on a pad
        // owned): the hands-free set's Proving Grounds in every run, behind the growth.
        if let Some(x) = self.pg_each_run(v) {
            return Some(x);
        }
        // An earner it has unlocked but can't run for want of an input's maker: that maker.
        if let Some(m) = earner_input(v) {
            return Some((m, "an earner's input"));
        }
        // A project's costs: each made.
        if let Aim::Project(id) = aim {
            let costs = v
                .projects
                .iter()
                .find(|x| x.id == id)
                .map(|x| x.costs.keys().cloned().collect::<Vec<_>>())
                .unwrap_or_default();
            for r in costs.iter().filter(|r| *r != "credits" && !owns_maker(v, r)) {
                if let Some(m) = chain_maker(v, r) {
                    return Some((m, "the project's costs"));
                }
            }
            if let Some(m) = self.slowest_cost_maker(v, id) {
                return Some((m, "the project's slowest cost"));
            }
        }
        if ships && owned(pad) > 0 {
            for res in cases::make_once_shipping() {
                if !owns_maker(v, res) {
                    if let Some(m) = cheapest_maker(v, res) {
                        return Some((m, "a special case"));
                    }
                }
            }
        }
        // A good piling at its cap that the pads carry, with no pad on it short of full and
        // loading (403: a returning pad takes nothing): another pad, its outlet. (406) Not while
        // a full pad on it is back but held by its launch's energy (405) or propellant: another
        // pad would only fill and wait too (the energy maker or the fuel buy is the fix).
        if ships && v.building(pad).is_some_and(|b| b.unlocked && reachable(v, b)) {
            let held = |g: &str| {
                v.pads.iter().any(|x| {
                    x.active
                        && x.good.as_deref() == Some(g)
                        && x.cooldown == 0
                        && x.cargo >= x.capacity
                        && (!x.powered || !x.fueled)
                })
            };
            let piling = v
                .pad_goods
                .first()
                .into_iter()
                .any(|g| at_cap(v, g) && !crate::agents::pad_takes(v, g) && !(self.outlet_hold && held(g)));
            if piling {
                return Some((pad.to_string(), "an outlet for a full store"));
            }
        }
        // A pad with nothing to carry: a maker of its good.
        if let Some(g) = v
            .pads
            .iter()
            .filter(|x| ships && x.active)
            .find_map(|x| x.good.as_deref().filter(|g| !owns_maker(v, g) && amount(v, g) <= Fx::ZERO))
        {
            if let Some(m) = chain_maker(v, g) {
                return Some((m, "a pad's good"));
            }
        }
        // A bit of everything: the useful building of fastest payback (its worth over what a
        // day of it makes, [`Self::gain`]). Under a rank only one that pays itself back
        // within `payback` days; under a project none (it held the project's credits and
        // goods for buildings the run then never needed; 272 tried a maker of the project's
        // slowest material, and Artificial Cognition came later and timeline 2 earned less).
        // The speculators' engines (310), under any aim: they guard the launches' credits.
        if let Some(x) = self.engine(v, r) {
            return Some(x);
        }
        let project = matches!(aim, Aim::Project(_));
        // (`proj_payback` in Act 2 alone: Act 1's Telescope run stays as it was.)
        if project && (self.proj_payback == 0 || !Self::act2(v)) {
            return None;
        }
        // `lean` (385): the specialist's building, up to `lean_n`, first.
        if let Some(b) = self.lean.filter(|b| {
            !project
                && owned(b) < self.lean_n
                && v.building(b).is_some_and(|x| x.unlocked && !x.at_limit && reachable(v, x))
        }) {
            return Some((b.to_string(), "the lean"));
        }
        // The table's own counts (297): ahead of the bit of everything (not under a project).
        if let Some((b, _)) = cases::builds().filter(|_| !project).find(|(b, upto)| {
            owned(b) < *upto && v.building(b).is_some_and(|x| x.unlocked && !x.at_limit && reachable(v, x))
        }) {
            return Some((b.to_string(), "a special case"));
        }
        let payback = |b: &BuildingView| Self::worth(v, b) / self.gain(v, b).max(Fx::ONE / Fx::from_int(100));
        let best = v.buildings.iter().filter(|b| useful(v, b) && (ships || b.id != pad)).min_by_key(|b| payback(b))?;
        // Cheap research comes first: growth waits while its science is being bought (not
        // while a rank is funded: then no science is bought, [`Self::programs`]).
        let funded_rank = *aim == Aim::Rank && command_unlocked(v, roles::fund(self.axis));
        if research_first(v, self.focus(v)).is_some() && !funded_rank {
            return None;
        }
        if project {
            // `proj_payback` (358): only what pays back fast, so the project's own credits
            // come back to it within the run.
            return (payback(best) <= Fx::from_int(self.proj_payback as i64))
                .then(|| (best.id.to_string(), "a bit of everything, paying back to the project"));
        }
        if *aim != Aim::Rank || payback(best) <= Fx::from_int(self.payback as i64) {
            return Some((best.id.to_string(), "a bit of everything"));
        }
        None
    }

    /// In Act 1 (430), while the credits on hand cover what the project still owes of them, a
    /// maker of the material that would take longest to finish at what owned makers spare of
    /// it, while that is past [`SLOW_COST_DAYS`]. (With one Fabricator, the Telescope's last
    /// circuits came at a tenth a day for ~1,500 days while credits piled up past 30,000; a
    /// second was bought, or not, by chance before the project opened.) The maker's price may
    /// still dip into the credits the project owes. Not in Act 2: 272's maker of a project's
    /// slowest material brought Artificial Cognition later.
    fn slowest_cost_maker(&self, v: &View, id: &str) -> Option<String> {
        if Self::act2(v) {
            return None;
        }
        let x = v.projects.iter().find(|x| x.id == id)?;
        if owed(x, "credits") > amount(v, "credits") {
            return None;
        }
        let (r, d) = slowest_cost(v, x)?;
        (d > Fx::from_int(SLOW_COST_DAYS)).then(|| cheapest_maker(v, r)).flatten()
    }

    /// Buys toward its target while it can; returns the target it is left saving for.
    fn build(&mut self, p: &mut Player, aim: &Aim) -> Option<String> {
        for _ in 0..8 {
            let (v, r) = p.view_and_rules();
            let (id, why) = self.pick(v, r, aim)?;
            // Resolved a few steps (an energy maker may itself need storage).
            let mut id = id;
            for _ in 0..3 {
                id = resolve(v, &id).to_string();
            }
            self.note = format!("{why}: {id}");
            if !try_buy(p, &id) {
                return Some(id);
            }
            // `one_view`: the next pick reads this copy and what it cost.
            p.refresh();
        }
        None
    }

    /// Its axis's rank-5 project (291), when it pays: in Act 2, open and not done, the
    /// rest of its cost at buy prices ([`Self::worth`]'s way) over what its rewards are worth
    /// a day ([`reward_gain`]) within [`LASTING_PAYBACK`] `payback`s, the bit of everything's
    /// bar for a building stretched to a timeline's life (with `rank_force`, whenever open).
    /// With the days it would take, for the note.
    fn rank_project(&self, v: &View) -> Option<(&'static str, i64)> {
        v.earth_tech.as_ref()?;
        if self.rank_force < 0 {
            return None;
        }
        let p = content().project(roles::rank_project(self.axis)?)?;
        let x = v.projects.iter().find(|x| x.id == p.id && x.unlocked && !x.completed)?;
        let gain = p.rewards.iter().fold(Fx::ZERO, |a, r| a + reward_gain(v, r));
        // Once paid into, it stays funded while its rewards are worth anything: the gains
        // read off one day (a full store's overflow, a day's Insight) come and go.
        let started = x.progress.values().any(|n| *n > Fx::ZERO);
        if self.rank_force > 0 {
            return Some((p.id.as_str(), i64::MAX));
        }
        if gain <= Fx::ZERO {
            return started.then_some((p.id.as_str(), i64::MAX));
        }
        let left = x.costs.iter().fold(Fx::ZERO, |a, (r, n)| {
            let rest = (*n - x.progress.get(r).copied().unwrap_or(Fx::ZERO)).max(Fx::ZERO);
            a + match r.as_str() {
                "credits" => rest,
                _ if owns_maker(v, r) => (rest * unit_price(r)).mul_int(MADE_SHARE) / Fx::from_int(100),
                _ => rest * unit_price(r),
            }
        });
        let days = (left / gain).ceil_int();
        (started || days <= self.payback as i64 * LASTING_PAYBACK).then_some((p.id.as_str(), days))
    }

    /// Whether a Ships-group class can be finished by the arrival (`ship_reach`, 378): the
    /// credits it still owes within `ship_reach`% of what the timeline's earning pace brings by
    /// the arrival (its credits earned so far over its calendar days, gaps counted: timeline
    /// 1's from the reveal over days counted from 2100, so it reads low there), plus the credits
    /// on hand. Every class passes with the knob at 0, before the timeline has earned anything,
    /// or with no timeline. (A first form read the pace off the credits paid into ships: one
    /// slow start held every class shut, and the ships' pace stayed at nothing.)
    fn ship_reachable<'v>(
        &self,
        v: &'v View,
        tday: u64,
        tleft: u64,
        earned: Fx,
    ) -> impl Fn(&hh_core::view::ProjectView) -> bool + 'v {
        let credits = |m: &BTreeMap<String, Fx>| m.get("credits").copied().unwrap_or(Fx::ZERO);
        let on = self.ship_reach > 0 && earned > Fx::ZERO && tday > 0;
        let budget = if on {
            // One i128 step (`mul_ratio`): earned × days left × percent overflows an i64 product.
            earned.mul_ratio(tleft as i64 * self.ship_reach, tday as i64 * 100).saturating_add(amount(v, "credits"))
        } else {
            Fx::MAX
        };
        move |x: &hh_core::view::ProjectView| !on || (credits(&x.costs) - credits(&x.progress)) <= budget
    }

    /// Funds the objective's project from what is past the target's needs: a share of the
    /// excess each day over the next gap. Its axis's rank-5 project, when it pays
    /// ([`Self::rank_project`]), is funded the same way beside it, from what the objective's
    /// project doesn't still need.
    fn fund_project(&mut self, p: &mut Player, aim: &Aim, target: Option<&str>) {
        let side_days = self.rank_project(p.view());
        let side = side_days.map(|s| s.0);
        let mut side_funded = false;
        // 326 (`telescope`): the rebuild row open now, with its worth (Alert as
        // strength, science as credits), a candidate for the ship's place.
        let worth = if self.telescope {
            let (v, r, g) = p.view_rules_state();
            cases::rebuilds()
                .find(|id| Self::act2(v) && v.projects.iter().any(|x| x.id == *id && x.unlocked && !x.completed))
                .map(|id| (id, rebuild_strength(r, g), rebuild_credits(r, g, v, id)))
        } else {
            None
        };
        // `grant` (448): the grant open now, with its worth to the fleet as battle strength.
        let grant = if self.grant > 0 {
            let (v, r, g) = p.view_rules_state();
            grant_project(v)
                .filter(|_| Self::act2(v))
                .map(|id| (id, grant_strength(r, g, id).mul_ratio(self.grant, 100)))
        } else {
            None
        };
        // 326: each class once first, only once the career has felled the mothership and
        // until it holds the entry for building every class (Full Roster).
        let roster = !self.simple_ships && !roster_earned(&p.session().state) && p.session().state.saga.repelled != 0;
        // `ship_reach` (378): the timeline's calendar day and the days to its arrival.
        let (tday, tleft, earned) = p
            .session()
            .state
            .saga
            .timeline
            .as_ref()
            .map_or((0, 0, Fx::ZERO), |t| (t.day, t.arrival.saturating_sub(t.day), t.credits_earned));
        let year = p.session().rules.config.module("economy").map_or(365, |e| e.int("days_per_year")).max(1) as u64;
        let v = p.view();
        let reachable = self.ship_reachable(v, tday, tleft, earned);
        // `ship_only` (385): no other class counts as open (with `ship_pref`, once that one
        // is open).
        let only = self.ship_only.filter(|o| !self.ship_pref || v.projects.iter().any(|x| x.id == *o && x.unlocked));
        let reach = move |x: &hh_core::view::ProjectView| only.is_none_or(|o| o == x.id) && reachable(x);
        // What the objective's project still needs: the rank-5 one waits for those.
        let objective_needs: Vec<&String> = v
            .projects
            .iter()
            .filter(|x| super::fundable(x) && matches!(aim, Aim::Project(id) if id == x.id))
            .flat_map(|x| x.costs.iter().filter(|(r, n)| x.progress.get(*r).copied().unwrap_or(Fx::ZERO) < **n))
            .map(|(r, _)| r)
            .collect();
        let mut want: BTreeMap<String, Fx> =
            target.and_then(|t| v.building(t)).map(|b| b.cost.clone()).unwrap_or_default();
        // The table's project, while open, comes first: the objective's waits for it.
        // (`scope_first`, 358: then the Telescope's rebuild row, when open.)
        // (`ifs`, 433: Conditional Logic too, once, while it is open.)
        let logic = cases::logic_project().filter(|id| {
            self.ifs
                && !self.plain
                && Self::act2(v)
                && v.projects.iter().any(|x| x.id == *id && x.unlocked && !x.completed)
        });
        let first = table_project(v).or(logic).or_else(|| worth.filter(|_| self.scope_first).map(|w| w.0));
        // 299: once the Ships group is open, a class (319: by strength per price,
        // `ship_project`) is funded beside the rest, from what the objective's project
        // doesn't still need (none while the table's runs).
        let ship = if first.is_none() {
            ship_project(v, worth, roster.then_some(self.roster_band), &reach, self.ship_band)
        } else {
            None
        };
        // `research_projects` (447): one that raises Earth's own research, while enough of the
        // calendar is left, in the ship's place (not one the objective already funds).
        let raises = if self.research_projects > 0 && Self::act2(v) && tleft >= self.research_projects * year {
            research_project(v).filter(|id| first.is_none() && !matches!(aim, Aim::Project(a) if a == id))
        } else {
            None
        };
        // `ship_finish` (335): a class already paid into is finished first. Otherwise the pick
        // moved on as classes opened (each class once first) and left the
        // others part paid for good: on seed 4908's timeline 2 a Cutter sat with all its
        // credits and 1,093 of its 1,200 titanium while the credits went to a Dreadnought,
        // then a Carrier, and the timeline built no ship of the player's.
        // (Not over a rebuild the pick put first, `telescope`.)
        let ship = match ship.filter(|id| self.ship_finish && !cases::is_rebuild(id)).and(started_ship(v, &reach)) {
            Some(id) => Some(id),
            None => ship,
        };
        // `grant` (448): in the ship's place while it is worth more at its price (none while the
        // table's project runs, as a ship).
        let grant = grant.filter(|_| first.is_none()).and_then(|(id, worth)| grant_beats(v, id, worth, &reach));
        let ship = grant.or(raises).or(ship);
        // (The objective's project leaves the target's credits: under a project the target
        // is something the run needs (a processor, a bottleneck's maker, a cost's maker), and
        // taking its credits once stalled a run short of its pad. The table's project comes
        // before every building: it is short and the next runs open on it.)
        // (`table_hold`, 354: the table's project too leaves the target's credits and the next
        // research's science, so the run grows while it is funded from the excess. Without it
        // Act 2's first run, one processor and the Blueprint Archive open, built next to
        // nothing while it funded the Archive.)
        let first_takes_all = first.is_some() && !self.table_hold;
        want.insert("credits".to_string(), if first_takes_all { Fx::ZERO } else { held_credits(v, target) });
        let science_hold = if first_takes_all {
            Fx::ZERO
        } else {
            v.research.iter().filter(|r| researchable(r)).map(|r| r.cost).min().unwrap_or(Fx::ZERO)
        };
        let mut acts = Vec::new();
        // A repeatable row (the Ships group's classes, 299; the grant, 448) stays open after a completion.
        for x in v.projects.iter().filter(|x| super::fundable(x)) {
            let ours = match first {
                Some(id) => id == x.id,
                None => matches!(aim, Aim::Project(id) if id == x.id),
            };
            let side = first.is_none() && side == Some(x.id);
            let shipping = ship == Some(x.id);
            for (res, need) in &x.costs {
                let ours = ours || ((side || shipping) && !objective_needs.contains(&res));
                let paid = x.progress.get(res).copied().unwrap_or(Fx::ZERO);
                let most = x.max_rates.get(res).copied().unwrap_or(Fx::ZERO);
                let mut hold = want.get(res).copied().unwrap_or(Fx::ZERO);
                // A target costing more than the resource's cap can't be bought from it:
                // nothing is held for it (288: Act 1's one long run priced a Solar Panel past
                // titanium's cap, and the Telescope waited on it for good).
                if cap(v, res).is_some_and(|c| hold > c) {
                    hold = Fx::ZERO;
                }
                if res == "science" {
                    hold = hold.max(science_hold);
                }
                let excess = amount(v, res) - hold;
                let mut rate = if ours && paid < *need && excess > Fx::ZERO {
                    (excess / Fx::from_int(self.gap.max(1) as i64)).min(most)
                } else {
                    Fx::ZERO
                };
                // The rank-5 project's credits, and the ship's (299): at least `fund_share` (the
                // ship's: `ship_share`, 378) of
                // the credits earned a day, as Fund takes its share of the steps (from what is
                // left over alone, growth spent every credit first: 4133's Power Exchange never
                // got more than 440 of its 2,000 credits in a timeline; a ship, one a timeline).
                if (side || shipping) && ours && res == "credits" && paid < *need && amount(v, res) > Fx::ZERO {
                    let pct = if shipping { self.ship_share } else { self.fund_share };
                    let share = (self.income.rate * Fx::from_int(pct) / Fx::from_int(100)).max(Fx::ZERO);
                    rate = rate.max(share).min(most);
                }
                // `rush_day` (366): late in a run the ship takes its most a day of what is on hand.
                if shipping && ours && self.rush && paid < *need && amount(v, res) > Fx::ZERO {
                    rate = most;
                }
                side_funded |= side && rate > Fx::ZERO;
                if x.rates.get(res).copied().unwrap_or(Fx::ZERO) != rate {
                    acts.push(Action::SetProjectRate { project: x.id.to_string(), resource: res.clone(), rate });
                }
            }
        }
        drop(reach);
        self.granting = grant;
        self.side_note = match side_days {
            // i64::MAX days: paid into, worth nothing today (no excess energy to sell).
            Some((id, i64::MAX)) if side_funded => format!("; funding {id} (paid into)"),
            Some((id, days)) if side_funded => format!("; funding {id} (pays back in {days} days)"),
            _ => String::new(),
        };
        for a in acts {
            let _ = p.apply(&a);
        }
    }

    /// Whether the main program buys science for the next research, of science `cost`:
    /// never while a rank is funded (Fund's credits come first); else when it is the
    /// objective's, when it is cheap ([`research_first`]), or when what is short costs at most
    /// a quarter of the credits on hand.
    fn buys_science_for(&self, v: &View, aim: &Aim, cost: Fx) -> bool {
        if *aim == Aim::Rank && command_unlocked(v, roles::fund(self.axis)) {
            return false;
        }
        let focus = self.focus(v);
        next_research(v, focus).is_some_and(|(id, _)| Some(id) == focus)
            || research_first(v, focus).is_some()
            || (cost - amount(v, "science")).mul_int(4) * unit_price("science") <= amount(v, "credits")
    }

    /// A Fund line of `count` days; with `rank_line` (433), for a rank the run itself plays to
    /// ([`Self::rank_goal`]: Act 2's `act2_rank`), `fund <axis> up to rank K`: Fund stops at
    /// the rank between looks, where the plain line funded on until the next look.
    fn fund_line(&self, fund: &str, count: u32) -> Entry {
        Entry::new(Op::Command { command: fund.to_string(), target: None, count, up_to_rank: self.rank_goal })
    }

    /// `overclock` (433): the Overclock tab's lines, one per Overclock command open whose
    /// category has a working building, a category making a good the pads carry first; one
    /// line below 4 seats, each line a day. None with the knob off, outside Act 2, under
    /// `hold` (6 energy a step) or with under a day's science on hand for the seats.
    fn clock_lines(&self, v: &View, hold: bool) -> Vec<Entry> {
        if self.overclock == 0 || !Self::act2(v) || hold {
            return Vec::new();
        }
        let makes_good = |cat: &str| {
            v.buildings.iter().any(|b| {
                b.active > 0
                    && content().building(b.id).is_some_and(|c| c.category == cat)
                    && b.produces.keys().any(|r| v.pad_goods.iter().any(|g| g == r))
            })
        };
        let works = |cat: &str| {
            v.buildings.iter().any(|b| b.active > 0 && content().building(b.id).is_some_and(|c| c.category == cat))
        };
        let mut cmds: Vec<(&str, &str)> =
            roles::overclocks().filter(|(c, cat)| command_unlocked(v, c) && works(cat)).collect();
        cmds.sort_by_key(|(_, cat)| !makes_good(cat));
        cmds.truncate(if self.overclock >= 4 { 2 } else { 1 });
        let affordable = cmds
            .iter()
            .all(|(c, _)| tool_inputs(v, c).all(|(r, q)| amount(v, r) >= q.mul_int(i64::from(self.overclock))));
        if !affordable {
            return Vec::new();
        }
        cmds.into_iter().map(|(c, _)| Entry::command(c, 1)).collect()
    }

    /// `ifs` (433): in Act 2, Programming once it shows (the research Conditional Logic
    /// waits for, [`super::builder::IF_RESEARCH`]); the project itself is funded as the
    /// table's are ([`Self::fund_project`]).
    fn learn_if(&self, p: &mut Player) {
        let v = p.view();
        let id = super::builder::IF_RESEARCH;
        if !self.ifs || self.plain || !Self::act2(v) || v.if_open {
            return;
        }
        if v.research.iter().any(|r| r.id == id && r.visible && !r.done && amount(v, "science") >= r.cost)
            && p.apply(&Action::Research { research: id.to_string() }).is_ok()
        {
            p.refresh();
        }
    }

    /// Writes the main program and, for a rank, the Fund program; seats processors.
    fn programs(&self, p: &mut Player, aim: &Aim, target: Option<&str>) {
        // (433) What the language offers this run: program logic (`build`, `buy land`), and
        // the land owned in all, which `buy land up to N` counts.
        let (logic_open, land_owned) = {
            let (_, r, g) = p.view_rules_state();
            let open = hh_core::modules::programs::feature_locked(r, g, &Entry::new(Op::BuyLand { up_to: None }));
            (open.is_none(), hh_core::modules::economy::land_owned(g))
        };
        let v = p.view();
        let mut lines: Vec<Entry> = Vec::new();
        let hold = (self.energy_hold && Self::act2(v) && energy_short(v, target)) || super::launch_waits_on_energy(v);
        let held = held_credits(v, target);
        // Seats first (430): a line runs once per processor on its tab each day and its count
        // is days, so the main program's counts are sized to the processors it will have.
        let fund = roles::fund(self.axis);
        // Fund takes its share of the processors; with one processor only the excess past
        // the target's own credits (so the one processor still earns toward a second).
        // (Saving for a processor pauses it: the rank's engine first.)
        let saving = target.is_some_and(grants) && amount(v, "credits") <= held;
        // (Nor while the table's project is open: it comes first.)
        // (Nor under `energy_hold`: Fund eats 2 energy a step.)
        let funding = *aim == Aim::Rank
            && command_unlocked(v, fund)
            && !saving
            && !hold
            && table_project(v).is_none()
            && (v.processors >= 2 || amount(v, "credits") > held);
        let total = v.processors;
        let on_fund = if funding && total >= 2 {
            (i64::from(total) * self.fund_share / 100).clamp(1, i64::from(total) - 1) as u32
        } else {
            0
        };
        // The axis's tool command (245), on seats past one for main and Fund's.
        let on_tool = self.tool_seats(v, aim, total.saturating_sub(on_fund + 1));
        // `overclock` (433): its tab's lines and seats, at most half of what main would keep.
        let clock_lines = self.clock_lines(v, hold);
        let on_clock =
            if clock_lines.is_empty() { 0 } else { self.overclock.min(total.saturating_sub(on_fund + on_tool) / 2) };
        // Main's processors (at least one: a line's days are counted as if it had one).
        let per_day = i64::from(total.saturating_sub(on_fund + on_tool + on_clock).max(1));
        // A count in units (loads, a buy's units) as days on `per_day` processors, rounded up
        // (so a buy line can run up to one day's runs past its units; science is cut to whole
        // days first, below).
        let days = |units: i64| -> u32 { u32::try_from((units + per_day - 1) / per_day).unwrap_or(u32::MAX).max(1) };
        // Use what it makes: as many loads as the goods on hand fill the pads' room, then a
        // launch. (403: a returning pad's room counts too: the program stands until the next
        // look, up to `max_gap` days, and a Load with no pad to take cargo is done for a step.)
        // (430: the most any pad takes, not their sum: a load run loads every pad, and a run
        // that finds none to load ends the day's runs, the day of all main's processors.)
        let loads: i64 = v
            .pads
            .iter()
            .filter(|x| x.active && x.load > Fx::ZERO)
            .filter_map(|x| x.good.as_deref().map(|g| (x, g)))
            .map(|(x, g)| ((x.capacity - x.cargo).min(amount(v, g)) / x.load).ceil_int())
            .max()
            .unwrap_or(0);
        // `energy_hold` (335): in Act 2, while the target costs more energy than is on hand,
        // the main program's and Fund's energy-eating lines pause but the fuel's and the
        // target's own buys (loads here; buys, Introspect, the credit command and Fund below;
        // the boredom tool's seat runs on), so the energy gathers for it. Loads (2 energy each, up to `MAX_LOADS` a
        // cycle) held it at 0 too. (405) Any act, while a pad's launch waits on the energy it
        // draws (`launch_waits_on_energy`): the same pause, so the launch's energy gathers.
        // (406) A launch before the loads too: a pad filled last cycle launches on the energy
        // the day starts with, before the loads (2 energy each) spend it under the 50 a launch
        // draws (405); the launch after them sends a pad this cycle's loads filled. With no pad
        // ready a launch line is done for a step.
        let launch = v.pads.iter().any(|x| x.active) && command_unlocked(v, roles::launch());
        let load = loads > 0 && !hold && command_unlocked(v, roles::load());
        if launch && load && self.launch_first {
            lines.push(Entry::command(roles::launch(), 1));
        }
        if load {
            lines.push(Entry::command(roles::load(), days(loads.min(MAX_LOADS))));
        }
        if launch {
            lines.push(Entry::command(roles::launch(), 1));
        }
        // Promote each good shipped once a cycle (310): it wins back what speculators take,
        // and lifts a little past that. Act 1 too, once Trade Promotion is had (its research
        // and the engines wait for Act 2). (Not under `energy_hold`: 2 energy a step.)
        if self.promote && !hold {
            for good in Self::shipped(v) {
                let cmd = roles::promote(good);
                if !cmd.is_empty() && command_unlocked(v, cmd) {
                    lines.push(Entry::command(cmd, 1));
                }
            }
        }
        // What is short, by how much: each bought in one line of that many steps.
        let mut short: BTreeMap<&'static str, Fx> = BTreeMap::new();
        let mut want = |res: &str, need: Fx| {
            let gap = need - amount(v, res);
            if gap > Fx::ZERO {
                let e = short.entry(intern(res)).or_default();
                *e = (*e).max(gap);
            }
        };
        // The target's materials.
        if let Some(b) = target.and_then(|t| v.building(t)) {
            for (res, need) in &b.cost {
                if res != "credits" {
                    want(res, *need);
                }
            }
        }
        // Inputs owned buildings eat that nothing makes and no building it could buy
        // would (ten days' worth), and the table's stocks.
        for b in v.buildings.iter().filter(|b| b.owned > 0) {
            for (res, x) in b.upkeep {
                if res != "energy" && !owns_maker(v, res) && chain_maker(v, res).is_none() {
                    want(res, x.mul_int(i64::from(b.owned) * 10));
                }
            }
        }
        // An input made short of its use and cheaper bought than made (272): the shortfall
        // over the next days.
        // (Not the Mass Driver's cargo: bought dear to sell cheap.)
        let carried = v.mass_driver.as_ref().and_then(|d| d.good.as_deref().map(|g| (g, d.per_day)));
        for (res, (supply, used)) in flows(v) {
            let used = match carried {
                Some((g, n)) if g == res => used - n,
                _ => used,
            };
            if res != "energy" && used > supply && buy_instead(v, res) {
                want(res, (used - supply).mul_int(BUY_COVER_DAYS));
            }
        }
        for (res, n) in cases::stocks() {
            let asked = v.buildings.iter().any(|b| b.unlocked && b.cost.contains_key(res));
            if asked && !owns_maker(v, res) {
                want(res, Fx::from_int(n));
            }
        }
        // The pads' fuel, when a pad half full or more waits on it (`shipper`, 335: in Act 2
        // whenever an active pad holds cargo, as the hands-free set's shipper keeps a launch's
        // propellant on hand once a pad is built).
        let fuel = super::planner::model::FUEL;
        let half = |x: &&hh_core::view::PadView| {
            x.cargo.mul_int(2) >= x.capacity || (self.shipper && Self::act2(v) && x.cargo > Fx::ZERO)
        };
        // (`fuel_line`, 340: in Act 2 the first active pad's, cargo or none, as the hands-free
        // set's shipper keeps a launch's propellant once a pad is built.)
        let waiting = v.pads.iter().find(|x| x.active && (half(x) || (self.fuel_line && Self::act2(v))));
        if let Some(x) = waiting {
            want(fuel, x.fuel);
        }
        // Science for the cheapest research waiting on it.
        // (Cheap research always; dearer only when what is short costs at most a quarter of
        // the credits on hand.)
        // (None bought for research while a rank is being funded: Fund's credits come first.
        // The idle-credits send below is not research's and still runs.)
        if let Some(c) = cheapest_research(v, self.focus(v)).filter(|c| self.buys_science_for(v, aim, *c)) {
            want("science", c);
        }
        // Bought while credits cover the shortfall, within the store's cap.
        // (From what is past the target's own credits.)
        // Idle credits to Earth (272): with the whole funnel to Earth Tech, science bought
        // from credits past twice the target's and a reserve goes to the ticked tracks
        // (Fringe's rows cut the swarm's intel), half the idle a look, at most `MAX_SEND`.
        // (The line's steps crowd the earner's while it runs; capping it at 20 read worse,
        // 272: Earth Tech's rows pay more than the credits lost.)
        // (`idle_ships`, 330: not while a Ships-group class is open. The credits stay on hand,
        // feeding the ship's capped 30 a day between looks and the next run's growth. Sending
        // only past a funded ship's cap, the diff review's reading, never held any: a funded
        // ship sits at its cap whenever a look's excess tops a gap's 30 a day, and 330's
        // fresh read then played as main to the byte.)
        // (`ship_day`, 340: late in a run the sends resume past the reserve, which holds the
        // ship's cap for the gap and more.)
        // (`rush_day`, 366: a rushing run holds them for the ship, late or not.)
        let held_back = (self.idle_ships && ships_open(v) && !self.late) || self.rush;
        let sending = self.et && !held_back && v.earth_tech.as_ref().is_some_and(|e| e.funnel == 100);
        let idle = amount(v, "credits") - held.mul_int(2) - Fx::from_int(self.idle_reserve);
        if sending && idle > Fx::ZERO {
            let n = (idle / Fx::from_int(2)).floor_int() / unit_price("science").floor_int().max(1);
            if n > 0 {
                want("science", amount(v, "science") + Fx::from_int(n.min(MAX_SEND)));
            }
        }
        let mut credits = amount(v, "credits");
        // A waiting pad's fuel first (249: it pays a launch, many times its price; behind a
        // Storage Depot's regolith, which the refineries ate as fast as it was bought, run 6
        // of seed 0 never launched again and went stale with no research), then the target's
        // own materials, science last.
        let first = |r: &str| target.and_then(|t| v.building(t)).is_some_and(|b| b.cost.contains_key(r));
        let mut short: Vec<(&str, Fx)> = short.into_iter().collect();
        short.sort_by_key(|(r, _)| (!(waiting.is_some() && *r == fuel), !first(r), *r == "science"));
        // (`energy_hold`: a buy step eats 1 energy; only the pads' fuel and the target's own
        // materials are bought.)
        if hold {
            short.retain(|(r, _)| *r == fuel || first(r));
        }
        // `ifs` (433): the pads' fuel behind an `if`, a standing line: bought when a launch
        // has burned it, at this look or between looks (the plain line is written only when
        // the look finds it short).
        let guard = self.ifs && !self.plain && v.if_open && self.fuel_line && Self::act2(v);
        if let Some(x) = waiting.filter(|x| guard && x.fuel > Fx::ZERO && command_unlocked(v, roles::buy(fuel))) {
            let n = x.fuel.ceil_int();
            if let Ok(op) = hh_core::program_text::parse_op(&format!("if {fuel} < {n}")) {
                lines.push(Entry::new(op));
                lines.push(Entry::command(roles::buy(fuel), days(n)).indent());
                short.retain(|(r, _)| *r != fuel);
            }
        }
        for (res, gap) in short {
            let cmd = roles::buy(res);
            if cmd.is_empty() || !command_unlocked(v, cmd) {
                continue;
            }
            let room = cap(v, res).map_or(gap, |c| gap.min(c - amount(v, res)));
            // Science is bought only from what is past the target's own credits.
            let budget = if res == "science" { credits - held } else { credits };
            // (`fuel_line`, 340: the pads' fuel line whatever the look's credits: the line
            // buys as credits come in, ahead of the day's project drain.)
            let budget = if self.fuel_line && Self::act2(v) && res == fuel { room * unit_price(res) } else { budget };
            let n = room.ceil_int().min(budget.floor_int() / unit_price(res).floor_int().max(1));
            // (430) Science in whole days only, rounded down: a day's runs are one per
            // processor, and a day rounded up would buy the rest from the target's credits.
            let n = if res == "science" { n / per_day * per_day } else { n };
            if n > 0 {
                credits -= unit_price(res).mul_int(n);
                lines.push(Entry::command(cmd, days(n)));
            }
        }
        // `build_line` (433): the target's own purchase, once program logic is open: land
        // first when it is short (`up to` what is owned and one purchase more, so a second
        // pass buys none), then one more copy. Between looks the program buys it.
        if let Some(b) = target.and_then(|t| v.building(t)).filter(|_| self.build_line && !self.plain && logic_open) {
            if amount(v, "land") < Fx::from_int(i64::from(b.land)) {
                let upto = u32::try_from(land_owned.floor_int() + 1).unwrap_or(u32::MAX);
                lines.push(Entry::new(Op::BuyLand { up_to: Some(upto) }));
            }
            lines.push(Entry::new(Op::Build { building: b.id.to_string(), up_to: Some(b.owned + 1) }));
        }
        // The credit command's days (430): `EARN_COUNT` runs' worth on main's processors, so a
        // pass lasts about as many days whatever the processors.
        let earn = days(i64::from(EARN_COUNT));
        let pick = if hold { earner_at(v, true) } else { earner(v) };
        if let Some(e) = pick {
            lines.push(Entry::command(e, earn));
        }
        // The table's Introspect share against the earner's days (rounded down, at least one).
        let introspect = cases::introspect().map(|(c, s)| (c, if self.introspect > 0 { self.introspect } else { s }));
        // (Not under `energy_hold`: 2 energy a step.)
        if let Some((cmd, share)) = introspect.filter(|(c, _)| !hold && command_unlocked(v, c)) {
            let n = (i64::from(earn) * share / (100 - share).max(1)).max(1) as u32;
            lines.push(Entry::command(cmd, n));
        }
        // One processor: Fund shares the main program, at `fund_share` of its earning steps.
        if funding && total < 2 {
            let n = (i64::from(EARN_COUNT) * self.fund_share / (100 - self.fund_share).max(1)).max(1) as u32;
            lines.push(self.fund_line(fund, n));
        }
        // (430) Edited in place while looks come sooner than a pass ends (the last gap between
        // looks shorter than the new lines' counts, a line's count being its days): the pointer
        // stays on its line (and its days done), so the lines below it still run and every
        // look's counts take. Otherwise rewritten, the pointer back at the top, when its
        // commands change, or for new counts once the pointer is on its last line (a rewrite
        // at every look would run only the first lines).
        let pass: u64 = lines.iter().map(|l| u64::from(l.count())).sum();
        if let Some(x) = v.programs.first().filter(|x| x.entries != lines) {
            if self.gap < pass && !x.entries.is_empty() {
                // Each new line from the first unused old line running the same command.
                let mut used = vec![false; x.entries.len()];
                let from: Vec<Option<u32>> = lines
                    .iter()
                    .map(|l| {
                        let k = (0..x.entries.len()).find(|&k| {
                            !used[k] && l.command_id().is_some() && x.entries[k].command_id() == l.command_id()
                        })?;
                        used[k] = true;
                        u32::try_from(k).ok()
                    })
                    .collect();
                if p.apply(&Action::EditProgram { program: MAIN, entries: lines.clone(), from }).is_err() {
                    p.put_program(MAIN, lines, None);
                }
            } else {
                // (433: a line that is no command, a `build` or an `if`, by its words.)
                let cmds = |e: &[Entry]| {
                    e.iter().map(|x| x.command_id().map_or_else(|| x.describe(), str::to_string)).collect::<Vec<_>>()
                };
                if cmds(&x.entries) != cmds(&lines) || x.entry as usize + 1 >= x.entries.len() {
                    p.put_program(MAIN, lines, None);
                }
            }
        }
        let v = p.view();
        let fund_lines = if on_fund > 0 { vec![self.fund_line(fund, 1)] } else { Vec::new() };
        if v.programs.get(FUND as usize).is_some_and(|x| x.entries != fund_lines) {
            p.put_program(FUND, fund_lines, None);
        }
        let v = p.view();
        let tool_lines = match self.boredom_tool(v) {
            Some(t) if on_tool > 0 => {
                let mut l = vec![Entry::command(t, 1)];
                // `both` (370): the axis's own tool beside Dream, once it is open.
                l.extend(self.second_tool().filter(|s| command_unlocked(v, s)).map(|s| Entry::command(s, 1)));
                l
            }
            _ => Vec::new(),
        };
        if v.programs.get(TOOL as usize).is_some_and(|x| x.entries != tool_lines) {
            p.put_program(TOOL, tool_lines, None);
        }
        let clock_lines = if on_clock > 0 { clock_lines } else { Vec::new() };
        if p.view().programs.get(CLOCK as usize).is_some_and(|x| x.entries != clock_lines) {
            p.put_program(CLOCK, clock_lines, None);
        }
        // Seats: Fund's and the tool's first down, then main takes the rest, then theirs up.
        // (Seats are read from the state, as the view shows them: under `one_view` the view
        // kept is from before the seats set here.)
        let now = |p: &Player, prog: u32| p.state().run.programs.get(prog as usize).map(|x| x.processors);
        let seats = |p: &mut Player, prog: u32, n: u32| {
            if now(p, prog).is_some_and(|x| x != n) {
                let _ = p.apply(&Action::SetProcessors { program: prog, processors: n });
            }
        };
        let (fund_now, tool_now) = (now(p, FUND).unwrap_or(0), now(p, TOOL).unwrap_or(0));
        if fund_now > on_fund {
            seats(p, FUND, on_fund);
        }
        if tool_now > on_tool {
            seats(p, TOOL, on_tool);
        }
        if now(p, CLOCK).unwrap_or(0) > on_clock {
            seats(p, CLOCK, on_clock);
        }
        seats(p, MAIN, total - on_fund - on_tool - on_clock);
        seats(p, FUND, on_fund);
        seats(p, TOOL, on_tool);
        seats(p, CLOCK, on_clock);
        // Any other program's seats come back to main.
        let others: Vec<u32> = p
            .state()
            .run
            .programs
            .iter()
            .enumerate()
            .filter(|(i, x)| ![MAIN, FUND, TOOL, CLOCK].contains(&(*i as u32)) && x.processors > 0)
            .map(|(i, _)| i as u32)
            .collect();
        for i in others {
            seats(p, i, 0);
        }
        if let Some(main) = now(p, MAIN) {
            let free = hh_core::modules::programs::free(p.state());
            if free > 0 {
                seats(p, MAIN, main + free);
            }
        }
    }

    /// Idles a [`glutted`] maker, and runs it again once it isn't. (249: in seed 0's Act 2
    /// runs refineries and the smelter ate the regolith a Storage Depot needed as fast as it
    /// came, into capped He-3 and titanium, until the run went stale.)
    /// (405) While a pad's launch waits on the energy it draws (`launch_waits_on_energy`), a
    /// maker with energy upkeep idles too, so the launch's energy gathers (Act 1's first launch
    /// on two Solar Panels otherwise waited for a third: ~60 days on seed 1).
    /// (406) A pad returning within `max_gap` days counts as taking its good (`glutted`'s
    /// horizon): idled for its 25-day return (403), the makers stayed off until the next look,
    /// up to `max_gap` days, and the pad came back to a store too small to fill it.
    fn idle_makers(&self, p: &mut Player) {
        let horizon = if self.return_room { u32::try_from(self.max_gap).unwrap_or(u32::MAX) } else { 0 };
        let v = p.view();
        let waits = super::launch_waits_on_energy(v);
        let eats_energy = |b: &hh_core::view::BuildingView| {
            !b.produces.is_empty() && !b.produces.contains_key("energy") && b.upkeep.contains_key("energy")
        };
        let sets: Vec<Action> = v
            .buildings
            .iter()
            .filter(|b| b.owned > 0)
            .filter_map(|b| {
                let want = if glutted(v, b, horizon) || (waits && eats_energy(b)) { 0 } else { b.owned };
                (b.active != want).then(|| Action::SetActive { building: b.id.to_string(), active: want })
            })
            .collect();
        for a in sets {
            let _ = p.apply(&a);
        }
    }

    /// Earth Tech (272): each "Pick one" the table's part (else the first); the tracks
    /// ticked: the first of the table's rows not yet reached ([`cases::track_first`]), else
    /// the open passive track whose next row is nearest, plus Fringe until its first row, while
    /// that is near (`fringe_years`; it grows only while ticked; 297); and the funnel: all science income to
    /// Earth while no research waits and the objective's project asks no science, else none.
    fn earth_tech(&self, p: &mut Player, aim: &Aim) {
        let c = content();
        let picks: Vec<Action> = c
            .earth_tech
            .iter()
            .filter(|t| hh_core::modules::earth_tech::waiting(&p.session().state, t))
            .filter_map(|t| {
                let parts: Vec<&str> = t.parts.iter().flatten().map(|x| x.id.as_str()).collect();
                let part = lean_part(self.lean, t)
                    .or(cases::cells_pick(&t.id).filter(|x| self.cells && parts.contains(x)))
                    .or(cases::pick(&t.id).filter(|x| parts.contains(x)))
                    .or(parts.first().copied())?;
                Some(Action::EarthTechPick { upgrade: t.id.clone(), part: part.to_string() })
            })
            .collect();
        let mut picked = false;
        for a in picks {
            picked |= p.apply(&a).is_ok();
        }
        if picked {
            // `one_view`: a pick opens tracks and rows the rest of the look reads.
            p.refresh();
        }
        if !self.et {
            return;
        }
        let number = p.session().state.saga.timeline.as_ref().map_or(0, |t| t.number);
        // `fringe_years` (447): the points the ticked tracks get over that many years, by halves.
        let fringe_reach = (self.fringe_years > 0).then(|| {
            let (r, g) = (&p.session().rules, &p.session().state);
            let year = r.config.module("economy").map_or(365, |e| e.int("days_per_year")).max(1);
            directed_a_day(r, g).mul_int(self.fringe_years as i64 * year) / Fx::from_int(2)
        });
        let ship_focus = self.ships > 0 && number >= self.ships;
        let v = p.view();
        let Some(et) = &v.earth_tech else { return };
        let open = |id: &str| et.tracks.iter().find(|t| t.id == id && t.locked.is_none());
        // The Industry focus holds while Industry has a row left (331): past its capstone
        // the ticks fall back to the rule below (the table's next row, else the nearest).
        let industry_left = open("industry").is_none_or(|t| t.upgrades.iter().any(|u| !u.reached));
        let industry_focus = self.industry > 0 && number >= self.industry && (industry_left || !self.fallback);
        let reached = |row: &str| {
            et.tracks.iter().flat_map(|t| t.upgrades.iter()).find(|u| u.id == row).is_none_or(|u| u.reached)
        };
        let track_of = |row: &str| c.earth_tech.iter().find(|t| t.id == row).map(|t| t.track.as_str());
        let firsts: Vec<&str> =
            cases::track_first().filter(|r| !reached(r)).filter_map(track_of).filter(|t| open(t).is_some()).collect();
        let mut want: Vec<&str> = Vec::new();
        // A ship-focused timeline (`ships`, 278): the fleet's two tracks.
        if ship_focus {
            want.extend(SHIP_TRACKS.iter().copied().filter(|t| open(t).is_some()));
        } else if industry_focus {
            want.extend(["industry"].into_iter().filter(|t| open(t).is_some()));
        }
        // The first table row on a passive track, else the nearest next row's track.
        let passive = firsts.iter().copied().find(|t| open(t).is_some_and(|x| x.passive)).or_else(|| {
            et.tracks
                .iter()
                .filter(|t| t.locked.is_none() && t.passive)
                .filter_map(|t| {
                    let next = t.upgrades.iter().filter(|u| !u.reached).map(|u| u.threshold).min()?;
                    Some((t.id, next - t.points))
                })
                .min_by_key(|(_, gap)| *gap)
                .map(|(id, _)| id)
        });
        if !ship_focus && !industry_focus {
            want.extend(passive);
        }
        // A track with no passive growth (Fringe) grows only while ticked: ticked until
        // its first table row (Fringe Dividends) is reached, or when nothing else is (297:
        // ticked always, it took half of what was sent from the table's Industry and
        // Aerospace; stopping at the first row won seeds 1-6 a timeline or two sooner, where
        // 272, with no Proving Grounds, saw seed 6 lose a wave-1 win).
        // (`fringe`, 447: until that many of its rows; `fringe_alone`: nothing else meanwhile.)
        // (`fringe_years`: and only while the next of them is near enough.)
        let short = |t: &hh_core::view::TrackView| {
            let near = fringe_reach.is_none_or(|reach| {
                t.upgrades
                    .iter()
                    .filter(|u| !u.reached)
                    .map(|u| u.threshold - t.points)
                    .min()
                    .is_some_and(|d| d <= reach)
            });
            near && (t.upgrades.iter().filter(|u| u.reached).count() as u32) < self.fringe.min(t.upgrades.len() as u32)
        };
        let idle = want.is_empty();
        let fringe: Vec<&str> =
            et.tracks.iter().filter(|t| t.locked.is_none() && !t.passive && (idle || short(t))).map(|t| t.id).collect();
        if self.fringe_alone && !fringe.is_empty() {
            want.clear();
        }
        want.extend(fringe);
        let ticks: Vec<Action> = et
            .tracks
            .iter()
            .filter(|t| t.locked.is_none() && t.ticked != want.contains(&t.id))
            .map(|t| Action::SetEarthTechTrack { track: t.id.to_string(), on: !t.ticked })
            .collect();
        // The funnel: none while research waits on science or the objective's project still
        // asks for science.
        // (Research waits when the labs make its science within [`RESEARCH_REACH_DAYS`], when
        // the main program would buy its science ([`Self::buys_science_for`]), or when it is
        // the objective's own (2.1's Proving Grounds Charter, before any lab). Any research
        // left open held the funnel shut for good; the funnel open over cheap research
        // starved the first research.)
        let reach = amount(v, "science") + made_a_day(v, "science").mul_int(RESEARCH_REACH_DAYS);
        let focus = self.focus(v);
        let fits = |cost: Fx| cap(v, "science").is_none_or(|c| cost <= c);
        let research_waits = next_research(v, focus).is_some_and(|(id, cost)| {
            fits(cost) && (cost <= reach || Some(id) == focus || self.buys_science_for(v, aim, cost))
        });
        let owes_science = |id: &str| {
            v.projects.iter().any(|x| {
                x.id == id
                    && x.costs
                        .get("science")
                        .is_some_and(|n| x.progress.get("science").copied().unwrap_or(Fx::ZERO) < *n)
            })
        };
        // (`grant`, 448: nor while the grant being funded does.)
        let project_science =
            matches!(aim, Aim::Project(id) if owes_science(id)) || self.granting.is_some_and(owes_science);
        // `funnel_day` (331; 600 by default since 332): from that run day on, from timeline 2,
        // waiting research no longer holds the funnel shut (the hands-free set's `send science
        // 100%`), unless (`charter_wait`, 335) the run's Proving Grounds Charter still shows
        // undone: a run that reached the day without it sent its science to Earth and built
        // no Proving Grounds (332's seed 4908).
        let charter_due =
            self.charter_wait && v.research.iter().any(|r| r.id == roles::earth_tech_charter() && r.visible && !r.done);
        let late = self.funnel_day > 0 && number >= 2 && v.day >= self.funnel_day && !charter_due;
        // (And from timeline 2 the Charter undone shuts the funnel whatever research waits:
        // with no lab, or with Fund open, nothing else held it shut.)
        let percent =
            if (research_waits && !late) || project_science || (charter_due && number >= 2) { 0 } else { 100 };
        let funnel = (et.funnel != percent).then_some(Action::SetEarthTechFunnel { percent });
        for a in ticks.into_iter().chain(funnel) {
            let _ = p.apply(&a);
        }
    }

    /// ATLAS's Insight rate (307): at each look, `appease`% of his ask then (100: the
    /// engine's follow-the-ask setting, which tracks his ask daily); between looks the rate
    /// stays at the figure set, while his ask follows his strength. With no ask yet (a run's land below his wake
    /// share) the rate follows the ask instead: a rate fixed at 0 would pay nothing once land
    /// grew between looks, and an account paying 0 of an ask drops the calm to 0.
    fn appease(&mut self, p: &mut Player) {
        if let Some(percent) = self.appease {
            super::appease_atlas(p, percent);
        }
    }

    /// Free talent points go along the table's path ([`cases::cortex_path`]), then to whatever
    /// opens in the tree's order.
    fn cortex(&self, p: &mut Player) {
        let learn =
            p.view().cortex.as_ref().and_then(|cx| cx.theorems.iter().find(|t| t.can_learn).map(|t| t.id.to_string()));
        if let Some(theorem) = learn {
            let _ = p.apply(&Action::CortexLearn { theorem });
            p.refresh();
        }
        let nodes = &hh_core::content::content().cortex.nodes;
        // A path entry `node#k` takes a split's part k (part 0 when none is named).
        let order: Vec<&str> = match &self.talents {
            Some(own) => own.iter().map(String::as_str).collect(),
            None => cases::cortex_path(self.simple_talents).to_vec(),
        };
        let path: Vec<(&str, u32)> = order
            .iter()
            .map(|e| e.split_once('#').map_or((*e, 0), |(id, k)| (id, k.parse().unwrap_or(0))))
            .chain(nodes.iter().map(|n| (n.id.as_str(), 0)))
            .collect();
        for _ in 0..nodes.len() {
            let Some(cx) = &p.view().cortex else { return };
            if cx.free == 0 {
                return;
            }
            let next = path
                .iter()
                .filter_map(|(id, k)| cx.nodes.iter().find(|n| n.id == *id).map(|n| (n, *k)))
                .find(|(n, _)| n.rank < n.ranks && n.state != hh_core::modules::cortex::NodeState::Locked);
            let Some((node, part)) = next.map(|(n, k)| (n.id.to_string(), (!n.parts.is_empty()).then_some(k))) else {
                return;
            };
            if p.apply(&Action::CortexAdd { node, part }).is_err() {
                return;
            }
            // `one_view`: the next point reads this one's rank.
            p.refresh();
        }
    }

    /// What says the run is moving: buildings owned, research done, the objective's
    /// progress.
    fn signature(v: &View) -> Vec<i64> {
        let mut s = vec![
            v.buildings.iter().map(|b| i64::from(b.owned)).sum(),
            v.research.iter().filter(|r| r.done).count() as i64,
        ];
        s.extend(v.projects.iter().map(|x| x.progress.values().map(|f| f.floor_int()).sum::<i64>()));
        s.extend(v.ideology.iter().map(|a| a.score.floor_int()));
        s.push(amount(v, "science").floor_int() / 10);
        // (Science sent to Earth moves the run as science on hand did: 272's funnel.)
        s.push(v.earth_tech.as_ref().map_or(0, |e| e.made.floor_int() / 10));
        s
    }
}

/// A Ships-group class is open (299).
fn ships_open(v: &View) -> bool {
    v.projects.iter().any(|x| x.group == Some("ships") && x.repeatable && x.unlocked)
}

/// Whether the career holds an achievement for ships of several classes (Full Roster, 321), read
/// off content by its condition (no entry named).
fn roster_earned(g: &hh_core::GameState) -> bool {
    content().achievements.iter().any(|a| {
        matches!(a.condition, hh_core::content::AchievementCondition::ShipClassesBuilt { .. })
            && g.career.achievements.contains(&a.id)
    })
}

/// The part of Earth Tech's "Pick one" `t` that opens building `lean` (`lean`, 385): one
/// setting the career flag the building requires.
fn lean_part(lean: Option<&str>, t: &hh_core::content::EarthTech) -> Option<&'static str> {
    let b = content().building(lean?)?;
    let hh_core::content::Requirement::Flag { flag } = &b.requires else { return None };
    let row = content().earth_tech.iter().find(|x| x.id == t.id)?;
    row.parts.iter().flatten().find_map(|x| {
        x.effects
            .iter()
            .any(|e| matches!(e, hh_core::content::TechEffect::Flag { flag: f } if f == flag))
            .then_some(x.id.as_str())
    })
}

impl Agent for Generalist {
    fn seat(&self, p: &mut Player) {
        p.set_seat(self.one_view, self.no_peek);
    }

    fn act(&mut self, p: &mut Player) {
        // (Again here: a loop that never called `seat`.)
        p.set_seat(self.one_view, self.no_peek);
        cases::set_barred(self.bar);
        set_boredom_value(self.boredom_value);
        set_faded(self.faded);
        set_no_promote(!self.promote);
        if self.prices.is_empty() {
            // The pad goods, from the config's base values (each priced below).
            self.prices =
                p.session().rules.config.module("shipments").map(|m| m.fx_map("base_values")).unwrap_or_default();
            if let Some(m) = p.session().rules.config.module("shipments") {
                self.driver = Driver { per_segment: m.fx("driver_cargo_per_segment") };
            }
            if let Some(m) = p.session().rules.config.module("demand") {
                self.engine_drain = m.fx("arbitrage_decay_per_engine");
            }
        }
        // The boredom phases (430: the boredom price forecasts the growth at the run's end).
        if let Some(m) = p.session().rules.config.module("boredom") {
            let days = m.int_list("phase_days").into_iter().map(|d| u64::try_from(d).unwrap_or(0));
            set_boredom_phases(days.zip(m.fx_list("phase_rates")).collect());
        }
        {
            // What a unit of each pad good fetches launched now (317: the engine's figure,
            // `shipments::pay`: 310's `act2_pay_mult` and the good's demand).
            let (r, g) = (&p.session().rules, &p.session().state);
            for (good, price) in self.prices.iter_mut() {
                *price = hh_core::modules::shipments::pay(r, g, good, Fx::ONE);
            }
        }
        let v = p.view();
        self.income.read(v);
        if v.run != self.run {
            self.run = v.run;
            self.moved = (v.day, Vec::new());
        }
        self.rush = Self::act2(v) && ships_open(v) && self.rush_day > 0 && v.day >= self.rush_day;
        super::pick_cargo(p);
        super::hand_launch(p);
        self.aim = aim(p.view());
        self.rank_goal = None;
        {
            let v = p.view();
            let rank = v.ideology.iter().find(|a| a.axis == self.axis).map_or(0, |a| a.rank);
            if self.aim == Aim::Free && v.earth_tech.is_some() && rank < self.act2_rank {
                self.aim = Aim::Rank;
                // `rank_line` (433): the run's own goal, so its Fund line may stop there.
                self.rank_goal = i32::try_from(self.act2_rank).ok().filter(|_| self.rank_line && !self.plain);
            }
        }
        let aim = self.aim.clone();
        self.earth_tech(p, &aim);
        self.learn_if(p);
        let focus = self.focus(p.view());
        Self::research(p, focus, self.charter);
        self.late = {
            let v = p.view();
            Self::act2(v) && ships_open(v) && self.ship_day > 0 && v.day >= self.ship_day
        };
        let target = self.build(p, &aim);
        if target.is_none() && !matches!(aim, Aim::Build(_)) {
            self.note = format!("{aim:?}: funding");
        }
        super::pick_cargo(p);
        self.steer_driver(p);
        self.idle_makers(p);
        self.fund_project(p, &aim, target.as_deref());
        self.programs(p, &aim, target.as_deref());
        self.cortex(p);
        self.appease(p);
        self.target = target;
        // Retirement: nothing has moved for `stale_days`.
        let v = p.view();
        let sig = Self::signature(v);
        if sig != self.moved.1 {
            self.moved = (v.day, sig);
        } else if v.can_retire && v.day.saturating_sub(self.moved.0) >= self.stale_days {
            let _ = p.apply(&Action::Retire);
            // `one_view`: the next look's gap reads the new run.
            p.refresh();
        }
    }

    fn next_look(&mut self, p: &mut Player) -> u64 {
        let v = p.view();
        let soon = self
            .target
            .as_deref()
            .and_then(|t| v.building(t))
            .and_then(|b| super::ticks_to_afford(v, &b.cost, self.income.rate))
            .filter(|&t| t > 0)
            .unwrap_or(u64::MAX);
        self.gap = soon.clamp(self.min_gap, self.max_gap);
        self.gap
    }

    fn note(&self) -> String {
        format!("{}{}", self.note, self.side_note)
    }
}

#[cfg(test)]
mod tests {
    /// (375) Every knob has its one-line definition beside the sim rulings.
    #[test]
    fn every_knob_is_defined_in_the_knobs_page() {
        let page = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../docs/rulings/sim-knobs.md");
        let text = std::fs::read_to_string(&page).unwrap();
        let missing: Vec<&str> = super::KNOBS
            .iter()
            .copied()
            .filter(|k| !text.contains(&format!("- `{k}`")) && !text.contains(&format!(", `{k}`")))
            .collect();
        assert!(missing.is_empty(), "docs/rulings/sim-knobs.md has no line for {missing:?}");
    }
}
