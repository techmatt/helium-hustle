# 430: processors repeat a line; one fleet strength estimate

Two rulings of Dec 20. The rule itself is in [docs/rules/programs.md](../../../docs/rules/programs.md),
*Running*, and [programs-results.md](../../../docs/rules/programs-results.md); this page
keeps the calls made where the ruling left a case open, and the reads that confirm each sim
player still runs. Rules revision 164 to 165.

## Calls made (the ruling's "derive the rest the same way")

| Case | Call |
|---|---|
| A repeated line (`3x`) | The count is days. Its result counts runs ("ran 5 of 6"); the gutter keeps one dot a day. |
| A run that finds nothing to do (a verb at its goal, a build at its target, a load with nothing to load) | It ends the day's runs: the day is spent, the line shows done. A `buy` found full keeps counting its runs, as 417 ruled a buy at the cap. |
| Some runs do it, some cannot | Partial, with the first shortfall: "partial: built 2 of 3, needed 30 Regolith, had 12". A repeated line's day is partial when its runs split. |
| `set pads <good> up to N` short of N | One run points every idle pad there is, so a later run that finds none left ends the day's runs: no failure made by the repeat. |
| A run that takes the tab's own processors away (`assign processors`) | The runs left that day go with them. |
| `load` into its own tab | The first run loads; the rest are dropped; the new lines start the next day. |
| `while` after its body's last line | Checked once, after the day's runs, not once a run. |
| A failed run inside `until done:` | The line is passed for this pass, as one failed step was. |
| The tab light | Counts runs: "6 of 8 runs in full", "no runs today". |
| The Data Center's card | Left empty: ruling 289 keeps card prose to the Mass Driver (a test holds it). The Processors help card states the rule. |
| No quest or event teaches processors | None to change. |

## One fleet strength estimate

348 had already put every reader on the √hull figure (`scouts::strength_at_hull`): the Space
screen, the Timeline chart and record, the battle strip, quest 2.4's share and Overwhelming
Force's ratio. The battle summary computed a wave's starting strength with its own copy of
the sum; it now calls `scouts::start_strength`, and a test holds the Space screen's figure
and the summary's equal for one fleet. No rule of play reads a full-hull strength, no sim
player reads the estimate, and no game plays differently for this part.

## Sim players

Seeds 1-4 are tuning seeds; no fresh seeds were taken (Matt reads balance himself).
"Old players" is this branch's rule with main's players.

**Generalist tiers**, Telescope career day, `hh-sim generalist --seeds 4 --first-seed 1 --runs 5`:

| | Seeds 1-4, skilled | medium | casual |
|---|---|---|---|
| Main (164) | 3910 / 3968 / 3980 / 3939 | 4127 / 4182 / 3986 / 4073 | 5774 / 5230 / 5706 / 5781 |
| New rule, old players | 5997 / 4156 / 6007 / 5956 | 4138 / 4193 / 4175 / 5990 | 5667 / 7319 / 5589 / 5653 |
| New rule, reworked | 3934 / 3434 / 3882 / 3935 | 3636 / 3610 / 3931 / 3559 | 5533 / 5041 / 4976 / 5353 |

What changed: the main program's counts are days sized to its
processors (science rounded down, so it never comes from the target's credits); a load
line takes the most any one pad takes; lines are edited in place when
looks come sooner than a pass ends; the boredom price reads the growth at the run's end; a
building whose price cannot fit under a cap is not a target; a starving maker's missing
input becomes the target; and in Act 1 a project's slowest material gets a maker once its
credits are covered ([docs/generalist.md](../../../docs/generalist.md)).

**The tier order** (Amendment 16130). On seed 1 over three retirements: main, medium 2
projects and skilled 1; reworked, medium 2 and skilled 2 (both finish the Blueprint Archive
in run 3), casual 1. The check is on and passes on that tie; 417's condition for allowing
ties (no tier finishes the Archive) no longer holds, and whether the order turns strict is
put to Matt. Skilled does not out-reach medium. What it is missing (the amendment asks):
the helper's reads past seeds 1-4, more than the prompt's "confirm each player still runs"
allows and kept here only as that diagnosis, had skilled at or ahead of medium on Telescope
day on 6 of 16 seeds, and a look-gap sweep on skilled (gaps 1 to 30, seeds 1-8: 3826 / 3879
/ 3706 / 3700 / 3790 / 3780) with no trend. The Telescope's ~2,000 days of materials are
what a run waits on, and looking more often does not shorten them.

A second, bounded attempt looked for play that a player who looks more often gains from
(its reads, seeds 1-44, are also past the prompt's limit and are kept as the diagnosis).
Under one line a day the main program's standing lines cost skilled more than medium, because
skilled looks again before a pass ends: on seed 1's run 1, 140 days went to loads for a pad
that was away (medium 79), 95 fuel buys failed on credits (medium 7), and both tiers spent
hundreds of days on launch lines with nothing ready (skilled 288, medium 452). Counting a
returning pad's room only when it is back by the next look cut skilled's wasted load days to
33 and put skilled 3.7% ahead on Telescope day over 44 seeds (medium 0.9% behind), but single
seeds move by 8% either way and the seed-1 careers still tie at two projects each, so it was
not kept. The test's measure is projects in three runs: run 1 ends at the Telescope for every
tier and boredom ends the runs after it, so only a stronger run 2 (credits and science enough
for a second project by run 2, or a third by run 3) would separate the tiers. The experiment
diff is kept at `out/keep/skilled_looks_experiment.diff` (conductor's kept reads).

**Expert** (author and planner), Telescope career day:

| Seed | 1 | 2 | 3 | 4 | 5 | 6 | 7 | 8 |
|---|---|---|---|---|---|---|---|---|
| Main | 2844 | 2868 | 2854 | 3222 | never | 2943 | 3267 | 2664 |
| New rule, old players | 3038 | 3264 | 2782 | never | 3017 | 2947 | never | never |
| New rule, reworked | 2677 | 2948 | 2664 | 2727 | 2785 | 2684 | 2958 | 2801 |

Counts are days over the main tab's processors; no load line while every pad is returning;
a building that eats what the capstone's makers need pauses once the capstone owes no
credits; the capstone takes no science while research is a must. No strategy search was
run: `configs/sim/strategies.json` is as it was.

**Hands-off**, seed 1: `if` opens on day 1395 (main 1215), the Telescope on day 3291 (3073).
Every run has one processor until `if` opens, so the rule moves nothing there; the shift is
the hand plan holding its loads while every pad is away.

**The shipped hands-free set** (seeds 1-4, 8 timelines; score is timelines to the win, cap 9).
The hypervisors were reordered, since a hypervisor on every processor now takes a day a line:
seats first, then the tab that takes every spare processor.

| | Score | Mean wave-1 ratio | Credits a run (t2 on) |
|---|---|---|---|
| Main | 9 / 9 / 5 / 9 | 1.67 / 1.80 / 1.48 / 1.82 | 32,558 / 33,818 / 32,042 / 32,344 |
| New rule, reworked players | 9 / 7 / 7 / 9 | 1.57 / 1.70 / 1.62 / 1.66 | 31,097 / 32,731 / 31,409 / 31,651 |

**The achievement sets** (seed 1, 2 timelines each; every set beside main: [sets.md](sets.md)). Eleven play within a few percent of
main with the hypervisor's new order alone. Five were reworked, all in the earner's tab, the
one tab that holds more than one processor:

| Set | What went wrong | Change | Credits a run: main / before / after |
|---|---|---|---|
| `squeeze_play` | `5x sell cloud compute` after one energy check became 15 sales and emptied the store | `2x` sell, `2x` dream | 21,088 / 5,620 / 27,506 |
| `two_minds` | The earner's loops spent whole days on checks, then drew energy in bursts | Five-day sell and Introspect lines | 24,376 / 12,693 / 32,702 |
| `full_roster` | The Cutter's last credits came 1,200 short | `PICKET_RATE` 5 to 4 | 27,283 / 28,054 / 28,338 |
| `railgun` | A `while` around Introspect kept the Artificial Cognition line from coming up | `4x introspect` in the loop | 36,141 / 43,176 / 41,823 |
| `lean_fleet` | Introspect on every processor starved the Smelter of energy | Introspect only above 10% energy | 36,799 / 31,280 / 36,728 |

Each earns its entry where main's read did (Two Minds and Conscience Vote, Full Roster,
Railgun, Squeeze Play); Lean Fleet and Powerhouse are earned on neither side on this seed.
Still weaker than main on seed 1: `railgun` builds 2 Cutters to main's 3 (fleet 104 to 126),
`two_minds`' fleet is 90 to 103, `squeeze_play` relieves half the boredom by Dreaming.

## Not done

- A launch line on a tab of several processors spends the whole day for one launch a pad.
  The players keep their shipper on one processor.
- A count sized against credits rounds up to whole days, so a buy line on several
  processors can run up to one day's runs past its budget (the extra runs fail or dip into
  what was held). The expert's main tab is nearly always one processor.
