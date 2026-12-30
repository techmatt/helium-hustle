# Rulings: mock views (UI built ahead of its system)

Part of Matt's standing rulings ([index](../rulings.md): what **locked** and **default** mean).
Views built as UI only, on placeholder data behind cheats, before the engine system they show
exists. Split from [ui.md](ui.md) when that part filled (179).

- **Cortex mock (2026-11-22).** Real since 223 ([cortex.md](cortex.md)): its look stands for
  the real view, its mock data and debug toggles are gone. Contrast first: inside the wheel's rim a plain solid ground per
  theme; decoration (bezel, corona, neurons) only outside the rim. It follows the app's
  theme. The Grand Theorems sit left of the wheel in a framed brass case, clear of the nav,
  centered on the core. Pair Theorems join non-adjacent sectors (a pentagram); bridges join
  neighbors (057). A socket's or fan's part switches with one click, free.
  One grammar (056): picks are split sockets, bridges are crossings, and the drawn lines and
  the rule's are one set; what a line opens, and the layout: [cortex.md](cortex.md). Hovering a
  locked node outlines every talent that would open it and the lines to them, owned and missing
  apart.
  Not built: an Act 4 upgrade lets a fan hold several parts at once.
- **Timeline and Earth Tech views (Matt, 2026-11-30; 179).** Both built to finished quality
  as UI only, on placeholder data, ahead of the calendar and Earth Tech systems. **Both are
  real now:** Earth Tech since 224 (`view.earth_tech`, the engine's `earth_lab` tile), the
  Timeline since 243 (below). Specs: [ui/timeline.md](../ui/timeline.md),
  [ui/earth-tech.md](../ui/earth-tech.md). The mock sources, cheats tiles and MOCK states
  are gone.
  - **Pass 2 (Matt, 2026-11-30; 181)**, superseded by 243 where they differ: milestones by
    type, a runs table, no stats strip (the bottom bar has it).
  - **The real Timeline (Matt, 2026-12-04; 243).** One Timeline view, from the old panel and
    the mock: a takeover the engine's `timeline` tile opens; no intro paragraph or stats
    table. Header (year, years until the swarm arrives, retirements, "retire now: back online <year>",
    Retire); hovering Retire anywhere draws a ghost gap and updates the header; the run bar
    (runs solid, gaps hatched with their years, Now and arrival, timeline 1's Act 1 band
    "before the calendar"); one chart under it, Earth Tech by default, toggled to fleet
    strength, ideology (three lines, scores fading across each gap) or credits; one
    milestone row (Earth Tech, quests, scouts; research and projects only with Details, off
    by default; "+N" clusters expand on hover); a run table (a click lights the run); what
    passes down in plain words; past timelines as faded bars with their outcome; Compare, off
    by default, overlays the best past timeline's bar and curve, dashed; hover cards, no
    details pane. The engine records each timeline's chronicle for it ([rules/timeline.md](../rules/timeline.md)).
    *Defaults (243):* the bottom bar's calendar shows "retire now: back online" while any Retire is
    hovered; no played-out retirement (181's 1.5 s gap and Continue); the chart's fleet is the
    fleet strength estimate (Matt, Dec 6; 281: was the warships' costs summed); Compare's best is the most credits earned; an Act 1 gap is as
    wide as its days.
  - **Earth Tech, round 2 (Matt, 2026-12-03; 220).** The design's four categories (Industry,
    Space, Society; Fringe opened by Dr. Quinn's scene since 248, and not shown at all until
    it opens, nothing hinting at it: Matt, 2026-12-07; 289). Three sources: Passive even across all (default: the open ones); Focus,
    the Earth Tech record's base and the institutes' part (246, 448), to the checked;
    Active even across the checked. Checkboxes stay, drawn as each
    category's emblem in the Cortex's language, lit when checked (the three the Cortex also draws are read from
    its one glyph set: Matt, Dec 27; 521, replacing 220's hand copies); nodes are Cortex nodes with
    hover cards (what a node gave and when). An either/or node is a "Pick one" socket (its "Pick one" tag only while the
    choice waits: Matt, Dec 15; 374): until
    picked it gives nothing and the nav shows the green dot (since 293 its later nodes no
    longer wait: [earth-tech.md](earth-tech.md));
    the pick holds for the timeline. Header: Passive, Focus, Active tiles; a collapsible
    breakdown; no Unlocks log or NEXT callouts, a time-to-go under each next node.
    No node card is labeled a placeholder (Matt, Dec 15; 374: Acts 1-2 show no placeholder
    label). Spec and defaults: [ui/earth-tech.md](../ui/earth-tech.md).
    224 built passive, the funnel and the Proving Grounds ([earth-tech.md](earth-tech.md));
    237 built Focus ([earth-tech.md](earth-tech.md)); Active's
    Experiment Lab runs are ruled again (Dec 4) and not built yet; the view's shape stands.
- **Space battle (Matt, 2026-12-02; 208).** Began as a mock takeover to see whether a cheap
  model carries a picture worth watching; spec [ui/battle.md](../ui/battle.md). Waves, the
  mothership in the last (about wave 5; wave 3 since 232, [battle.md](battle.md)) (destroying it wins); one loss condition, humanity's forces at
  zero (Earth falls with them); a forced takeover on its own clock (about 10 ticks a second,
  about 5 s between waves; the base frozen until 338, *Flocks* below); nothing the player does once it is joined
  matters; the model a graph (each unit attacks a subset of the other side, wider for longer
  range) that maps to a 2D picture round Earth.
  - **Design (Matt, 2026-12-02; 209).** The fleet comes from two factors, industry a day and
    combat strength, over a build-up; humanity builds automatically (what it
    builds: [battle.md](battle.md)); its ship types since 542: [battle-fleets.md](battle-fleets.md). The model in
    hh-core, a pure seeded function in `Fx`, run by the view through wasm and by `hh-sim
    battle`. The Moon stays as scenery.
  - **At the arrival (Matt, 2026-12-02; 216; 232; 250).** Act 2's arrival is fought a wave at
    a time since 232, on the Space screen since 250 (*The Space screen*, below); the fleet wiped out is the fall.
  - **The mock deleted (Matt, Dec 15; 372).** "Delete the Space battle mock (wired into
    nothing)." The Cheats menu's Space battle button and its takeover (the build-up, its
    placeholder controls, Join battle, its held-frame battle) are gone; the arrival's replay
    keeps the readouts, banners and icons.
  - **Defaults (208, 209).** A continuous plane, reach
    a distance; the enemy closes to inside its reach. The arrival in 2200 (storyline).
  - **One frame a battle (Matt, 2026-12-02; 213)** was the mock's; it went with it.
  - **Flock fights follow the action (Matt, Dec 12; 339), replacing 213's held frame.**
    Arrival waves, their replays (the fall's last wave too) and scout fights take 336's
    prototype follow camera: a wave's frames Earth and every craft, eased; the Space field
    eases in on a scout fight's bounds and back out after. *(default, 339)* The
    1.25× craft scale dropped: craft are drawn in screen pixels, so no zoom shrinks them,
    and the prototype Matt approved drew them at 1×.
- **The Space screen (Matt, Dec 4; 250; spec [ui/space.md](../ui/space.md)).** Gravitas: important beats can't be missed, things feel big, details sit in
  dropdowns. **No longer a placeholder (Matt, Dec 15; 373):** no PLACEHOLDER badge on its
  title, no placeholder note under the cards. **Layout:** a column of cards left of the Earth image (the image may shrink a
  little), each a big headline number, one plain sentence and a dropdown with the breakdown;
  Earth's cards blue, the Swarm's red. **Overlay (Matt, Dec 13; 355):** dramatic but
  restrained, on the Earth image: the countdown top left over space in large type ("76.2
  years until arrival · 2200"), shifting toward red over roughly the last decade; the alert
  level (Matt, Dec 14; 368) a prominent glowing gradient bar at the top ("Alert 60.9% ·
  shipyards at 60.9% output"), its hover each source's rate a day and its share of the
  level so far (the engine keeps those totals); clicking either opens its breakdown as a
  small panel over the view. The cards,
  top down: shipyard output (realized ship points a year; full
  output and its sources); shipyards (each ship under construction with type, progress and
  ETA; the fleet as ship icons by type); the strength matchup ("Our fleet N · Wave K ≈ M" since 344,
  intel's rank, its bar to the next and "+N a day from K scouts"; each source); the scouts
  here, each with its time until it teleports away. **Clearer cards (Matt, Dec 30; 596):** the
  scouts' card goes first while any is here; the fleet's strength stands in one place, the
  matchup's headline ("Our fleet 8, 16 with ships being built"), with 542's color bar under it (its strip
  stays on Projects only) and "Uneven colors lower the total." while they are; a ship output
  can't fund at full speed says so; a line explains a light ship's wing; no number is said twice. **Key beats:** a scout's arrival, a wave
  closing, a ship launched and a battle starting show a banner across the top of every view;
  the Space tile pulses while scouts are here; first-of-kind beats keep their modals.
  **Battle here:** an arrival wave is fought on the Space screen, not a separate panel: on its
  day the game switches to Space, the calendar pauses while it plays (until 338: it runs on,
  *Flocks* below), the cards collapse to a
  slim strip of battle cards (our ships, theirs, the strength matchup as combined strengths
  (Matt, Dec 12; 344), waves to come) so the
  fight gets most of the screen, then a result banner with Continue (or the fall's scene).
  Continue works from the start, skipping to the result (Matt via 398, 322's deferred row;
  spec [ui/battle-view.md](../ui/battle-view.md)).
  *(defaults, 250)* A banner stays about 6 seconds, clicks passing through it to the controls under it
  (297), three at most; a wave
  closes when its last scout is gone (destroyed or teleported away).
- **Flocks (Matt, Dec 11; 338; spec [ui/battle-view.md](../ui/battle-view.md), *The arrival's picture*;
  336's prototype approved).** The Space view draws arrival waves, scout fights and the fall's
  wave as flocks. Light ships fly as a flock of craft (542: the Tender too); heavy ones (the Ranger too),
  the Scout, the Surveyor and the mothership as single ships; Drones
  loose organic clouds, Lancers tight packs; the mothership releases drones. Craft a flock fixed
  (no slider), about 6 for Earth and 8 a Drone, grown to suit 337's stronger ships; craft
  follow hull, so losses show. One color for Earth's trails, shots and rings, the opposite
  for the swarm's, and distinct motion: disciplined wings peeling off for strafing runs
  against an organic cloud. **No idle drifting:** a flock with nothing in range closes at
  full speed or makes runs (rules may change for it if the strongest player's median first
  fall stays about where it was; 338's pace-until-contact moved it about a timeline earlier,
  so the picture does it: [ui/battle-view.md](../ui/battle-view.md)). Between fights Earth's flocks hold a
  slow orbit round Earth. **The scout fight is the calendar's (Matt, Dec 30; 596; replaces 338's
  "staged" fight and its label):** a ship on its way flies out from Earth fast, hunters on a
  scout always chase and fire, however it darts, and nothing drifts toward a scout. Its label is
  the scout's name, number and hull, as on its card ("Scout #2 · 79%"). Its small dodges away
  from the hunters stay display only. **A scout with no ship on it scans Earth**, a restrained
  sweep that must not read as an attack. **The Earth turns** very slowly, at one real-time pace at every
  game speed, like a globe on its axis: its lit side, night and rim stay put, and so does the Moon
  (Matt, Dec 30; 596; he may take it back). *(default, 596)* It stands still while the game is paused. **A wave plays at a fixed watchable speed** whatever the game speed, with
  Skip; **the game doesn't pause.** No effects-quality setting. The prototype page deleted
  once shipped. *(defaults, 338)* Earth azure, the swarm orange-red (Matt to adjust); 8 craft
  an Earth wing; the prototype's follow camera (Matt, Dec 12; 339, above); a beaten
  wave holds no clock, a fall still does; a newer wave replaces one still showing; a story
  page that day shows over the wave, which waits behind it.
