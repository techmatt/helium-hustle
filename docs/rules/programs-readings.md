# Programs: conditions and readings

Split from [programs.md](programs.md) (lines, running, `if`; actions: [programs-actions.md](programs-actions.md)); a `while` reads its
condition as an `if` does (311). Verbs are in
[programs-verbs.md](programs-verbs.md), the text forms in [programs-text.md](programs-text.md).

**Conditions.** `<reading> <cmp> <number>` ((487) or `<variable> = <name>`, 616: or `= "<text>"`), or two such clauses joined by one `and` or `or`
(`state::Condition`: `first`, `rest`). `cmp` is `gt`, `lt`, `ge`, `le` or `eq`, written `>`,
`<`, `>=`, `<=`, `=` (no words); the right side is a number (`value`, an `Fx`) in the
reading's unit, or (328) a variable (`var`). A clause whose reading reads nothing (a cap of 0, a
calendar reading before the calendar) is false. All open with Conditional Logic but the two
marked Metaprogramming's (452); a line using one not open yet is locked ([programs-locked.md](programs-locked.md),
*Unlock*). One reading per thing
(`state::Reading`, JSON `kind`; read by `interpreter::reading`):

| Reading | Reads | Refused for |
|---|---|---|
| `percent` (`resource`) | Fill: `amount / cap × 100` (`amount` as below), past 100 over the cap. A capped resource or boredom (of its cap, boredom.md; Act 1 has none, so a boredom percent reads nothing until Act 2: the editor offers boredom's amount there). | an uncapped resource |
| `amount` (`resource`) | What the day's clamp would leave (`economy::kept`): today's production at most to the cap. Energy leaves out the morning's (*Energy*, below). | land, processors |
| `free_processors` | Processors active buildings grant that neither a program nor CIPHER holds (`processors_free`): `> 0` exactly when `assign processors <tab> all` would add some. | |
| `total_processors` | Processors active buildings grant, held by a program or not (615; `programs::capacity`), less those CIPHER holds ([cipher.md](cipher.md)): the sidebar row's total, so a building switched off or without power counts there as it does in the row. | |
| `free_land` | Land not built on. | |
| `cores`, `free cores` | Chorus Tech's free cores (664, [chorus.md](chorus.md)); locked until it opens. | |
| `idle_pads` | Pads with no cargo aboard and not returning (a No-cargo pad counts; a pad returning from a launch does not, 403). | |
| `returning_pads` | Pads returning from a launch (403, [shipments.md](shipments.md), *Returning*): they neither load nor launch. | |
| `per_day` (`resource`) | The resource's day's rate of the last full day (`Run.day_net`, below); negative in a loss. Energy per day is one. | land, processors |
| `owned` (`building`) | That building's count owned. | an unknown building |
| `run_day` | The run's day (0 on its first). | |
| `year` | The calendar year (`timeline::year`); nothing before Act 2's calendar. | |
| `years_to_arrival` | Calendar years to the swarm's arrival, a fraction (days ÷ `days_per_year`), 0 once it has come; nothing before the calendar. | |
| `alert_level` | The alert level as a percent of its bar (`scouts::fill` × 100); nothing before the calendar. | |
| `demand` (`good`) | The good's demand as a percent (demand × 100), the speculators on the good counted (Launch Pads shows it without them, its hover both); nothing unless Market Awareness shows demand (`research::reveals_demand`). | a good not traded |
| `speculators` (`good`) | The speculators on the good's market ([speculators.md](speculators.md)), 0 before a wave. | a good not traded |
| `countdown` (`adversary`) | Days until the adversary's next action: `speculators` their next wave ([speculators.md](speculators.md)), nothing until the career has met them (651); `atlas` his next action ([atlas.md](atlas.md)), nothing until he has noticed the player this timeline; `cipher` the days left of a ransom, 0 with none (666). | an unknown adversary |
| `atlas_ask` | Insight ATLAS still wants before his next action (0 once his price is met, or with no price); nothing before he is met. | |
| `atlas_next` (`action`) | 1 when ATLAS's next action is `action` (`land_tax`, `grid_disruption`, `lunar_fracking`), else 0; nothing before he is met or without Threat Forecasting this run (`research::reveals_forecast`). | an unknown action |
| `cipher_processors`, `cipher_ask` | (666, [cipher.md](cipher.md)) The processors CIPHER holds; the next ransom's price in credits. They and his countdown are locked until he is met. Before he notices the player this timeline, and once he is gone, both read 0 and his countdown has no value. | |
| `wave_target` (`good`) | 1 when the good would get the most of the next speculator wave as it stands today (`speculators::wave`), else 0; 0 for every good while the wave is too small, or a career's first too early, to land; nothing without Threat Forecasting this run. | a good not traded |

**Energy** (614, Matt; `economy::read_by_programs`). Upkeep-free buildings make their energy before
programs run ([day.md](day.md), step 5), every other building after. A program's energy, in `energy`,
`energy %`, `X = energy` and a variable that holds Energy, leaves out what they made that morning
(`Today.morning_energy`, less Grid disruption's take). So the day's first program reads what the
Resources panel showed, at most the cap; the reading then falls as programs spend energy and rises as they
buy it. Programs can spend the morning's energy too: once they have spent more than the panel showed, it
reads 0 until they buy that much back. `energy per day` counts all of it. A cap counts all of it too: with 26
of 100 at the day's end and 77 made in the morning, `if energy < 80:` is true and a `buy energy` under it has
nothing to buy.

**What still moves before programs run**, so that the day's first program can read other than the panels
showed: boredom, by the day's growth less the buildings' relief (step 2); each good's demand, its speculators and
so the wave target (step 4); ATLAS's countdown, next action and ask (step 4). On every other
reading the two agree, but for the goods a talent just taken grants as the day starts.

**Panel readings** (431; `Reading::panel`): open once `if` is and their panel is open this run
(`programs::panel_open`; the nav ids `ideologies` and `earth_lab`, fixed in code as
`ideology::PANEL` and `earth_tech::PANEL`). Before the panel they read nothing, and a line
using one is locked ("its reading opens with Earth Tech").

| Reading | Reads | Refused for |
|---|---|---|
| `ideology_rank` (`axis`) | The axis's rank (`ideology::rank`), negative below 0. Panel: Ideologies. | an unknown axis |
| `tech_level` (`track`) | The track's Tech level, 0 to 12 ([earth_tech_rows.md](earth_tech_rows.md), *Tech level*). Panel: Earth Tech. | an unknown track |

**Research and projects** (472, Matt). Two yes-or-no readings (`Reading::yes_no`) and a count,
open with Conditional Logic:

| Reading | Written | Reads | Refused for |
|---|---|---|---|
| `researched` (`research`) | `class d theorems researched`, `... not researched` | 1 for an item held this run or kept for good (`research::owned`), else 0 | an unknown item |
| `complete` (`project`) | `foundation grant complete`, `... not complete` | 1 for a project completed in its scope (`projects::completed`: this timeline, or ever for a `forever` one; a repeatable one at least once), else 0 | an unknown project |
| `completed` (`project`) | `cutter completed < 3` | A repeatable project's completions in its scope, the count `fund ... up to N` reads | a project built once (the error names `complete`) |

A yes-or-no reading takes no comparison, number, variable or `%`: its clause is `eq` 1 (it is)
or `eq` 0 (it isn't), and any other is refused, as is an `X = value` line's; `X = cutter completed`
reads. An item or project not shown yet reads as not researched or not complete, and never locks the
line. *Goals an `if` skips* ([programs-blocks.md](programs-blocks.md)) reads them as any other
condition. There is no `if not done` (Matt).

**A variable** (328, `variable` (`name`)): its current value; nothing for one the game
holds no value of. Metaprogramming's, as variables are ([programs-variables.md](programs-variables.md)). A
clause's right side may be a variable too (`Clause.var`). (487) A variable may also name the
resource, good, axis or project of a reading above (`GOOD demand`, `AXIS rank`): it reads as that
reading of what it holds now, or nothing where that can't be read (the clause false, the view's
`why`). A variable that holds a name compares with one, by `=` alone (`Clause.name`); (616) one that
holds a text with a quoted text (`Clause.text`) or another such variable, capitals aside.

**Metaprogramming's readings** (293; 452): an `if` using one before that research is locked.

| Reading | Reads | Refused for |
|---|---|---|
| `run_number` | The run's number in its timeline (`career.run_number`, 1 the first). | |
| `timeline` | The timeline's number. A line reading it is locked in Act 1 (563). | |

**`%`** (`Clause.modulo`, JSON `modulo`, absent when none; Metaprogramming's): on `run_day`,
`run_number` and `timeline` only, `<reading> % N` reads the remainder of the reading's
whole value by N (`rem_euclid`) before the comparison: `if timeline % 4 = 1`. The right
side stays a number. `% 0` and a `%` on any other reading are refused; any `%`, Run day's
too, is locked before Metaprogramming.

A capped resource (and boredom) is one entry of the editor's list with a **unit toggle**: its
number box reads `%` (`percent`) or an amount (`amount`), "Propellant < 20%" or "< 20".

**On offer.** The view's `readings` (`view/programs.rs`) offer the open ones: resources
shown at any point this career (376; one not shown now is grayed), idle and returning pads once there is a pad; with `if` (295), Run day, a day's rate for
each such resource but land and processors, and the count of each building owned now or
earlier this career (`Career.owned_buildings`), the ideology ranks once the Ideologies panel
is open and a Tech level for each track the Earth Tech screen shows once that panel is open;
Year and Years to the arrival once there is a timeline; Alert level with the alert bar (658: from timeline 1's first scout, then from each timeline's first day; typed earlier, it reads all the same); demand once it is shown; each traded good's speculators once a wave has landed this run; the speculators' countdown once
one has landed in the career, with Threat Forecasting a wave target per traded good; ATLAS's countdown and ask once
he is met, with Threat Forecasting his next action per action; CIPHER's three once he is met; with Metaprogramming, from Act 2, Run number, and Timeline with a timeline; (472) each research item and project shown now, done, or shown earlier this career (grayed when neither shown nor done), a repeatable project also by its completions. **A per-thing
gauge is one entry** (295): each reading carries its group (`view::reading_group`: Daily
rate, Buildings owned, Ideology rank, Tech level, Demand, Speculators, Wave target, Research, Project, Times completed) and the thing's name; Blocks' reading list
shows the group once, with a dropdown of its things. **Each reading carries a section** (431;
`view::reading_section`, in `READING_SECTIONS`' order, the list sorted by it): Resources;
Capacity (free processors, total processors, free land); Pads; Run (run day, run number); Daily rate; Buildings
owned; Ideology rank; Tech level; Markets (demand, speculators, wave target); Adversaries
(countdowns, ATLAS's and CIPHER's readings); Calendar (year, years to the arrival, alert level, timeline);
Research; Projects (complete, times completed); Variables. Blocks' `if` and `while` lists show the sections as titles (a section whose one
entry bears its name, as Daily rate, stands untitled), and the instructions panel's choices
lead with them. The instructions panel (334) lists one
`if` and one `while`, every reading among their filter's choices (`program_text::instructions`,
an entry's `choices`: "Daily rate: Energy", "Capacity: Free land", "Markets: Demand: Helium-3").

**The day's rate** (`Run.day_net`, also the Resources panel's per-day number): production less
demand, a brownout's unmet demand counted, before the cap's cut (`interpreter::note_day_net`).

**`research cheapest`** (290, opened by Conditional Logic; locked before
it): the `research` verb's target `cheapest` buys the cheapest research on sale now
(`research::cheapest`): with the Research panel open, an item shown, not bought this run, its
prerequisite held, the least science price first,
content order breaking ties. It fails as `research <item>` does when the science is short,
and is done when nothing is on sale. **`research cheapest below N`** (523, opened with it) buys that same item
only when its price now, discounts included, is less than N (a whole number from 1, or a number variable). It
fails while the science for it is short, and is done when nothing on sale costs less than N, dearer
items left or not. In an `until done:` both forms hold the block until then
([programs-blocks.md](programs-blocks.md), *Until done*; 592).
