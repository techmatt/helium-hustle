//! The generalist's knobs and its state: the names a spec may carry, what each one does
//! (its field) and its default ([`Generalist::new`]). One line each: docs/rulings/sim-knobs.md, sim-knobs-act2.md.

use super::*;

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
    "funnel_day",
    "pg_run",
    "charter_wait",
    "shipper",
    "ship_finish",
    "energy_hold",
    "ship_day",
    "fuel_line",
    "proj_payback",
    "cap_at",
    "dream_tool",
    "theorems",
    "dream_any",
    "dream_extra",
    "both",
    "ship_reach",
    "ship_band",
    "theorem_max",
    "by_return",
    "ship_goods",
    "grid",
    "quay",
    "save",
    "beside",
    "lead",
    "goal_goods",
    "returns",
    "return_at",
    "cheap",
    "opening",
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
    "rank_line",
    "fringe",
    "fringe_years",
    "research_projects",
    "grant",
    "grow",
    "steer",
    "resteer",
    "pads",
];

pub struct Generalist {
    pub(super) axis: &'static str,
    pub(super) min_gap: u64,
    pub(super) max_gap: u64,
    pub(super) stale_days: u64,
    pub(super) patience: u64,
    pub(super) payback: u64,
    /// The table's project (the Blueprint Archive, AEGIS) holds back the target's credits and the
    /// next research's science like any other project (`table_hold=1`, the default in every
    /// tier since 369; 0: it takes them all). Strategy, not a rule.
    pub(super) table_hold: bool,
    /// `fund_share=N` (50; percent): the share of the processors Fund takes under a rank. Strategy.
    pub(super) fund_share: i64,
    /// `cap_at` (365; 20, was 50): boredom at this percent of its cap or past buys a building
    /// that raises it (the Dome, with its daily cut since 361). Strategy, not a rule; its read:
    /// experiments/results/365_sim_player_pass.
    pub(super) cap_at: i64,
    /// Boredom, in percent of its cap, from which the axis's tool command runs.
    pub(super) tool_at: i64,
    /// The most processors the tool command takes.
    pub(super) tool_procs: u32,
    /// Saves science for the Proving Grounds Charter first (`charter=1`, 248; on by default
    /// since 272, `charter=0` off); since 498 with `by_return=0` alone.
    pub(super) charter: bool,
    /// Sets the Earth Tech funnel and ticks itself (`et=1`, the default, 272); `et=0` only
    /// takes the picks and leaves the funnel and ticks to the caller (`timelines --earth-tech`).
    pub(super) et: bool,
    /// A building it never buys (`bar=N`, content's Nth building, 1-based; 277: a read's
    /// A/B of buying against barring). Not strategy: a measuring switch.
    pub(super) bar: Option<&'static str>,
    /// The first ship-focused timeline (`ships=N`, 278; 0, the default: none): from it on the
    /// passive tracks ticked are Industry and Aerospace (shipyard output, ship tech and the
    /// warship types), not the nearest row's. Strategy, not a rule.
    pub(super) ships: u32,
    /// The Telescope's rebuild (the table's `Rebuild` rows) is funded in Act 2 in a ship's
    /// place when it is worth as much a credit as the best class ([`view::ship_project`]: its
    /// Alert as Earth's ships, its science ×1.1 as credits) (`telescope`, 326; `telescope=1`
    /// on, `telescope=0` never: off by default since 366, the rebuild's
    /// credits being worth more as ships, as the hands-free set never rebuilds it). Strategy,
    /// not a rule; its reads: experiments/results/326_telescope_rate_and_player_pass, 366_winning_generalist.
    pub(super) telescope: bool,
    /// Introspect's share of the main program's steps, percent (`introspect_share=N`, 326; 0, the
    /// default: the table's `Introspect` row's). Strategy, not a rule.
    pub(super) introspect: i64,
    /// The rank an Act 2 run plays for while the quest asks nothing it can work on
    /// (`act2_rank=N`, 326; [`ACT2_RANK`] by axis by default, 519; 0 for casual and the simple player).
    /// Strategy, not a rule; its reads: experiments/results/519_sim_players_adapt_to_new_rules.
    pub(super) act2_rank: i64,
    /// Idle credits wait for a ship rather than going to Earth Tech as science while a ship
    /// class is open (`idle_ships`, 330; on by default since 332, `idle_ships=0` off;
    /// [`Self::programs`]): the hands-free set's Cutters from spare credits. Strategy, not a
    /// rule; its read: experiments/results/332_skilled_earth_tech_and_set_rebase.
    pub(super) idle_ships: bool,
    /// Fringe is ticked until this many of its rows are reached (`fringe=N`, 447; 1, its first
    /// row, before and by default; 0 only when no other track is worth ticking). Strategy,
    /// not a rule.
    pub(super) fringe: u32,
    /// Fringe is ticked for its rows only while the next one is within this many calendar years
    /// at half of what is directed now, Focus's pool and what is sent ([`directed_a_day`])
    /// (`fringe_years=N`, 447; 20 by default, 0 always): since 444 its first row is ten times
    /// as many points and what is sent isn't, so it took half of what Industry gets for a row
    /// it came to late or never. Strategy, not a rule; its read:
    /// experiments/results/447_earth_x10_consequences.
    pub(super) fringe_years: u64,
    /// The projects that raise Earth's own research (444: a content reward, no name here) take a
    /// ship's place in Act 2 while at least this many calendar years are left before the
    /// arrival, the cheapest first (`research_projects=N`, 447; 0 off): what they add is worth
    /// the days left, gaps included. Strategy, not a rule.
    pub(super) research_projects: u64,
    /// A repeatable project that raises Earth's own research and Focus (448, the Science
    /// Institute Grant: read off its rewards, no name here) takes a ship's place while this
    /// percent of what it is worth to the fleet ([`grant_strength`]: the points it adds over the
    /// years left) comes to at least the best class's strength at its price (`grant=N`, 448; 100
    /// by default, 0 off). At 100 it never does: bought anyway, a grant cost the fleet about 6%
    /// of its strength. Strategy, not a rule; its reads: experiments/results/448_institutes_and_swarm_cut.
    pub(super) grant: i64,
    /// The grant funded at the last look, if any: while it owes science the funnel stays shut
    /// (its science is worth more there than as Earth Tech).
    pub(super) granting: Option<&'static str>,
    /// The run day from which waiting research no longer shuts the funnel, from timeline 2
    /// (`funnel_day=N`, 331; 600 by default since 332, 0 never): the hands-free set's `send
    /// science 100%` from its `FUNNEL_DAY`. Strategy, not a rule; its reads:
    /// experiments/results/332_skilled_earth_tech_and_set_rebase.
    pub(super) funnel_day: u64,
    /// The table's `Build` rows (Proving Grounds) up to N in every Act 2 run, after the export
    /// line's rows in [`Self::pick`]'s order, under every aim that reaches them (not the
    /// quest's building, a bottleneck, the boredom cap or a rank's or project's processors,
    /// which come first) (`pg_run=N`, 332; 0, none, by default since 484): the hands-free
    /// set's few a run, where the table's own row, behind the project aim, bought about one
    /// and a half a run. Growth goes first. Strategy, not a rule; its reads:
    /// experiments/results/332_skilled_earth_tech_and_set_rebase, 335_skilled_launches_and_fleet_funding.
    pub(super) pg_run: u32,
    /// From timeline 2 the funnel stays shut while the run's Proving Grounds Charter shows
    /// undone, `funnel_day` too (`charter_wait`, 335; on by default, `charter_wait=0` off):
    /// with the funnel forced open first, the run's science (bought science too) went to
    /// Earth, the Charter never came and the run built no Proving Grounds (Matt, Dec 11).
    /// Strategy, not a rule; its read: experiments/results/335_skilled_launches_and_fleet_funding.
    pub(super) charter_wait: bool,
    /// In Act 2 the export line (a pad, then its good's maker) comes right after a
    /// bottleneck's maker in [`Self::pick`], ahead of the boredom cap and a rank's processors
    /// and labs, and the pads' fuel is bought whenever a pad holds cargo, not only once half
    /// full (`shipper`, 335; `shipper=0` off): the hands-free set's economy builds its He-3
    /// pad first and its shipper keeps a launch's propellant on hand. Launches are bounded by
    /// the cargo made, and under a rank the pad used to come after the processors and labs.
    /// The early export line waits for makers of the pad's own materials (the Smelter's
    /// titanium): before them a pad and its Refinery ate the energy the titanium's buys needed
    /// and runs stalled. Strategy, not a rule; its read: experiments/results/335_skilled_launches_and_fleet_funding.
    pub(super) shipper: bool,
    /// A ship class already paid into is funded until done before another
    /// ([`started_ship`]; `ship_finish`, 335; `ship_finish=0` off): the pick used to move on
    /// as classes opened and leave the others part paid. Strategy, not a rule; its read:
    /// experiments/results/335_skilled_launches_and_fleet_funding.
    pub(super) ship_finish: bool,
    /// `ship_day=N` (340; 1200 by default, 0 off): in Act 2, once boredom is at `LATE_AT`% of its
    /// cap (484; with `grow=0` from run day N) and a Ships-group class is open, the pick skips a bottleneck's maker and stops after the boredom cap's
    /// building, `pg_run`'s Proving Grounds excepted (the picks ahead of the cap's, the export
    /// line's among them, stand), so the credits gather: the ship takes its cap from what is on
    /// hand (the excess over the gap), and the idle credits past [`IDLE_RESERVE`] go to Earth
    /// Tech again (`idle_ships` holds them earlier). Before, every look saved for the next
    /// building and the ship got the rest; the hands-free set funds its Cutters at the cap once
    /// its economy is built. Strategy, not a rule; its read:
    /// experiments/results/340_skilled_spending_and_launches.
    pub(super) ship_day: u64,
    /// This look is late in the run (`ship_day`) with a class open.
    pub(super) late: bool,
    /// `dream_tool` (366; on for the Humanist since 367, the Rationalist since 498): Dream is the tool command for any
    /// axis, from `tool_at`% on enough seats to meet the day's growth (at most `tool_procs`),
    /// and a buyable Meditation Garden is bought instead of the Dome. Off for the Nationalist
    /// (its base already Dreams, 277). The Rationalist on Theorize held a third less than on Dream
    /// (498), which still Theorizes for science. Its read: experiments/results/367_dream_and_theorems_boost.
    pub(super) dream: bool,
    /// `theorems` (366; on since 367): the escalation research (the Abstract Theorems'
    /// tiers to `THEOREM_MAX`) is, with `by_return=0`, the focus research once the table's rows are
    /// bought, science bought for it. Its read: experiments/results/367_dream_and_theorems_boost.
    pub(super) theorems: bool,
    /// `dream_any` (370, on): Dream as another axis's tool while it pays (277); off, a
    /// Nationalist or Rationalist without `dream_tool` never Dreams (370's no-tool base). The
    /// Humanist's own tool is Dream, so it still Dreams on the plain tool seat (245) unless
    /// `tool_at=100` too.
    pub(super) dream_any: bool,
    /// `dream_extra` (370, 0): Dream seats past those meeting the day's growth (as another
    /// axis's tool; with `dream_tool`, still within `tool_procs`), so boredom falls (370's arms).
    pub(super) dream_extra: u32,
    /// `both` (370, off): with `dream_tool`, the tool program also runs the axis's own tool
    /// command (Theorize) beside Dream once it is open, on twice the seats (370's arms).
    pub(super) both: bool,
    /// `fuel_line` (340, on): in Act 2 the first active pad's fuel is always wanted (cargo or
    /// none), and its buy line is written whatever the look's credits (they ran short between
    /// looks, and a pad waited for its fuel). Strategy, not a rule; its read:
    /// experiments/results/340_skilled_spending_and_launches.
    pub(super) fuel_line: bool,
    /// `proj_payback` (358; 0, the default, off): in Act 2, under a project, the bit of
    /// everything still buys a building that pays itself back within this many days, so a
    /// run funding a project keeps growing (off, a project's run buys nothing past its
    /// basics). Strategy, not a rule; in no tier (358's reads: Feed the Yards earlier,
    /// Artificial Cognition unmoved).
    pub(super) proj_payback: u64,
    /// In Act 2, while the target costs more energy than is on hand ([`energy_short`]), the
    /// lines that eat energy pause: loads, Promote, Introspect, Fund, buys but the pads' fuel
    /// and the target's own materials, and an energy-eating credit command; the boredom
    /// tool's seat runs on (`energy_hold`, 335; `energy_hold=0` off): without it those lines
    /// held energy at 0 for whole runs and a target waited on its energy. Strategy, not a
    /// rule; its read (and the variants dropped): experiments/results/335_skilled_launches_and_fleet_funding.
    pub(super) energy_hold: bool,
    /// ATLAS's share of new Insight (307, 477; `appease=N`, a percent, 100 by default).
    pub(super) appease: u32,
    /// `plain=1` (433, casual's; off): plain-line programs only, so no `up to rank K` on the
    /// Fund line whatever `rank_line` says. Strategy, not a rule: what a tier knows to do (Matt, 2026-12-21).
    pub(super) plain: bool,
    /// `simple_ships=1` (433, casual's and medium's; off): the simple ship rule. The open
    /// class of most strength per price is funded (one already paid into is still finished
    /// first, `ship_finish`), with no band or roster pick (`ship_band`, `roster_band`), no
    /// late-run rule (`ship_day`) and no reach test
    /// (`ship_reach`). Strategy, not a rule.
    pub(super) simple_ships: bool,
    /// `simple_talents=1` (449, casual's and medium's; off): the simple talent order in place of
    /// skilled's ([`cases::cortex_path`]). Strategy, not a rule.
    pub(super) simple_talents: bool,
    /// `talents=a+b#1+...` (450, an A/B's): this talent order in place of the table's
    /// ([`cases::read_order`]), so a tuning arm needs no row in the table.
    pub(super) talents: Option<Vec<String>>,
    /// `cells=1` (433, off): Earth Tech's Electrochemistry pick takes the Fuel Cell Array
    /// ([`cases::cells_pick`]) in place of the table's energy cut; the array is still bought only
    /// as energy's cheapest maker (its `Skip` row).
    pub(super) cells: bool,
    /// `rank_line` (433, on): a Fund line written for a rank the run plays to carries `up to
    /// rank K`, so Fund stops at the rank between looks.
    pub(super) rank_line: bool,
    /// The rank this look's Fund line plays to, when it is the run's own goal (`rank_line`).
    pub(super) rank_goal: Option<i32>,
    /// `ship_reach=N` (378; percent, 0 off): a Ships-group class is funded, and a part-paid
    /// one finished first (`ship_finish`), only while what it still owes in credits is within
    /// N% of what the timeline's earning pace (credits earned so far over its days, gaps
    /// counted) brings by the arrival, plus the credits on hand. Before it, a class the
    /// pick moved to late (a Dreadnought, the one least built) sat part paid at the arrival:
    /// 28% of the ship credits in the 378 baseline. Strategy, not a rule.
    pub(super) ship_reach: i64,
    /// `ship_band=N` (378; percent, 80: 319's 4/5): a ship class within N% of the best
    /// strength per price is as good a buy, and the one built least of those is funded.
    pub(super) ship_band: i64,
    /// `theorem_max=N` (378; [`THEOREM_MAX`] by default): the dearest Abstract Theorems tier
    /// `theorems` makes the focus research, in science.
    pub(super) theorem_max: i64,
    /// `by_return=1` (498, on): in Act 2 research is chosen by what it returns over the days the run
    /// has left ([`super::research`]), in place of the table's order.
    pub(super) by_return: bool,
    /// `return_at=N` (498; 50): the percent of its price an item must return to be bought.
    pub(super) return_at: i64,
    /// `returns=N` (498): a purchase must earn its price this many times over the days the run has left; 0
    /// off (`payback` days alone).
    pub(super) returns: i64,
    /// `ship_goods=1` (498): the goods of a funded ship whose credits are all paid are bought.
    pub(super) ship_goods: bool,
    /// `grid` (519, on; off for casual and the simple player): Buy Power is a source of energy like
    /// another: bought daily for what earns more than it costs, and priced into growth.
    pub(super) grid: bool,
    /// `quay=N` (519; [`QUAY`], 0 for the tiers below skilled): the market tab launches and loads
    /// between its Promotes, on N processors: the main tab's pass, all its loads in one line, takes a
    /// month, and each pad flew once in it.
    pub(super) quay: u32,
    /// `save` (519, on; off for casual and the simple player): a maker of what the player keeps buying
    /// from Earth is worth what it saves. Its read, with `grid`: +60 fleet (SE 15), either alone level
    /// (experiments/results/519_sim_players_adapt_to_new_rules).
    pub(super) save: bool,
    /// Units a day the programs buy of each resource, averaged over the run's looks.
    pub(super) buying: BTreeMap<&'static str, Fx>,
    /// `beside=N` (519; 1, casual 0): under the simple ship rule, with credits piled up, up to N further
    /// classes are paid beside the first (a project takes only so much a day).
    pub(super) beside: usize,
    /// `lead` (519, on): the goods the best class of ship still owes come before the pads' loads while
    /// they are paid behind its credits (not with `simple_ships`, which names no best class).
    pub(super) lead: bool,
    /// The best class of ship being paid, set as the projects are funded.
    pub(super) leading: Option<&'static str>,
    /// Energy a day the yard buys, set at each look.
    pub(super) bought: Fx,
    /// `goal_goods=1` (498): in Act 2 a maker of the objective project's slowest good comes first once its
    /// credits are paid.
    pub(super) goal_goods: bool,
    /// The ship classes funded at this look.
    pub(super) fleet: Vec<&'static str>,
    /// `cheap=N` (498; [`RESEARCH_FIRST`]): science a research may cost, or lack, to be bought before
    /// any more growth.
    pub(super) cheap: i64,
    /// `opening=N` (498; 20): science a research may cost to have it bought before a run's first launch.
    pub(super) opening_science: i64,
    /// The items worth their science at this look, best first (`by_return`).
    pub(super) choices: Vec<super::research::Choice>,
    /// `rank_procs=N` (378; [`RANK_PROCESSORS`] by default): the processors a rank objective
    /// buys toward whatever they cost; past them, only within `patience`.
    pub(super) rank_procs: u32,
    /// `idle_reserve=N` (378; [`IDLE_RESERVE`] by default): credits kept on hand before
    /// idle credits buy science for Earth Tech.
    pub(super) idle_reserve: i64,
    /// `dream_procs=N` (378; 8 by default, 0 off): in Act 2, with the boredom tool running (from `tool_at`),
    /// processors up to N whatever they cost, ahead of the boredom cap's building, so the tool's
    /// seats come on top of main's and Fund's. Strategy, not a rule.
    pub(super) dream_procs: u32,
    /// `boredom_value=N` (378; percent, 300 by default, 100 the plain price): the boredom price ([`boredom_price`]: the run's
    /// credits a day over the day's boredom) × N / 100, wherever a point is priced (Dream as
    /// another axis's tool, the credit command's boredom, a Dome's daily cut, a Garden).
    /// The run average undervalues a day of the run's end, which a point of boredom costs:
    /// at 100 the Nationalist's Dream almost never paid, so its tool never ran. Its read
    /// (with `dream_procs`): experiments/results/378_stronger_parameterized_generalist.
    pub(super) boredom_value: i64,
    /// `roster_band=N` (378; percent, 33: 326's third): once the career has felled the
    /// mothership and until Full Roster, a class not built this timeline within N% of the
    /// best strength per price comes first.
    pub(super) roster_band: i64,
    /// `lean=N` (385; content's Nth building, 1-based; 0 off): a specialist leaning on one
    /// building owns up to `lean_n` of it ahead of the bit of everything and the table's
    /// counts (not under a project), past the table's skip of it, and each Earth Tech "Pick
    /// one" takes the part that opens it. A measuring switch for the viability pass, as `bar`.
    pub(super) lean: Option<&'static str>,
    pub(super) lean_n: u32,
    /// `ship_only=N` (385; the Ships group's Nth class in content order, 1-based; 0 off):
    /// only that class is funded (AEGIS, the table's project, aside).
    pub(super) ship_only: Option<&'static str>,
    /// `ship_pref=1` (385, off): `ship_only` holds only once its class is open; before, the
    /// usual pick.
    pub(super) ship_pref: bool,
    /// `launch_first` (406, on): a launch line before the loads too ([`Self::programs`]).
    pub(super) launch_first: bool,
    /// `outlet_hold` (406, on): no outlet pad while a full pad on the good waits on a
    /// launch's energy or fuel.
    pub(super) outlet_hold: bool,
    /// `return_room` (406, on): a pad back within `max_gap` days counts as room for its
    /// good ([`glutted`]'s horizon); off, only a pad loading now (403's).
    pub(super) return_room: bool,
    /// `rank_force=1` (385, off): its axis's rank-5 project is funded beside the objective
    /// once open ([`Self::fund_project`]'s way: no table project open), whatever its payback.
    /// It opens only on a run playing for rank 5 (`act2_rank=5`). `rank_force=-1`: never
    /// funded (a rank-5 run without its project, the with-and-without read).
    pub(super) rank_force: i64,
    /// `one_view` (394, on; `one_view=0` off): a speed knob. The look's view is kept after an accepted action
    /// (`Player::set_seat`), so later choices of the look read the game as it was before them;
    /// it is built again only after a purchase (a building, land, research), a hand launch, a
    /// pad's cargo pick, an Earth Tech pick, a Cortex point or a retirement. Off, every
    /// accepted action drops the view and the next read builds it again.
    pub(super) one_view: bool,
    /// `no_peek=1` (394, off): a speed knob. Its views are built with no day played on a copy
    /// (`Rules::agent_view_no_peek`): the rates are the last played day's. Changes play.
    pub(super) no_peek: bool,
    /// The speculators' counters (310; each on by default, `engines=0` / `promote=0` off):
    /// Arbitrage Engines bought when they pay back ([`Self::engine_gain`]), and a Promote line
    /// for each good shipped, a Promote for each pad carrying it.
    pub(super) engines: bool,
    pub(super) promote: bool,
    /// Days of an engine's work an engine is valued over ([`Self::engine_gain`], 310).
    pub(super) engine_days: i64,
    /// What one Arbitrage Engine removes from each good's speculators a day, set at every look.
    pub(super) engine_removal: Fx,
    /// `grow=N` (484; 60 by default, 0 off): in Act 2 the export line, its inputs, energy and
    /// pads are bought by payback ([`Generalist::growth`]), ahead of everything but the quest's
    /// building and a bottleneck while a purchase pays back within N days; Fund, the rank-5
    /// project and every ship but the best class wait for it unless credits pile up. Strategy, not
    /// a rule.
    pub(super) grow: i64,
    /// `steer` (484, on): each empty pad takes the good that pays most for the days it waits on
    /// it ([`Generalist::steer_pads`]); off, every pad carries the first good. Strategy, not a
    /// rule: what a tier knows to do.
    pub(super) steer: bool,
    /// `resteer` (501, on): with `steer`, a pad filling too slowly ([`steer::SLOW_FILL`]) picks its
    /// good again as an empty one does, its cargo back in the store. Strategy, not a rule.
    pub(super) resteer: bool,
    /// `pads=N` (484, the simple player's; 0 off): under the growth rule no more than N Launch
    /// Pads, no Mass Driver, and no maker of more than they carry. Strategy, not a rule.
    pub(super) pads: i64,
    /// The markets' numbers, set at every look.
    pub(super) markets: Markets,
    /// This look a purchase still pays back within `grow` days.
    pub(super) growing: bool,
    pub(super) income: Income,
    pub(super) run: u32,
    /// The run day the progress signature last changed, and the signature.
    pub(super) moved: (u64, Vec<i64>),
    /// The building saved for.
    pub(super) target: Option<String>,
    /// The main quest's ask at this look.
    pub(super) aim: Aim,
    pub(super) gap: u64,
    pub(super) note: String,
    /// The rank-5 project funded this look, if any ("; funding ..."), after the note.
    pub(super) side_note: String,
    /// What the pads sell each good for, a unit: the engine's pay for a unit launched now
    /// (`shipments::pay`, the good's demand in it), set at every look
    /// (317: against the config's base values, wave-1 ratio +0.10, SE 0.05).
    pub(super) prices: BTreeMap<String, Fx>,
}

impl Generalist {
    /// Its talent points along `order` instead of the table's (the `talents=` knob; none: the
    /// table's).
    pub(crate) fn with_talents(mut self, order: Option<Vec<String>>) -> Generalist {
        self.talents = order;
        self
    }

    pub fn new(k: &Knobs) -> Generalist {
        // (433: a look every `LOOK_GAP` days by default, was every 1 to 10.)
        let min_gap = k.get("min_gap", i64::from(crate::agents::LOOK_GAP)).max(1) as u64;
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
            act2_rank: k.get("act2_rank", ACT2_RANK[(k.get("commit", 1).clamp(1, 3) - 1) as usize]).clamp(0, 1000),
            idle_ships: k.get("idle_ships", 1) > 0,
            funnel_day: k.get("funnel_day", 600).max(0) as u64,
            pg_run: k.get("pg_run", 0).clamp(0, 1000) as u32,
            charter_wait: k.get("charter_wait", 1) > 0,
            shipper: k.get("shipper", 1) > 0,
            ship_finish: k.get("ship_finish", 1) > 0,
            ship_day: ship_knob("ship_day", 1200, 0).clamp(0, 1_000_000) as u64,
            late: false,
            dream: k.get(
                "dream_tool",
                i64::from(matches!(axis_knob(k.get("commit", 1)), Some("humanist" | "rationalist"))),
            ) > 0,
            theorems: k.get("theorems", 1) > 0,
            dream_any: k.get("dream_any", 1) > 0,
            dream_extra: k.get("dream_extra", 0).clamp(0, 64) as u32,
            both: k.get("both", 0) > 0,
            fuel_line: k.get("fuel_line", 1) > 0,
            proj_payback: k.get("proj_payback", 0).clamp(0, 100_000) as u64,
            energy_hold: k.get("energy_hold", 1) > 0,
            appease: k.get("appease", 100).clamp(0, 100) as u32,
            plain: k.get("plain", 0) > 0,
            simple_talents: k.get("simple_talents", 0) > 0,
            talents: None,
            simple_ships: simple,
            cells: k.get("cells", 0) > 0,
            rank_line: k.get("rank_line", 1) > 0,
            fringe: k.get("fringe", 1).clamp(0, 1000) as u32,
            fringe_years: k.get("fringe_years", 20).clamp(0, 1000) as u64,
            research_projects: k.get("research_projects", 0).clamp(0, 1000) as u64,
            grant: k.get("grant", 100).clamp(0, 100_000),
            granting: None,
            rank_goal: None,
            ship_reach: ship_knob("ship_reach", 50, 0).clamp(0, 10_000),
            ship_band: ship_knob("ship_band", 80, 100).clamp(0, 100),
            theorem_max: k.get("theorem_max", THEOREM_MAX).clamp(0, 1_000_000_000),
            by_return: k.get("by_return", 1) > 0,
            returns: k.get("returns", 4).clamp(0, 100),
            ship_goods: k.get("ship_goods", 1) != 0,
            grid: k.get("grid", 1) != 0,
            quay: k.get("quay", QUAY).clamp(0, 8) as u32,
            save: k.get("save", 1) != 0,
            buying: BTreeMap::new(),
            beside: k.get("beside", 1).clamp(0, 9) as usize,
            lead: k.get("lead", 1) != 0,
            leading: None,
            bought: Fx::ZERO,
            goal_goods: k.get("goal_goods", 1) != 0,
            fleet: Vec::new(),
            return_at: k.get("return_at", 50).clamp(0, 100_000),
            cheap: k.get("cheap", RESEARCH_FIRST).clamp(0, 1_000_000),
            opening_science: k.get("opening", 20).clamp(0, 1_000_000),
            choices: Vec::new(),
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
            engine_days: k.get("engine_days", 90).clamp(1, 10_000),
            engine_removal: Fx::ZERO,
            grow: k.get("grow", 60).clamp(0, 100_000),
            steer: k.get("steer", 1) > 0,
            resteer: k.get("resteer", 1) > 0,
            pads: k.get("pads", 0).clamp(0, 1000),
            markets: Markets::default(),
            growing: false,
            income: Income::default(),
            run: 0,
            moved: (0, Vec::new()),
            target: None,
            aim: Aim::Free,
            gap: 1,
            note: String::new(),
            side_note: String::new(),
            prices: BTreeMap::new(),
        }
    }
}
