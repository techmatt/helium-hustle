# Improving the hands-free programs

How to read and improve the [hands-free benchmark](handsfree.md)'s program set
(`configs/sim/handsfree/`): what `hh-sim handsfree --trace` prints, and the lessons from the
passes so far. Split from [handsfree.md](handsfree.md) in 345.

## Method and `--trace`

Structure first, then numbers. Explore with `--timelines 8` and three seeds (a wave-1
difference under ~0.05 is noise; the fleet is often bimodal by seed, so read all six of a
drop-one), confirm on fresh seeds. `python scripts/handsfree_arms.py ITEM ARMS.json --seed F` plays the set
and changed copies of it (each a few lines swapped) on the same seeds and prints them paired, no
rebuild: 24 careers of 8 timelines take ~2.5 minutes an arm on 5-6 threads (619). Play 8 seeds first and drop the clear losers.
The copies sit in `experiments/results/<item>/farm/<arm>/`, where a farm can reach them too ([farming.md](farming.md)). `--trace` prints the following:

- **A line per run:** credits on hand and earned, science, Earth Tech made (the timeline's,
  then the run's own), research done,
  boredom, energy, regolith, He-3, the Nationalist rank and score, the alert fill, the
  timeline's launches (each weighted by its fill, so a full pad is one:
  [rules/shipments.md](rules/shipments.md)), the run's shipments and ships, the Industry and
  Aerospace rows, the buildings owned, processors, Insight, talents taken and AEGIS paid.
  `--trace-table` prints a short row a run instead (no mid-run lines): a timeline's shape at a
  glance, no parser.
- **A run's days 0 to 6** (436): each tab's processors with the runs its line took that
  day, and those free: a processor idle at a run's start.
- **The same line at run days 100, 300 and 600.** Day 300 also lists the research done and
  every locked line with its reason.
- **The 40 days after run day 600** (519): a line a day with the stocks and each program line that ran and what came of it.
  `--trace-days 780-820` lists those days instead, a program stuck on day 800, say.
- **Each tab's lines at run day 600** (`--trace-days`' first day) with what each did that day, what it was short of, and
  how many processors run. This is where a stall shows: a Data Center unpaid, a line
  failing every pass.

Lessons from 294's and 296's passes, all still true of the rules:

- **Processors first.** With the new start, the Cortex's free point buys `logic-root`
  (its extra processors): a set without it collapses to one processor and ~0-900 credits a run.
  A run starts with one processor on Program A and the rest free (436), so the hypervisor
  seats the shipper and gives the earner the rest with its own `assign processors` lines,
  before anything else that can wait; a line setting A to 1 is a wasted day. It runs once: a line
  for something met mid-run (`pay atlas`) is still locked then, so it goes in a looping tab.
- **Days are the economy.** Every line costs its tab a day, done or not, whatever the tab's
  processors: they repeat the day's line, they never read faster (430). Put processors on
  tabs of lines worth repeating (the earner), keep a tab of one-off lines (builds at a
  target, a launch) on one, and put the lines that wait longest first. Earn first while
  nothing is affordable (311: `while credits < 3000`, where 296 used `if` with a big repeat)
  in a tab of its own.
- **Artificial Cognition's completion opens the quests past it (317).** The new start grants the
  project's unlocks but does not complete it, and only its completion opens Feed the Shipyards and what follows:
  `fund artificial_cognition max` in timeline 1 opens them for the career. The Ships group and AEGIS need no
  quest: each class opens with its Earth Tech row (625).
- **Warships from spare credits (317):** funded past a reserve of credits; with no reserve, or
  a low one, the economy starves. A funding rate lasts until it is set again, so give each an
  `else` that sets it to 0. One class at a time (550): a timeline's spare credits pay for about one
  ship, so split over three colors none is finished (Tenders alone: fleet strength 94, not 80).
- **One Proving Grounds in timeline 1 (484):** The Lunar Frontier asks for it, and the quests
  past it come after. A timeline 1 with none leaves them shut through timeline 2
  too, as Artificial Cognition is a project of its timeline and the set pays for it only in the
  first. Its 100 energy is rarely in store by chance: a `while` holds the economy tab for it.
- **Open in steps (484):** a run without Head Start (`logistics-head`) sits at 0 energy on one
  panel. Take it second, after `logic-root`, and open with `while` loops, each holding the tab
  until its step is done: panels, the mines and the Blueprints, then one Refinery, Smelter and pad.
- **Buy the first science (519):** nothing is researched by itself (502), and an opening waits for
  the two Blueprints before it has a lab: with 0 science it waited for good, at 0 launches. The
  opening buys what the Blueprints cost, then builds on.
- **The Depot before the Refinery (519):** a run's titanium store holds less than a later panel costs, and
  the Refinery eats the regolith the Depot is built of.
- **Three pads, not one (484):** two on He-3 and one on circuits, launched only at 40% demand
  or more, with Arbitrage Engines: 155-216k credits a run where the one-pad set made 21-23k.
- **Earth Tech is the fleet (331).** Research is wiped at every retirement, and past the
  Dome's blueprints `research cheapest` buys rows a set never uses: `send science 100%` from
  late in a run, with 5-7 Proving Grounds, made three times the Earth Tech, and
  Industry's capstone (shipyard output ×1.5) came about 2160 where it never had.
- **Focus:** Industry to its capstone, then Aerospace (331). No line reads a track's rows,
  so the turn is by run number, and it is a cliff: a run early and Industry never finishes
  (no career of 48 won), a run late cost a timeline.
- **A flag between tabs (331):** `research cheapest` in one tab takes the science a named
  `research` in another is gathering (cheaper rows keep it under the dearer one's price).
  The earner sets `CLIMBED` once its climb is done; the economy's line waits for it.
- **Insight early:** the earner's Introspect (296: `10x` a pass, 5 or 20 cost fleet; 311:
  `while credits >= 3000`, the same score) gives
  timeline 1 the Insight record whose 0.2 carry pays timeline 2's points. A separate
  Introspect tab works as well if it gets 4 processors in timeline 1; the same turn in
  timeline 2 pushed the win to timeline 3.
- **Less is more:** 294's extras (separate AEGIS and Introspect tabs) cost nothing to drop; its Funds and science funnel came back (328: rank 3
  fills Alert; 331). Removals are not additive, so confirm a combination on six seeds.
- **The Cortex setup's order matters:** on the one-pad set, moving `vigilance-nationalist` from
  third, or reaching for the branch tips (`logic-x`, `vigilance-x`, `logistics-x`), halved the
  arrival fleet. Since 484 it is fourth, behind Head Start.
- **Research in order:** `if <research> researched` (472) reads whether one is done; without it
  a later one waits for a stock its forerunner would have spent.
- **Energy spirals.** A Data Center short of energy stops its processor; gate consumers on
  `energy per day`. 328's sets found more: selling compute and Introspect hold energy at 0
  early in a run, so a Smelter's 25 energy or the next panel never comes (the shipped set
  sits there in timeline 1's runs 2-3); Proving Grounds draw 3 a day each, and their land
  past ~120 owned brings ATLAS (Land tax, then Grid disruption); a buy priced over its resource's cap (titanium
  20, propellant 30 before Depots) is refused, so a threshold above a cap never fires.
  Programs are paid before building upkeep: a tab that Introspects or Dreams every pass
  leaves refineries and Data Centers unpaid.
- **A shortage is paid in a fixed order (604, 619;** `content/upkeep_order.json`**):** Refineries come before
  Research Labs, Arbitrage Engines and Proving Grounds, so each one more is paid ahead of them. Three made more
  credits and Earth Tech than 4, 5 or 8, and more credits than 2.
- **Don't hold energy back (614, 619):** `energy` leaves out what was made that morning, so the
  earner's old floor of 30 waited for energy left over from the day before, and its sales ran on fewer days.
- **Run length is the big lever** for most entries: 328's calm tab (Dream
  and Humanists on extra Data Centers' processors, Serenity Cortex nodes) gives runs of
  4,000-6,600 days, which carried Freight Line and Railgun.
- **A plain program (one processor) is a sum of days:** rank 5 alone is about 500 `fund` days, so write
  long counts (`100x fund ...`), since every other line in the loop costs a day a pass (536).
- **A locked `while` body stalls its tab** (its research not done): such loops go in a tab
  whose stall costs nothing. A new Data Center's processor starts unassigned (`assign
  processors N all`).
- **Judge by the fleet, not the ratio:** the battle's ratio moves ±0.3 a timeline with
  intel and the draws; the mean fleet at the arrival moves far less.
