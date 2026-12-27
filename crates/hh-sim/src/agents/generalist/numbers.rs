//! The generalist's shared numbers: program slots, prices, bars and days (strategy, not rules:
//! docs/rulings/sim.md). One a single file uses is in that file.

/// The tracks a ship-focused timeline ticks (`ships`, 278): shipyard output's and ship tech's.
pub(super) const SHIP_TRACKS: [&str; 2] = ["industry", "space"];

/// The main program's slot, the Fund program's and the boredom tool's.
pub(super) const MAIN: u32 = 0;
pub(super) const FUND: u32 = 1;
pub(super) const TOOL: u32 = 2;
/// The slot of the power bought from Earth (519).
pub(super) const GRID: u32 = 3;
/// Percent of boredom's cap past which a growing run buys nothing more for itself (484; strategy).
pub(super) const LATE_AT: i64 = 85;
/// The Promote program's slot (484).
pub(super) const MARKET: u32 = 4;
/// Repeats of the credit command's line, so a cycle mostly earns.
pub(super) const EARN_COUNT: u32 = 10;
/// Credits a unit of energy is worth to the payback order (strategy).
pub(super) const ENERGY_VALUE: i64 = 1;
/// Processors a rank objective buys toward whatever they cost (strategy; the `rank_procs`
/// knob's default since 378).
pub(super) const RANK_PROCESSORS: u32 = 3;
/// The most load steps a program line asks for at once.
pub(super) const MAX_LOADS: i64 = 40;
/// Processors that launch, load and promote all day (`quay`, 519; strategy): 3 read best of 0 to 4.
pub(super) const QUAY: i64 = 3;
/// Research at most this much science dear, or short, is bought before any more growth (strategy;
/// the `cheap` knob's default). In science since 498: as 300 credits it covered half as much once
/// Buy Science doubled, and Advanced Blueprints (20) waited for years.
pub(super) const RESEARCH_FIRST: i64 = 30;
/// The dearest Abstract Theorems tier `theorems` makes the focus with `by_return=0` (367), by its price now:
/// Class A and S only once discounts bring them under this (462, 497; 515: no rank does).
pub(super) const THEOREM_MAX: i64 = 10_000; // the `theorem_max` knob's default since 378
/// A material it makes is valued at this percent of its buy price (strategy).
pub(super) const MADE_SHARE: i64 = 25;
/// What a resource no command buys is valued at, in credits a unit, when pricing a
/// building in credits (strategy).
pub(super) const UNPRICED: i64 = 20;
/// Of an input's makers, the percent of its use they must cover before the input is
/// not a bottleneck (strategy).
pub(super) const COVER: i64 = 100;
/// An input whose next maker is worth more than this many days of buying what it makes is
/// bought, not made (strategy, 272).
pub(super) const BUY_DAYS: i64 = 150;
/// Days of an input's shortfall a buy line covers at once (strategy, 272).
pub(super) const BUY_COVER_DAYS: i64 = 10;
/// Credits kept on hand before idle credits buy science for Earth Tech, and the most
/// science one look's line buys (strategy, 272).
pub(super) const IDLE_RESERVE: i64 = 1000; // the `idle_reserve` knob's default since 378
pub(super) const MAX_SEND: i64 = 200;
/// The rank on the committed axis an Act 2 run plays for when the main quest asks nothing
/// it can work on, by [`hh_core::content::AXES`] (strategy, 519). A Nationalist rank costs more ships than the
/// warships its Alert brings (3 read 140 less fleet, SE 12); a Humanist's few make land cheap
/// and lift two goods (3: about +50, SE 13, over two sets of seeds; 5 ties it); a Rationalist's five add to
/// Earth's research and open the Archive (5: about +120, SE 11; 3: +32; 7 ties it).
pub(super) const ACT2_RANK: [i64; 3] = [0, 3, 5];
/// Credits an Insight is worth to the rank-5 project test (strategy, 291): unpriced, as
/// a resource no command buys is ([`UNPRICED`]).
pub(super) const INSIGHT_VALUE: i64 = UNPRICED;
/// The fewest run days a `research_discount`'s worth is spread over (strategy, 291): early in a
/// run, the research done so far over a few days would read as a fortune a day; about half
/// an Act 2 run (1,000-1,500 days in the reads).
pub(super) const RUN_DAYS_FLOOR: i64 = 600;
/// A timeline project's payback bar, in buildings' `payback`s (strategy, 291): a building
/// lasts its run (about 1,000-1,500 days in the reads) and must pay back in 100 days, about a
/// twelfth of that; a timeline project lasts the timeline's runs (10-11 runs, 12,000-18,000
/// days), so the same share is about 15 times the days.
pub(super) const LASTING_PAYBACK: i64 = 15;
/// Days an Act 1 project's slowest material may take, at what its makers spare, before its
/// credits paid buy another maker of it (strategy, 430).
pub(super) const SLOW_COST_DAYS: i64 = 100;
/// Days of a maker's upkeep counted in its price when makers of one resource are compared
/// (strategy, 277).
pub(super) const UPKEEP_DAYS: i64 = 100;
/// Research whose science is past what is on hand plus this many days of the labs' output
/// leaves the funnel open to Earth Tech (strategy, 272).
pub(super) const RESEARCH_REACH_DAYS: i64 = 100;
