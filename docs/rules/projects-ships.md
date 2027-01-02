# Projects: the Ships group and excess funding

Part of [projects.md](projects.md) (299, a sibling page: that one was at the size margin).
The player-built warships, and excess production funding projects. Funding, completion and
rewards otherwise follow projects.md and [projects-rewards.md](projects-rewards.md).

## The Ships group

One project row for each colored ship (`ship_tender` ... `ship_carrier`; 542: none for the Picket, as a light is
always better value) and AEGIS, each with
`group: "ships"`: the Projects screen shows them in their own collapsible **Ships** group,
between Global and Forever, as compact cards (its ship's picture, color and size, the types it beats and is weak to, "Most needed" while the
fleet has the least of its color, how many built this timeline, the funding rows), under the fleet's mix strip
([arrival-fleets.md](arrival-fleets.md), *Strength by color*). A Ships-group row is checked at load: one `ship` reward, scope
`timeline`, and no cost growth.

- **Opened** by Earth Tech alone, in every timeline, timeline 1 included (Matt, 625): each light and heavy while its
  "-class" row is held this timeline (`earth_builds`, [events-conditions.md](events-conditions.md)), AEGIS while AEGIS Program is
  (`earth_tech`). So the player builds the classes Earth's yards do. A class not open isn't offered, and `fund cutter` is locked:
  "requires Cutter-class". The group shows while a class is open (`projects::ships_open`): a fall closes it until one opens again.
  With the first class of the career, that same day, comes the card Your Own Warships (`ships_card`, condition `ships_open`, once a career; it sets the flag
  `ships_opened`).
- **Repeatable at a flat price** (`repeat: {cost_growth: 1}`): every completion adds one
  ship of the class to the timeline's fleet at Earth, at full hull (`projects::grant_ships`),
  and the rates stay on: a line paid in full shows "✓ Funded" and waits, its rate kept, and
  the next ship's lines fill at those rates (409, [projects.md](projects.md), *Drain*). AEGIS completes once a timeline. Built on the Moon: no building
  needed, and Earth's shipyard output and keels are untouched ([scouts.md](scouts.md)).
- **The timeline's**: progress, completion counts and the ships go with a fall, as every
  `timeline` project's ([timeline.md](timeline.md)).
- A program's `fund <project> max` funds them as any project; a ship repeats, so the line
  is done once one of the class has completed this timeline and keeps funding more, while
  `fund <project> max up to N` stops at N (466; [programs-fund.md](programs-fund.md), *Fund up
  to N*). Completions count.
- 2.d A Ship of Your Own starts as the group first opens (`ships_opened`), in whichever timeline, and completes on the first Ships-group completion of a timeline
  (`ship_built`); it gives 2,000 Science, once a career ([events.md](events.md), *Quest completion*).

Costs (Matt, 542): every ship of a size costs the same credits plus its color's own good,
equal in trade value: titanium for Industry, circuit boards for Aerospace, propellant for Society. A heavy costs
three lights and is 3.6 as strong. The rows' costs:
[costs.md](costs.md), *Projects*: what the game charges (Matt, 665; no multiplier beside them, 658). Earth's yards build most
of the fleet at these prices. A sim plays every ship at another price with one arm,
`--content-set projects.@ships.costs=x1.3` ([../simulator-ab.md](../simulator-ab.md)).
These prices are independent of Earth's yard `cost` (production points, `configs/battle.json`:
[arrival-fleets.md](arrival-fleets.md), *Ship costs*): one is the player's price, the other
Earth's.

At the funding cap a ship takes its row's `fund_days`, a little less by the rounding (550, 667; [projects.md](projects.md), *Cost and the most a
day*), whatever its price: about two years for a light, six for a heavy, over several runs.

**A finished ship** (667; `grant_ships`, called by `complete`) writes on its career log entry the fleet it joined (`LogEntry.joined`:
the ships in Earth's fleet with it, and `scouts::fleet_strength` without it and with it, as the Space screen counts them that day). The
view's `project_done` gives it as `ship`, with the row's `story`, its one sentence (every Ships-group row has one, no other row; checked at
load) and `flagship`, true for a row built once a timeline (AEGIS). Display only; the popup: [../ui/ship-popup.md](../ui/ship-popup.md).

## Excess production

**Send excess production to projects** (299): one career setting, on by default, kept
through retirements and falls (`excess_off` in the career, set by `set_excess_funding`). At
the day's clamp ([day.md](day.md), step 11), before anything is cut:

1. Each stock's `keep` is read first (`economy::kept`: its cap, or what it held without
   today's production when over it; energy its cap), and what it would lose, `over = stock
   − keep`: production past a cap and a hard cap's cut. Credits and science have no cap, so
   nothing of them is ever over.
2. What a completed `sell_excess` project sells (the Power Export Treaty: energy) goes to it, all of it, before
   projects get any and whatever the setting (613, Matt); energy then reaches a project only by a set rate. The
   Treaty paid off by step 3 sells what is left that same day.
3. The rest goes to open projects (`unlocked`) still owing the resource (`projects::fund_excess`).
   Each may take what it still owes (a paid-up line nothing), at most its most a day
   (`projects::max_rate`) less what its set rate took today (its actual rate; for a project the day's drain
   completed, whose `up to N` rate ends there, what that took: `today.project_took`): the limit covers both. **The projects the player is funding come first** (506, Matt): those with a rate set on
   any of their costs, whichever resource is over. Only what is past all they may take goes on to
   the other open projects, ships included. Within each of the two groups, too little for all is
   shared by the drain's rule, the same percentage of the most each may take today, up to what it owes
   ([projects.md](projects.md), *Drain*). Never more than `over`, so no stock falls below `keep`,
   and none below its cap.
4. A project the excess pays in full completes there.
5. The clamp cuts what is left (counted as overflow).

The day's takes are kept per project (`Run.project_excess`, replaced at each day's clamp by `fund_excess`, cleared when the
setting is turned off):
the card shows "+N/day from excess" under the bar, and "Done in N days" (`days_to_done`)
counts the last day's excess beside the actual rate, but not of a resource now sold. The switch's hover adds that the
Treaty sells first once it is completed (the view's `excess_sales`; 613). The resource's own rate, at its cap, is
marked "(to projects)" (the view's `to_projects`, the next day's takes summed; 329), muted as
a capped rate is, or "(sold)" when the Power Export Treaty sells it (the view's `sold`;
489). Its tooltip gives each amount a day.

## Actions

- **`set_excess_funding`** `{"type": "set_excess_funding", "on": <bool>}`: turns excess
  funding on or off (always legal).
