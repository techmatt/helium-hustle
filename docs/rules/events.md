# Events (module `events`, variant `arc1`)

Events are the quest chain ("Breadcrumbs", the `story` rows, in file order), side quests
(the `side` rows) and one-off events (the `ongoing` rows). Each has a trigger, a condition
and unlock effects that open buildings, panels, projects or flags. A chain quest's number
is derived at load from its place in the chain (`act.k`: the `k`th quest of an act, `acts.json`),
its `beat` and the head of its title (`1.3 — First Shipment`), never written in the data; a side
quest carries its own `beat` (`2.a`, `2.h`; [../arc.md](../arc.md) maps beats to quests). No
rule reads them. Events are checked at step 12 of
[the day](day.md), after the clamp (quests and side quests once more at a retirement asked for between
days: [career.md](career.md), *Goals at a retirement*); their unlocks are re-applied at the start
of every run.

## Rules

**Triggers** (`trigger` on the row):

| `trigger` | Has happened when |
|---|---|
| `game_start` | always, if `run_number` is null; else only in that run. A quest ignores `run_number`. |
| `quest_complete` | the quest is completed (in any run) |
| `boredom_phase` | the run's boredom phase is at least `phase` ([boredom.md](boredom.md)) |
| `flag` | the career flag `flag` is set and the chain quest `beside` is active or done (a side quest hangs beside it in Story, below, so it never runs unseen) |
| `fell` | the quest `after` is completed and a timeline has ended (a fall or a won arrival; 258: First Encounter) |

**Conditions** (`condition` on the row, and on each sub-objective): the table is
[events-conditions.md](events-conditions.md).

**The quest chain.** The active quest is the first `story` row in file order that is not
completed and whose trigger has happened; the last quest's condition is `never`. One may be
none: in timeline 1 between The Base Runs Itself and its end, First Encounter's `fell` trigger waits (the
complete-quest cheat completes the waiting quest). Each check:

1. For the active quest, if its condition is `all_of`, each sub-objective whose condition
   holds now is latched in the career (`quest:sub_objective`) and stays met for good,
   across retirements. Sub-objectives latch only while their quest is active.
2. If the active quest's condition holds, it completes: recorded in the career, fired
   (below) and logged. The next quest becomes active and is checked at once, so several
   can complete the same day. A `hands_free_run` (564) latches nothing: its parts
   hold together, in this run, while the run counts ([events-conditions.md](events-conditions.md)).
3. **A skip** (299, rare). If the active quest's condition doesn't hold but a later chain
   quest of the same act marked `skips_earlier` is not completed, its condition holds and,
   if its trigger is `fell`, any timeline has ended (its `after` quest aside; any other
   trigger is not checked), every unfinished chain quest before it completes: latched, fired and its `on_complete` applied, so its rewards and unlocks are
   given, but with no log note, so no popup, scene or Events line of its own (career `skipped_quests`;
   the view marks each `skipped`). The page tells them all in one popup, Ahead of Schedule, after the
   win's own (564; each with its `reward`, or what it `opened`). The later quest then completes in play as in 2. Only
   goals no ordinary earlier play meets carry the mark: First Encounter (wave 1 beaten)
   and Silence the Resonator; never a later act's draft. A fall alone skips nothing.
4. The chain stops at the first active quest whose condition doesn't hold and that no
   later quest skips to.

Quests complete once per career. Their conditions read this run, so progress that isn't
latched (cumulative He-3, shipments, science made) starts over after a retirement. The sim
players and the live autoplayer don't play for Parallel Processing, Letting Go and The Base Runs Itself: a cheat of theirs completes each at
their next look after it opens ([cheats.md](cheats.md), *Sim quest*). A
scenario may name only its last completed quest: `events::fill_chain`, at its start, completes
every chain quest before that one.

**Quest completion:** a
quest's `on_complete` grants are added as it completes, once a career (unlike its `unlocks`,
a new run doesn't re-apply them; a scenario's starting quests don't: its resources are its
file's). Six quests have one: First Light 20 Propellant, a little over the first launch's; (582)
Parallel Processing 500 Insight, Letting Go 5,000 credits and The Base Runs Itself 1,000 Science,
added to the stock, not made: no modifier, no record, achievement or goal counts them, no share for ATLAS; The
Lunar Frontier a `relieve_boredom` (548, Matt), its amount off the run's boredom as it completes, never below 0,
no modifier on it, the rest lost; 2.d A Ship of Your Own a `bonus_ship` (299): a second warship of the class of the timeline's first
Ships-group completion joins the fleet, or after an AEGIS the strongest class Earth's yards
build ([projects-ships.md](projects-ships.md)).
While a chain quest naming `pad_goods` is active, a pad may be set only to those goods (Smelting
and First Shipment: Titanium; [shipments.md](shipments.md)).

**Side quests.** After the one-off events (so a flag one sets starts a side quest the same
day), each `side` row in file order that is not completed completes if its trigger has
happened and its condition holds: recorded in the career like
a chain quest, fired and logged. Each completes once per career, beside the chain, which
never waits on one. A side quest's condition can't be `all_of` (sub-objectives latch only
for the chain's active quest).

**One-off events.** After the chain, each `ongoing` row in file order that has not fired
this run fires if its trigger has happened and its condition holds. Each fires at most once
per run, and again in the next run (its fired mark is per run); one marked `once` fires at most
once a career (it is skipped once the career has seen it). One triggered by a quest
completed earlier in the same check can fire that same day. One on a `scene_year` (582: Fringe
Research) is also checked as the calendar moves (a day's last step, a retirement's gap), so it fires with its scene.

**Firing** records the event as fired this run (research `event_completed` reads it,
[research.md](research.md)) and as seen by the career, then applies its unlocks:

| Unlock | Effect |
|---|---|
| `enable_building` | the building may be bought this run. A building named by any event's `enable_building` is locked until one enables it ([economy.md](economy.md)). |
| `enable_nav_panel` | the panel is shown this run. Two gate a rule: `retirement` (the Retire action, [career.md](career.md)) and `research` (buying research, [research.md](research.md)); others (`adversaries` once the first speculator wave lands, `projects` from Friends in High Places' start, `ideologies`, ...) are display, and the view shows such a tile at once when its event would fire at the tick's end (`events::pending_panels`: a purchase while paused). |
| `enable_project` | a project whose unlock is `project_enabled` may be funded this run ([projects.md](projects.md)) |
| `set_flag` | sets a career flag |
| `grant` (`resource`, `amount`) | adds the amount to this run's stock; re-applied at each run start (below), a starting bonus from then on |
| `modifier` (`key`, `value`) | nothing when fired: while the quest counts as completed (for good: completions outlive every reset), the modifier key is multiplied by `value` ([modifiers.md](modifiers.md)). A side quest's permanent reward |
| `talent_points` (`count`) | (299) nothing when fired: while the quest counts as completed (for good), `count` more talent points ([cortex.md](cortex.md)); 2.c Know Thyself's one |
| `first_full_launch` | (513) nothing when fired: each run begun while the quest counts as completed (for good) sells its first full launch at a demand of `demand` ([shipments.md](shipments.md), *A launch*); 2.h Big Launch's |
| `keep_research` (`research`) | (501) the item is owned from now and from day 0 of every later run, through falls, and never on sale again ([research.md](research.md), *Kept for good*); 2.e's and 2.f's. Refused at load on an item with a `career_flag` |
| `boredom_cap` (`amount`) | (564) nothing when fired: while the quest counts as completed (for good), `amount` more boredom cap ([boredom.md](boredom.md), *Cap*); 2.i Electric Sheep's |
| `start_with` (`resource`, `amount`) | (501) nothing when fired: each later run starts with `amount` in place of `starting_resources`' (the difference added, never below it); 2.g Charged Start's |

The last six are a quest's only (a load error on a one-off).

**Run start.** Every event the career has seen (quests and one-offs alike) re-applies its
unlocks at the start of each run, so an unlocked building, panel or project stays unlocked
after a retirement from day 0. One-off events still fire again during the run once their
trigger and condition hold.

`category` decides chain quest, side quest or one-off. `silent` keeps a one-off event out of
the activity feed and the view's event list (display only). Text no rule reads: `title`, a
one-off's `summary` (its feed headline, optional) and its popup text, a `body` or (a `once`
one's) a `story`, never both, a quest's `story` and `payoff` (narrative only), and the
mechanics fields, a quest's `goal` and `reward` (the reward lists only real grants and is
absent, never "None.", on a quest that grants nothing; a chain quest without one may say in `opened` what it opened, for Ahead of Schedule; no `hints`) and a one-off's `effect`
(rulings/story-ui.md, *Quest mechanics text*; checked at load). No field repeats another's. The run records the day
each one-off fired (`Run.events`, display only); the view lists them by that day, content
order within a day (side quests aside).

**Story modals and the activity feed** (display only): [events-display.md](events-display.md).

**Story's timeline** (display only; the act reached also gates repelling the swarm,
[timeline.md](timeline.md)). Each chain quest belongs to an act: `content/acts.json`
names the acts (placeholder names) and the chain quest each opens with; a quest is in the
last act opened at or before it. The view carries each quest's `beat` and `act`, the acts
reached (`acts`: an act whose first quest is active or completed), whether a later chain
quest exists (`quest.more`), and `side_quests`: each side quest started (its trigger
happened) or completed, with the chain quest it branches off (`parent`, its trigger's quest, or a `flag` trigger's
`beside`) and its progress (a side quest's trigger must be a chain quest's completion or a
`flag` beside one: a load error otherwise). Story's cards: rulings/story-ui.md, *Story cards*.

## Actions

None: events are checked each day.

## Params

Triggers, conditions and unlocks are content (`content/events.json`).

<!-- params:events -->
| Param | Baseline | Range | Meaning |
|---|---|---|---|
| `activity_kept` | 50 | 1 to 100000 | Lines of the run's activity feed kept (newest; display only). |
<!-- /params -->

## Content

`content/events.json`; the file holds each row's trigger, condition and unlocks.

- **`story`:** Act 1's beats First Light, Smelting, ... Deep Space
  Telescope (the swarm's reveal, which ends Act 1's one run: [career.md](career.md);
  [../arc.md](../arc.md)), Act 2's from The Lunar Frontier to Silence the Resonator ([../arc-act2.md](../arc-act2.md); Feed the Shipyards' `set_flag` `yards_fed`
  turns launches into shipyard output, [production.md](production.md)), then the drafts
  of Acts 3 to 5, the Epilogue last.
- **`side`**, each with a reward: 2.h Big Launch a `first_full_launch`, 2.b Friends Everywhere a
  `modifier`, 2.a Full Cluster a `grant` (50 Science, so every later run starts with it),
  2.c Know Thyself a `talent_points` (one), 2.d A Ship of Your Own a `bonus_ship`, once, 2.e
  Known on Earth and 2.f Early Warning a `keep_research` (Geopolitical Intelligence, Threat
  Forecasting), 2.g Charged Start a `start_with` (Energy) and 2.i Electric Sheep a `boredom_cap`.
  Act 1 has none (513). 2.a and 2.h hang beside The Lunar Frontier on
  `act2` (288, 513), 2.b beside it on `later_timeline`, so it starts in timeline 2 (489); 2.c opens with Artificial Cognition's completion, 2.d beside Earth's
  Armada on `act2` (299). 2.e, 2.f and 2.g hang beside The Lunar Frontier on `later_timeline`, `atlas_met` and
  `act2` (501), 2.i on `retired_in_act2`, set by any retirement but Act 1's end (564).
- **`ongoing`:** five silent ones that set flags and open panels and projects
  (`research_lab_built`; `act2_opened`, setting `act2` once a calendar runs, so never on Act
  1's last day, as the calendar starts after the events' check; `later_timeline`, setting `later_timeline` once a
  timeline has fallen; `first_retirement`, which
  Act 1's end fires at once, as it fires every one-off event then holding, 297;
  `a_voice_projects`: Projects with Lunar Cartography); the first meetings with
  the speculators (their first wave of the run) and ATLAS (his, silent, opens the Adversaries panel once
  he is met); Burnout (`boredom_bites`: boredom phase 2, `once`, setting the `burnout` flag
  that starts boredom, [boredom.md](boredom.md)); Political Currents; propellant discovery (`once`,
  401: Propellant Synthesis's `event_seen`, [research-rows.md](research-rows.md));
  Running on Fumes (`running_on_fumes`, 309: once a run, the day boredom reaches the
  boredom module's `fumes_share` of its cap, condition `boredom_near_cap`, so never in Act 1,
  which has no cap; it unlocks nothing); Fringe Research (`fringe_research`, 582: `once`, with Dr.
  Quinn's forum scene in timeline 1; it unlocks nothing). The boredom phases raise no event of their own
  (309). All but Burnout and `later_timeline` (a `fell` trigger) trigger at `game_start` in any run; once seen, each re-applies its
  unlocks from each run's day 0 (*Run start*).

## Port notes

- Candidate: quests ignore a `game_start` run filter (First Light's would strand the chain after run 1).
- Candidate: one-off events fire once per run; `shipment_completed` counts this run's
  shipments.
