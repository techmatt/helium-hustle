# Projects: the Ships group and excess funding

Part of [projects.md](projects.md) (299, a sibling page: that one was at the size margin).
The player-built warships, and excess production funding projects. Funding, completion and
rewards otherwise follow projects.md and [projects-rewards.md](projects-rewards.md).

## The Ships group

One project row a warship class (`ship_picket` ... `ship_dreadnought`) and AEGIS, each with
`group: "ships"`: the Projects screen shows them in their own collapsible **Ships** group,
between Global and Forever, as compact cards (the class, its role, how many built this
timeline, the funding rows). A Ships-group row is checked at load: one `ship` reward, scope
`timeline`, and no cost growth.

- **Opened** by `all_now` ([events-conditions.md](events-conditions.md)): `quest_active`
  2.4 Earth's Armada (it holds while Armada is active and for good once done, so in every
  later timeline from day 0) and, for a class, `earth_builds` (Earth's yards build it this
  timeline: the battle config's starting classes, Picket and Cutter, then each Earth Tech
  "-class" row held). AEGIS keeps its Earth Tech row (AEGIS Program) beside Armada's start.
  In timeline 1 the group may open before the first scouts (2160): ships built then wait
  at home.
- **Repeatable at a flat price** (`repeat: {cost_growth: 1}`): every completion adds one
  ship of the class to the timeline's fleet at Earth, at full hull (`projects::grant_ships`),
  and the rates stay on: a line paid in full shows "✓ Funded" and waits, its rate kept, and
  the next ship's lines fill at those rates (409, [projects.md](projects.md), *Drain*). AEGIS completes once a timeline. Built on the Moon: no building
  needed, and Earth's shipyard output and keels are untouched ([scouts.md](scouts.md)).
- **The timeline's**: progress, completion counts and the ships go with a fall, as every
  `timeline` project's ([timeline.md](timeline.md)).
- A program's `fund <project> max` funds them as any project; a ship repeats, so the line
  is done once one of the class has completed this timeline and keeps funding more, while
  `fund <project> max up to N` stops at N (466; [programs-verbs.md](programs-verbs.md), *Fund up
  to N*). Completions count, not ships: A Ship of Your Own's bonus ship is none.
- 2.d A Ship of Your Own completes on the first Ships-group completion of a timeline
  (`ship_built`); its `bonus_ship` sends a second ship of that class, once a career, or
  after an AEGIS the strongest open class by `battle::unit_strength`
  ([events.md](events.md)).

Costs (Matt's placeholders, 299, raised in 300 so a strong run builds about one: three times
299's, twice for the Carrier and Dreadnought so AEGIS stays the dearest; mostly proportional
to strength, material-heavy classes cheaper in credits on purpose; × 3 again in 337 with
each ship three times as strong, [arrival.md](arrival.md), *Scale*). The Picket and Cutter
cost propellant in place of titanium, equal in trade value (Matt, Dec 23; 462). The rows below are the
content's; every cost the game charges is a row's times `projects.ship_price_mult` (327, Matt:
one price per strength for every class, so Earth's yards build most of the fleet; 327 scaled
Earth's shipyard output with it, 339 lowered it alone: [production.md](production.md)).
These prices are independent of Earth's yard `cost` (production points, `configs/battle.json`:
[arrival-fleets.md](arrival-fleets.md), *Ship costs*): one is the player's price, the other
Earth's. The player's rows:

| Class | Credits | Titanium | Propellant | Circuits | He-3 |
|---|---|---|---|---|---|
| Picket | 36,000 | | 1,350 | | |
| Tender | 18,000 | 4,500 | | | |
| Cutter | 72,000 | | 2,700 | | |
| Ranger | 31,500 | 8,100 | | | |
| Hornet | 40,500 | | | 7,200 | |
| Ark | 72,000 | 4,500 | | | 9,000 |
| Carrier | 144,000 | 3,000 | | 3,000 | |
| Dreadnought | 150,000 | 9,000 | | 6,000 | 6,000 |
| AEGIS | 225,000 | 6,000 | | 4,500 | 3,000, and 30,000 energy (300) |

At the funding cap (30 credits, 50 energy and 10 of each other resource a day, projects.md),
a class takes its credits ÷ 30 or its largest material ÷ 10 days, the longer, at the rows'
prices: a Picket 1,200 days, a Tender 600, a Dreadnought 5,000 and AEGIS 7,500 (about 20
years, over several runs); times `ship_price_mult` in play.

## Excess production

**Send excess production to projects** (299): one career setting, on by default, kept
through retirements and falls (`excess_off` in the career, set by `set_excess_funding`). At
the day's clamp ([README.md](day.md), step 11), before anything is cut:

1. Each stock's `keep` is read first (`economy::kept`: its cap, or what it held without
   today's production when over it; energy its cap), and what it would lose, `over = stock
   − keep`: production past a cap and a hard cap's cut. Credits and science have no cap, so
   nothing of them is ever over.
2. That goes to open projects (`unlocked`) still owing the resource
   (`projects::fund_excess`): those with any rate set first, then the rest, each part in
   the screen's order (Global, Ships, Forever; content order within each). Each takes at
   most what it still owes (a funded line nothing), and at most its most a day (`credits_per_day`, `energy_per_day`,
   `other_per_day`)
   less what its set rate took today (its actual rate): the limit covers both. Never more
   than `over`, so no stock falls below `keep`, and none below its cap.
3. A project the excess pays in full completes there.
4. What is left goes to the Power Export Treaty's `sell_excess`, then the clamp cuts the
   rest (counted as overflow).

The day's takes are kept per project (`Run.project_excess`, replaced at each day's clamp by `fund_excess`, cleared when the
setting is turned off):
the card shows "+N/day from excess" under the bar, and "Done in N days" (`days_to_done`)
counts the last day's excess beside the actual rate. The resource's own rate, at its cap, is
marked "(to projects)" (the view's `to_projects`, the next day's takes summed; 329), muted as
a capped rate is, its tooltip the amount a day.

## Actions

- **`set_excess_funding`** `{"type": "set_excess_funding", "on": <bool>}`: turns excess
  funding on or off (always legal).
