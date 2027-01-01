# Rulings: scouts, the alert level and the Space view

Part of Matt's standing rulings ([index](../rulings-battle.md): what **locked** and **default** mean).
Split from [act2.md](act2.md) in 345, since that part was at the size margin. The rules as
built: [rules/scouts.md](../rules/scouts.md); the battle at the arrival and Earth's fleet:
[battle.md](battle.md); shipyards and their output: [shipyards.md](shipyards.md).

- **Scouts and intel (Matt, 2026-12-03; 225;
  [rules/scouts.md](../rules/scouts.md)).** Scouts are swarm ships with no weapons, high hull
  and speed: just another enemy type, one row each in the battle's enemy table, the calendar
  fight's numbers derived from those rows by a stated conversion; two types, Scout and the heavier Surveyor. **They come by a fixed table (Matt, Dec 31; 634, replacing 225's
  1 to 4 every 7 to 9 years and 226's single first wave in timeline 1):** the same flights in every timeline of every
  game, each on its year's first day, a row a flight (`flights` in the config; [rules/scouts.md](../rules/scouts.md)). A
  scout's stops and stays look random but are fixed by the seed, the timeline and its place in the table, never by
  what became of the others ([engine.md](engine.md), *The world doesn't depend on play*). Keeping room
  between scouts may move one stop, never a later one or any day: a moved scout keeps the unmoved trip's days (Matt). A flight's scouts take
  different places, so they split the fleet; arrival waves may carry a scout or two. **Intel:**
  each scout alive raises it a day (no arrival lump); every 2,000 is a rank, and each rank makes the arrival's swarm 1.05
  times as strong against human ships, every wave and every rank alike, and does nothing else (Matt, Dec 30; 599,
  replacing 225's 1.1; the faster growth at high ranks is accepted). **Small ranks, and more of them (Matt, Dec 31; 654, replacing
  5,475 intel and 599's 1.14):** a rank was too coarse: killing a scout a few years sooner usually changed nothing the player
  could see, then once in a while a lot. The curve stays nearly the same and climbs in smaller steps, so every scout killed early
  shows. Accepted, not corrected for: a swarm about 4% stronger on average, as less is lost to rounding down, and rank numbers
  past 20. *(default, 654)* A new rank stays silent: no activity line, popup or sound. **Intel doesn't make the scouts here before the
  arrival harder to kill** (Matt, Dec 30; 608), only those inside the arrival's waves; a fall resets it; shown on the battle screen and adversary
  panel. **Movement** (241: random points, below, replaced 225's named sites): a scout dwells
  a few months at one point, then darts to another; targeting is automatic, the player never
  directs ships. **A ship that reaches a scout stays on it (Matt, Dec 30; 596; replaces 225's and
  241's "fight only where they are"):** its trip takes days, by ship speed (about a week for a
  typical distance), and ends wherever the scout is; it then fires every day until the scout is
  destroyed, going with it when it darts; then another scout or home, by one
  trip. **They never escape, and at most 4 are here at once (Matt, Dec 30; 608; replaces 225's escape after 7 years):**
  a new flight only brings the number up to that; one with no room doesn't come and says nothing, and the later ones still come in their years. The swarm's intel is something the player beats by building ships early.
  *(default, 608)* A flight that doesn't come takes no number. **Timeline 1's first scout waits for the player
  (Matt, Dec 30; 608):** if it comes in a retirement's gap, Earth's ships don't hunt it until the next run begins, its
  intel and alert level counting as usual. That one scout only, on purpose. Why: he retired in 2157 and First Contact and
  The First Kill played back to back. **First contact:** timeline 1's first scout gets story slides (story only: it
  fires nothing, and every ship that comes near goes dark; humanity calls it hostile
  and starts building warships) and opens the battle screen; later flights: 357,
  below. **Production:** K ship points a year from shipyard output (its own
  curve), scaled by the alert level (below, 226, replacing 225's start at the first scout); each type takes its own build time (255), keels laid as production funds them
  (250, [shipyards.md](shipyards.md)); the fleet is cumulative. **Calibration:** 608 sized the scouts' fight so that
  timeline 1's Earth with no help just barely copes. That no longer holds (Matt, Jan 1; 658): slower alert and flatter
  yards leave it weaker, which he accepts, and nothing is resized to make up for it. Why: alert should be something the
  player plans for, and the years before the scouts should count. Everything the player adds still cuts intel. The fight's
  knob stays the calendar's alone (`fight_seconds_per_day`), never the scouts' battle rows, which the
  arrival's waves use ([scaffold-battle.md](../scaffold-battle.md)). A retirement touches none of it: it runs on the calendar through the gap.
  *(defaults, 225)* The Space nav tile (from the first scout ever,
  kept) opens the screen.
  **357 (Matt):** "More Scouts" pops up once a career, at the second flight; later flights get
  only an activity line ("Flight 4 has arrived: 3 scouts"); "Scouts Return" at a new
  timeline's first flight stays.
- **Alert level (Matt, 2026-12-03; 226;
  [rules/production.md](../rules/production.md)).** A bar of 10,000; warship
  output = shipyard output × the bar's fill. The battle screen shows the full shipyard
  output with the alert-level-reduced figure beside it. **The Telescope (Matt, Dec 10; 325;
  amendments 11354-11360):** the bar starts at 0 (`concern_start`, no head start) and runs
  from every timeline's start, one rule for all (timeline 1's: the reveal, where the
  Telescope stands); in timeline 1 the bar, its program reading, the warship launch lines and banners and Ideologies'
  alert line first *show* at the first scout (display only; Dec 11, 330). From timeline 2 on they show, and Space opens,
  from a timeline's first day, with no scout yet (Matt, Jan 1; 658). **Growth:**
  no base rate (removed); the Deep Space Telescope adds a steady rate a day while it counts as
  completed, sized so one standing from a timeline's first day fills about 25% of the bar by the first
  scout year (Matt, Jan 1; 658: was 50%; room under the bar keeps Nationalist and Warn Earth worthwhile); Nationalist rank adds
  rank × a rate a day, only while a run is being played (Matt, Dec 24; 489: nothing on a
  retirement gap's days; what it added stays); each scout alive adds 2 a day (Matt, Jan 1; 658: was 10, which filled the bar by itself about two
  years after the first scouts, so only the years before them depended on the player). The
  Telescope's passive keeps science ×1.1 and lost Nationalist gain ×1.1; its card and the
  Alert help say it raises Earth's alert level. **It never drops for any reason within a timeline (Matt, Dec 24; 489, A18141),** retirement
  included; it starts over at 0 at a fall, which starts a new timeline. *(defaults, 226)* The Nationalist rate is `concern_per_rank` a day per
  positive rank, sized so rank 5 alone fills the bar in 15 years of runs (Matt, Dec 24; 489,
  A18141, replacing 327's 10 years beside the Telescope); the Telescope and the scouts go on
  filling the bar through a retirement's gap, like the rest of the calendar.
- **Warn Earth (Matt, Jan 1; 658; [rules/commands.md](../rules/commands.md), *Warn Earth*).** A command every ideology can
  raise the alert level with, not the Nationalist alone: 2 credits and 1 energy a run, no boredom, +0.75, times the growth
  multipliers every source takes. Open from every later timeline's first day, with no research; not shown in timeline 1.
  At a full bar it does nothing, costs nothing and isn't a failure; an `until done:` is done with it then. No popup, quest or
  screen of its own. The numbers are a baseline to test. *(defaults, 658)* An `if` that skips it leaves its goal unmet while
  the bar isn't full; its description says the gain; "Alert is full" shows where a full `buy`'s words do.
- **The Space view and random points (Matt, 2026-12-04; 241; design doc, Storyline tab;
  replaces 225's named sites).** One fixed, close framing, but for a scout fight, which the camera follows
  (Matt, Dec 12; 339, [ui-views.md](ui-views.md)); no big empty starfield; Earth fills a large part of the frame, the Moon off to one side, every
  place a scout can go inside the frame. Ships big and real, the picked sprites (`space_art`;
  the swarm's from `swarm_art`, since 261 crystal: [art.md](art.md)), each type readable at a glance. Nothing extra unless useful:
  no labeled places (L1-L5, high and low orbit) or rings. **Scouts move to random points:** a
  scout drifts slowly round a random point near Earth for a few months, visibly not still, then
  darts swiftly to a new point away from it; Earth's ships hunt it wherever it goes (596, above),
  and several scouts split the fleet. What looks
  good beats exact parameters. The side panel became 250's column of cards with dropdowns
  ([ui-views.md](ui-views.md), *The Space screen*). Bars: 239's counts still hold; the scouts' timing is 608's (above).
  *(defaults, 241)* A ship with no scout to hunt goes home to Earth and parks in an orbit
  round it (drawn); new ships are built at Earth; the drift is drawn, not a rule.
- **Flights, and 1x at the big moments (Matt, Dec 13; 355).** Player-facing text calls a
  group of scouts a **flight** ("Flight 3's last scout is destroyed"); "wave" is kept only for the
  2200 arrival's waves. The table is `flights` (634); the state, the activity ids and the scene triggers keep `wave`. Game speed drops to
  1x at the career's first scouts (after First Contact's slides); later
  flights don't change it, and the player can speed up again at once. Under each timeline's first arrival wave the
  calendar goes at 1x at most, until the battle is left and the speed before it returns (612:
  [game.md](game.md), *Speed*). *(default, 355)* never
  up from a pause (it resumes at 1x); not under the autoplayer's Click through, waves included.
