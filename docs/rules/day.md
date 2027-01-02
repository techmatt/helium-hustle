# The day

Part of the rules ([README.md](README.md)): the order of a tick, and where each step lives in code (split from the README in 375).

One tick is one in-game day. The run's day (`run.day`) is 0 on its first day until step 15
counts it. Before each tick `Rules::advance` commits an open Cortex draft (376,
[cortex.md](cortex.md), *Draft*). Each tick, in this order (`Rules::tick`, `rules.rs`):

1. Yesterday's flows fold into the breakdown's rolling average and the day's record
   clears (economy; display only).
2. **Boredom** grows by the phase rate, escalated past the last phase from Act 2 on, less the
   buildings' daily cut (boredom); then the debug **cheat building**, if
   bought, makes and relieves ([cheats.md](cheats.md)).
3. **Overclocks** past their last day expire (programs).
4. **Adversaries**: ATLAS's day (in Act 2 he may notice the land owned; once he has noticed, his
   effects fall a day and his countdown runs, the action landing when it reaches 0 and the next
   one announced) (atlas); then some **speculators** leave every market, on their own and by
   Arbitrage Engines (speculators); then each market's **demand** level drifts, its swing moves on
   and its demand is set (demand).
5. **Upkeep-free buildings** (Solar Panels; Batteries with Passive Thermal Regeneration) produce (economy); then ATLAS's **Grid
   disruption** drains its share of that energy, up to what is there (atlas). Programs can spend what is
   left of it, but don't read it as energy ([programs-readings.md](programs-readings.md), *Energy*).
6. **Programs** run, paid first: each program with a processor running takes one line, run
   once per processor running (an `if`, `while` or `until done` checked once) (programs, with shipments,
   demand, ideology and dream for their commands' effects, economy for `build`).
7. **Buildings that take upkeep** resolve on what is left: all in full if the day has
   enough, else row by row ([upkeep.md](upkeep.md), *Daily resolution*), Grid disruption draining its share of the energy they made
   (atlas); the Meditation Gardens' effectiveness moves toward the share of their energy paid (dream); then what completed projects make a day (projects), then the **Cortex**'s daily credits, science and Insight (cortex).
8. **Projects** drain their funding, from what is over each resource's reserve (projects, [reserves.md](reserves.md)).
9. The **Mass Driver** loads and may launch, then returning **pads**' timers run down (shipments).
10. The speculators' **countdown** runs a day, and a **wave** lands when it reaches 0
    (speculators); then Scout Study's science (earth_tech_rows); then, all else having spent, Earth gets its share of
    what is left of the day's new science ([earth_tech.md](earth_tech.md), *The funnel*).
11. The day's **rate** per resource is kept for the Resources panel's per-day number (programs),
    then the **clamp**: a completed Power Export Treaty sells all energy over its cap (613), then what else is over a
    cap funds open projects, those with a rate set before the rest
   ([projects-ships.md](projects-ships.md#excess-production)), then today's production past a cap is cut (a stock over its cap keeps what it
    held without it), energy and boredom cut to their caps (boredom has none in Act 1), the cut counted as overflow, and
    every resource lifted to zero (economy, *Over-cap stock*). Then **CIPHER**'s day: he notices the player once the
    credits earned reach his mark, a ransom runs a day, Autopay may pay the next, and he holds his share ([cipher.md](cipher.md)).
12. **Quests, side quests and events** check their conditions (events).
13. **Achievements** check the day's flows, the run's and the timeline's totals (achievements).
14. **Ideology** bests are recorded in the career (ideology); a queued **Cortex** addition
    starts once a point is free for it (cortex); what is unlocked now joins the career's
    unlocked set, the Programs editor's lists (career; display only, 376).
15. The run's **day** count rises.
16. If the Telescope's quest completed today (Act 1 held at the tick's start and no longer
    does), the run **retires as Act 1's end**. Otherwise boredom at its cap
    **forces retirement**, or a program's `retire` line that ran today retires the run voluntarily. In a timeline each sends the run's Earth Tech first. The next run starts at once (career).
17. **Timeline** (after the reveal): Earth Tech's day (earth_tech), the calendar moves a day,
    the swarm's scouts and Earth's warships have it (scouts), a new system's card fires if its moment has come (`events::fire_cards`); from the arrival date, repair
    and the wave due: Earth falls with its fleet, the timeline is won with the mothership (arrival).
    A win checks the quests at once, last of all, as the new timeline opens (609, `events::check_goals`),
    so Silence the Resonator's rewards land in it; after a fall they wait for step 12 of the next tick.
18. The **activity feed** is cut to its newest `activity_kept` lines (events; display only).
    The same trim ends every applied action.

**Where each step lives** (`Rules::tick`'s calls; put a new rule beside its step's): 1
`economy::fold_flow_average`, then `run.today` cleared; 2 `boredom::grow`, `cheat::tick`;
3 `programs::expire_overclocks`; 4 `atlas::day`, `speculators::day`, `demand::update`; 5
`economy::produce_free`, `atlas::drain`; 6
`programs::run`; 7 `economy::resolve` (its own `atlas::drain`), `dream::settle_gardens`, `projects::day`, `cortex::day`; 8
`projects::drain`; 9 `shipments::driver_day`, `shipments::tick`; 10 `speculators::waves`,
`earth_tech::scout_science`, `earth_tech::send_science`; 11 `programs::note_day_net`,
`economy::clamp` (`sell_excess`, whose income is added to the day's rate, `projects::fund_excess`, the cut), `cipher::day_end`; 12
`events::check`; 13 `achievements::check`; 14
`ideology::track`, `cortex::promote`, `career::note_unlocked`; 16 `career::retire_as` (`earth_tech::send`, `close_run`,
`timeline::on_retire` for the gap, `new_run`); 17 `timeline::tick` (a win's `events::check_goals` inside
`end_timeline`); 18
`events::trim_activity`. A run's income must land by step 10 for the day's rate to count it
(`scout_study_science_lands_in_the_days_rate`). Two traps: a launch inside the tick (a
program's Launch at step 6, the Mass Driver at step 9) comes before the clamp, so stock read
there can sit over its cap; and `run.today` clears only at step 1, so an action between
ticks (a hand Launch) counts in the day just ended.

**A retirement, step by step** (`career::retire_noted`, behind `retire_as`):

1. `last_goals`, only when the player retires by hand: quests, side quests and achievements once more
   ([career.md](career.md), *Goals at a retirement*).
2. `earth_tech::send`, in a timeline not won: the run's Earth Tech reaches Earth, before the gap is measured.
3. `close_run`: `ideology::track`, `note_unlocked`, the chronicle's and the log's ending,
   `scouts::send_last_credits`, `career.last_run`, the lifetime totals, the bests, the retirement and run counts, the
   scores into the career (Act 1's end: all to 0, 635), then `gap`: those scores fade, ATLAS's cycle runs on (`atlas::gap_days`) and CIPHER's ransom runs down (`cipher::pass`).
4. `timeline::on_retire`, in a timeline not won: each day of the gap the ended run's scores fade,
   `earth_tech::gap_day`, the calendar moves, `scouts::day`.
5. `new_run_noted`: the new run ([career.md](career.md), *A new run*), CIPHER taking his share of it once the programs are laid out (`cipher::run_start`).
6. What steps 1 and 4 told opens the new run's feed, dated its day 0.
7. At Act 1's end only, `events::fire_one_offs`; then, after any retirement, `events::fire_cards` (a
   card whose scene the gap or the ended run's last day brought).

`next_run_preview` (the Retirement panel's next-run numbers) runs only steps 1 and 3 and `ideology::carry_in`, on a copy.

Player actions apply between ticks; an illegal one changes nothing. Actions are listed on
the page of the module that takes them (`crates/hh-core/src/action.rs` has them all).
