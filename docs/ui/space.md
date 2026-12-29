# The Space screen

Act 2's watch on the swarm and Earth's fleet (225; reworked in 241 and 250), and where each
arrival wave is fought. Split from [battle.md](battle.md) (the battle model, its view and
its integration). Rules: [rules/scouts.md](../rules/scouts.md),
[rules/arrival.md](../rules/arrival.md); rulings: [rulings/ui-views.md](../rulings/ui-views.md),
*The Space screen*.

## The field

`SpaceView.tsx` (cards), `spaceDraw.ts` (the field) over `spacePlace.ts` (where each unit is drawn), a takeover; the game runs on behind.
First Contact's slides end on it; the `space` nav tile (from the career's first scout) and the
left column's swarm row open it. **The field** (241): one fixed, close framing of the scouts'
whole area round Earth, the Moon to its upper right, the picked art (`src/assets/space/`,
cut by `experiments/results/241_space_view_rework/cut_sprites.py`, then 261's `cut.py` for the
crystal swarm, the Scout, Surveyor, Drone and Lancer, and AEGIS, the phoenix, drawn twice a
Dreadnought's length; the Resonator keeps 241's sprite); it draws the engine's
`swarm` view tweened by a fractional day (display only): scouts drifting round their points
and darting with a trail. Earth's warships fly as flocks (338, `flock/space.ts`; the look:
[battle-view.md](battle-view.md), *The arrival's picture*): in a slow orbit round Earth between fights,
flying out, and at a scout in a **staged fight**: the hunters ring it and make runs, each
weapon firing at its own period, while the scout darts often and fast to new points away
from them, labeled "staged" with its hull (the calendar's rules unchanged: scouts.md,
*Fire*). A scout destroyed bursts; one gone on its day warps out. **The camera follows a
staged fight** (Matt, Dec 12; 339): it eases in on the bounds of every fight (each scout's
darts and its hunters' ring, a margin round them; at most 2.5× the field's framing, never
past its edge), and back out to the whole field once none is fought (`SpaceFleet.follow`;
`drawSpace`'s `cam`). The flocks (a fought scout too) keep their screen size; Earth, the
Moon and the other scouts zoom with the field.

**The overlay** (Matt, Dec 13; 355: dramatic but restrained; `Overlay`): over the field, the
**countdown** top left in large type ("76.2 years until arrival · 2200"; once begun, the time
to the next wave and the year now: "1.4 years to wave 2 · 2200"), shifting gradually from white to the swarm's red over the last
decade (full red once begun); the **alert level** as a glowing gradient bar top right (Matt,
Dec 14; 368: "Alert 60.9% · shipyards at 60.9% output", its fill the alert's), whose hover
lists each source's rate a day and what each built of the level so far (the engine's
`concern_built`, from `Swarm::concern_from`). Clicking either opens its breakdown as a small
panel over the view (the arrival's waves and this timeline's scouts; the alert's sources a
day, what built it and its fill); Esc, a click outside or a second click closes it.

## The cards

**The fleet strip** (Matt, Dec 28; 542, 555; `FleetMix.tsx`), at the top of the cards and of the
Projects page's Ships group: the combined strength ("with ships being built" while there are some), one bar in the three tracks'
colors, each part with its color's mark and strength, and the colors it has least of (none named when level). From
the engine's `fleet_mix`: Earth's ships and yours, those under construction included. Its hover: each
color's strength split into Earth's and yours, how they combine, and what Earth lays down next. **Ship cards**
(`ShipColor`) wear their color, name the swarm type they deal double to and the one they deal half
to, and the ones in the shortest color carry a "Most needed" tag.

**The cards** (250, Matt's gravitas ruling, [rulings/ui-views.md](../rulings/ui-views.md)): a
column left of the field, each a big headline, one sentence and a **Breakdown** dropdown;
Earth's blue, the Swarm's red. Top down (355: the countdown and alert level moved to the
overlay): **Shipyard output** (output a
year; dropdown, 255: the base, the years' growth since 2100, the level multiplier's rows, the
total, then the growth a year now), **Shipyards** (each keel:
type, progress, ETA at today's output, so small and big ships show different ETAs; the
sentence lists each open type's build time; the fleet as art by type; dropdown: the open
types, the next keel, the ship points retired runs' last credits gave, those unspent and that they top up the ships under construction, 526, 528), **Strength matchup** ("Our fleet N · Wave K ≈ M", the strength estimates of
[rules/arrival.md](../rules/arrival.md); Matt, Dec 12, 344: the fleet at the hull it has now, as
a battle summary counts it, and the next wave to come, none once the last is beaten; a wave after the first that was never fought is "Wave K: ?", 555; Earth's Armada's
measure is the same fleet estimate (348) against wave 1; intel's rank, its bar and "+N a day
from K scouts"; the next wave's makeup by the three types, each in the color that beats it (542);
dropdown: the makeup of the other waves already fought, how the estimate counts, our combat strength ×A, the swarm's at the arrival
(its scale times intel rank's, the multiplier Wave 1's estimate uses, 329), ship tech's rows
and intel's sources) and **Scouts here** (hull,
status, time until each teleports away; dropdown: the scouts gone). Nothing on it is an
action. **Key beats** (`Beats.tsx`): a scout flight's coming (355: "flight" for scouts, "wave" for the arrival's), a flight closing, a launch and a
battle starting show a banner across the top of every view (about 6 s, three at most;
clicks pass through to the controls under it, 297), from the engine's activity notes, dropped while a scene, story page or summary tells
the moment (252); the Space tile pulses while scouts are here.

## The battle ahead

From timeline 2 two small buttons over the field, **Watch** and **Battle ahead** (Matt, Dec 29; 555;
`BattleAhead.tsx`, from the engine's `swarm.battle.ahead`), swap the field for a page of numbers and still bars;
the cards stay. In timeline 1 there are no buttons, since its wave can't be won.

- **Your fleet, if the swarm came today:** the ships at Earth now, a line saying that the ones under construction aren't
  counted, a bar for each color and one for the combined strength.
- **A row for each wave.** Met in any timeline: its strength at today's intel, how much of it is intel's, the word (clear
  win, too close to call, likely lost) and the strength the fleet would have left if it won; the next row starts from that,
  mended. Past a wave it isn't expected to survive: "Your fleet isn't expected to get this far." Never met: "?",
  and no estimate past it.
- **During the arrival,** between waves: beaten waves read "Beaten" and the rest are estimated from
  the fleet as it stands. While a wave plays, the fight takes the screen as below.

Browser check: `experiments/results/555_fleet_strength_and_battle_view/check.mjs`.

## The arrival

**The arrival on this screen** (250): on a wave's day the app opens Space; since 338 a beaten
wave holds no clock, a fall's still does (Matt, Dec 11). `ArrivalBattle` (embedded) replaces the cards with a slim strip (our
ships by type, the swarm's, the strength matchup, waves to come, Skip) and the fight takes the rest
(the matchup: each side's combined strength as the wave began, the summary's "224 vs 100"; Matt,
Dec 12, 344); at
the end a result banner with the battle summary (273, 528: both sides' points, why a wave was lost
and what would help; [battle-summary.md](battle-summary.md); the strip's matchup goes while it
shows, 528) and Continue (after a
fall, on to its scene). The strip's Continue works while the wave plays (398): it skips to
the result and goes on at once. Without the Space
tile (a cheat's arrival before any scout) it keeps the old panel. A wave the rules left
`unfinished` ends at its recorded tick, lost; behind a fall's fight and story the fallen
timeline's last day stays on screen (252).
