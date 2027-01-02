# Projects (module `projects`, variant `drain`)

Projects are large builds funded a little each day: the player sets, per project and
resource, how much the project takes per day, and it completes once every cost is paid.
A row's scope says how long its progress and completions last. Funding drains after
programs and buildings run, step 8 of [the day](day.md). The Ships group and
excess production funding projects: [projects-ships.md](projects-ships.md).

## Rules

**Scope** (`scope` on the row), where progress and completions live:

- No `run` scope (Matt, 246: every project lasts the timeline; run-long upgrades are
  research): a row naming it fails to load.
- `timeline` (*global projects* to the player): in the career, kept across retirements, cleared at a
  timeline's end ([timeline.md](timeline.md)). Act 1 shares
  timeline 1's book: a `timeline` project completed in Act 1 (the Telescope) still counts as
  completed after the reveal, until timeline 1 ends.
- `forever`: its completions are kept through every timeline end (271: Earth Tech's "Lasting
  research", no longer offered once completed). Its unfinished progress is not (Matt, Dec 29;
  558): a retirement keeps it, a fall or a win loses it. Until it is finished its card says so (the view's `one_timeline`).

Funding rates always live in the run: every project's rates are zero at the start of each
run, so a `timeline` project must be funded again after a retirement (its progress stays).

**Unlocked** (fundable): its `unlock` holds, an `act3` row (666: the two rank 15 projects) also has Chorus Tech open ([chorus.md](chorus.md); until then the game doesn't name it: `projects::exists`), and it is not done (a repeatable project is
never done). `unlock` is an events condition ([events-conditions.md](events-conditions.md); `all_of`
is refused), so one set of conditions serves quests and projects. Today's rows use:

| `unlock` | Holds when |
|---|---|
| `project_enabled` | an event's `enable_project` enabled the project this run (seen events re-apply at run start) |
| `ideology_rank` | never in Act 1 (288). Then opened and held (Matt, 246): this timeline's best rank on `axis` (the career's best, which a timeline's end clears; recorded at step 14, so the day after) reached `rank`, and the run's rank on it now is at least `rank / rank_fund_divisor` (2) rounded down. The faction projects open at 5 and fund at 2 or more in any run of the timeline, the opening run included; a new timeline must reach 5 again. Its card is on the Projects panel only once opened; what it and the milestone say: [ideology.md](ideology.md), *The milestone record*; under the funding rank the card stays, locked, with the player's rank ("; yours is 0"), its progress and no rate buttons. A program's `fund` row hover names the ranks in its "Locked: requires …" line |
| `adversary_here` | the adversary has noticed the player this timeline, and the project `after`, if any, is complete this timeline (666: CIPHER's three, [cipher.md](cipher.md)) |
| `quest_active` | the quest is active now or completed in any run |
| `research_completed` | the item is bought this run ([research.md](research.md)) |
| `flag_set` | the flag holds: a career flag (the Science Institute Grant's `swarm_revealed`, 448; the Orbital Drydock's `yards_fed`, 550), a live `flag` reward's ([projects-rewards.md](projects-rewards.md)) or a held Earth Tech `flag` (its card reads "Needs <flag>") |
| `earth_tech` | the timeline holds the Earth Tech upgrade or picked part `tech` (every project a row opens: [earth_tech_rows.md](earth_tech_rows.md)) |
| `earth_builds` | Earth's yards build the class `ship`: its Earth Tech "-class" row is held this timeline (each ship of the Ships group: 625) |

**Cost and the most a day.** The first completion costs `costs`. A repeatable row
(`repeat: {cost_growth}`) multiplies every cost by `cost_growth` once per completion so
far (`Fx::pow_int`, no float). A titanium, science or circuits cost is ÷ the Cortex's
`project_titanium_mult`, `project_science_mult` or `project_circuits_mult` ([cortex.md](cortex.md), *Effects*). **The funding cap** (667, Matt: one rule for every project): a project takes at most
`credits_per_day` credits a day, `energy_per_day` energy (300) and `goods_per_day` of each other resource (params), each ×
the Cortex's `project_rate_mult` (449: War Footing, on ships too) **and then, last, rounded up to the next multiple of
`limit_step`**: 40, 50 and 15; with War Footing 60, 75 and 25. The player reads it as **Maximum funding** (the
view's sliders, Max, excess production, `fund ... max` and "Done in N days" read the same `projects::max_rate`).
A row with **`fund_days`** (550: the Ships group and the Orbital Drydock; 666: CIPHER's three) has its own most credits a day in place
of `credits_per_day`: its next copy's credits ÷ `fund_days`, so its credits take about that many days (fewer by the rounding up:
a light ship takes 75 a day) whatever the copy costs. Its goods and energy have the limits every project has, but where one would then take longer
than the credits do, that one's is what keeps it in step with them, rounded up too: no cost of these rows outlasts the
credits by more than the day. Today only a late Orbital Drydock needs it (propellant from its ninth copy, titanium from its eleventh). A rate at the most a day when a copy
completes goes to the next copy's (`projects::funding::raise_kept`), one a `fund <project> N` line set
and the most a day cut short included, until that line runs again; any other set rate stays.
So a run's stockpile can't be dumped into a project on its last day.

**Drain** (each day; 504, Matt). Every unlocked project with a rate set asks, for each resource it
has a rate on, for the smaller of the rate and what it still owes. Each resource is shared on its own:

- The stock covers all that is asked: each gets what it asked for.
- It doesn't: **each gets the same percentage of its rate**, at most what it still owes (516). A project
  that owes less than its share is paid off, and what it leaves is shared by the rest the same way, so
  the stock is used up (but for a step or two, below). No project comes before another: the rates set the priorities, and neither
  the order of funding nor of the content file matters. A player who wants one project first funds it alone.
- *Rounding* (`projects::share`): each take rounds down. The steps of 10^-6 left over go first to a
  line that would end one step short of paid (from the largest take if none are left), then one
  each in order of project id, but to none that would leave one step short (such a step stays in
  stock); never more than the stock.

The stock is what is on hand after programs and buildings **over the resource's reserve**
([reserves.md](reserves.md); nothing when it is at or below it).
A take is removed from it (counted as the day's use, which [achievements.md](achievements.md)
reads) and added to progress. A met cost (a *funded
line*, 409) takes nothing, and excess production skips it; its rate stays set (a `fund`
line or Max on it still stores one), so when a repeatable project completes and its lines
start over, they fill at the kept rates. A project that is locked keeps its rates but takes nothing. A take short of its
ask is kept until the next drain (`project_short`): the **actual rate** the Projects panel
shows beside the set one, and the rate `days_to_done` ("Done in N days") counts (one that reads 0% counts as none: the card names the resource). Its hover gives
the percentage (`project_share`, one for each short resource): "On the last day, you were short of
Credits, so this project got 50% of its rate." When the reserve kept back some of what the stock could
have given (the view's `held`), it says that instead.

**Completion.** After the drain, every project whose progress meets every cost completes (which
do is settled before the first completes, so one can't change another's day; an
unlocked one with progress and no rate set is checked too: a new run forgets the rates, and a
talent can drop a cost under what is paid): its
completion count in its scope rises by one, its progress starts over at zero, its
`starting_research` items count as bought at once, and the career log records it. A project done for good (no `repeat`)
drops its rates and is no longer unlocked; a repeatable one keeps its rates and goes on at
the grown cost, but for the rates a `fund ... up to N` line set last, which end the day the N-th
completes (466; `Run.project_until`), however it was paid.

**Rewards** (`rewards` on the row, a list): each kind, how long it holds and how a repeatable
row's stack: [projects-rewards.md](projects-rewards.md).

Every Act 2 project is timeline-scoped (Matt, Dec 4), but Earth Tech's Lasting research (`forever`).

**What the player sees.** Each project's view carries its unlock and its rewards as text,
written by the engine from the row (a gated building shows as "Opens ..."); the Projects
panel shows only projects that can be funded now (no locked or finished one-off cards,
docs/rulings/ui.md), and names no timeline before the swarm's reveal (its global section
reads "Global" until then). A funded one shows its days to
done: the most, over its costs still owed, of owed / rate rounded up (stock aside), none
while an owed cost has no rate ("Not every cost is funded": a funded line never counts).
A funded line (the view's `funded`) shows a plain "✓ Funded" in place of its rate and
buttons (409). The Stats panel lists every live project's rewards in the card's own sentences, amounts summed over its completions (521). The view's
`project_done` lists this run's completions from the career log (day, which completion in
its scope, its rewards, and what that completion cost: the cost after the completions
before it); the UI pops each up and lists it in Events (rulings/story-popups.md, *Popups*).

## Actions

- **`set_project_rate`** `{"type": "set_project_rate", "project": <id>, "resource": <id>,
  "rate": <Fx>}`: sets how much of a resource the project takes per day; 0 removes the
  rate. Refused for an unknown project, one not unlocked (locked or done), a
  resource not among its costs, or a rate below 0 or above that resource's most a day.

A program's `fund <project> [N | max]` line sets the same rates, one N on every cost (each
capped at its resource's most), and is done once the project is completed; a repeatable one's
takes `up to N`, and takes over the rates, which end with the N-th completion (466); one not open yet
waits. `fund <project> <resource> <N | max> [up to N]` (470) sets one cost's ([programs-fund.md](programs-fund.md)).

## Params

<!-- params:projects -->
| Param | Baseline | Range | Meaning |
|---|---|---|---|
| `credits_per_day` | 40 | 0.000001 to 1000000 | The most credits a project takes a day (a row with `fund_days` has its own). |
| `goods_per_day` | 15 | 0.000001 to 1000000 | The most of each other resource (not credits or energy) a project takes a day. |
| `energy_per_day` | 50 | 0.000001 to 1000000 | The most energy a project takes a day. |
| `limit_step` | 5 | 0.000001 to 1000 | Each of a project's most a day is rounded up to the next multiple of this, last (War Footing's in it). |
| `rank_fund_divisor` | 2 | 1 to 100 | A project opened at ideology rank N funds at rank N over this, rounded down. |
| `reserve_stops` | 0, 100, 200, 500, 1000, 2000, 5000, 10000, 20000, 50000, 100000, 200000, 500000, 1000000 | 0 to 1000000000 | The stops of the slider for a reserve of a resource with no storage limit (credits, science), from 0 up. |
| `reserve_step` | 5 | 1 to 100 | The steps of every other reserve's slider, in percent of storage. |
<!-- /params -->

## Content

`content/projects.json` (the Ships group, six ships and AEGIS: [projects-ships.md](projects-ships.md)); every
row is `timeline` but one `forever`: Fringe's Lasting research. Each has `scope`, `unlock`, `costs`,
`rewards` (only the Ships group's classes, the Science Institute Grant and the Orbital Drydock repeat).

**The rows**: what each draft row (the Telescope, Artificial Cognition, Blueprint Archive and
the rest) does, [projects-rows.md](projects-rows.md); what every row costs, [costs.md](costs.md), *Projects*.

**Where they open.** The Projects panel, where a player sees them, opens
at Friends in High Places' start (the silent `a_voice_projects` event, a `quest_active`
condition) with Lunar Cartography (`project_enabled`). Act 1 has that, the Telescope and, once their research is bought, Market Cornering Analysis and Speculator Dossier. The first retirement, Act 1's end (the silent
`first_retirement` event, fired at Act 1's end, [events.md](events.md)), opens the panel with
Blueprint Archive and Foundation Grant; the rank-5 projects open from Act 2.

Port notes: [port-notes.md](port-notes.md#projects).
