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
  One grammar (056): lines are prerequisites, Y and V forks, split sockets, bridges, gates; a
  sector's personality is only how it arranges them (Vigilance: a ladder). Drawn lines and
  prerequisites are one set. Hovering a locked node outlines its prerequisites and the lines
  in, owned and missing apart.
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
    table. Header (year, years to arrival, retirements, "retire now: back online <year>",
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
    the Earth Tech record's base plus 0.25% per positive rank summed (246), to the checked;
    Active even across the checked, times Rationalist. Checkboxes stay, drawn as each
    category's emblem in the Cortex's language, lit when checked; nodes are Cortex nodes with
    hover cards (what a node gave and when). An either/or node is a "Pick one" socket: until
    picked it gives nothing and the nav shows the green dot (since 293 its later nodes no
    longer wait: [earth-tech.md](earth-tech.md));
    the pick holds for the timeline. Header: Passive, Focus, Active tiles; a collapsible
    breakdown; no Unlocks log or NEXT callouts, a time-to-go under each next node.
    Placeholders stay labeled. Spec and defaults: [ui/earth-tech.md](../ui/earth-tech.md).
    224 built passive, the funnel and the Proving Grounds ([rulings/act2.md](act2.md));
    Focus, Active's Experiment Lab runs and the Rationalist multiplier are ruled again (Dec
    4) and not built yet; the view's shape stands.
- **Space battle (Matt, 2026-12-02; 208).** A mock takeover to see whether a cheap model
  carries a picture worth watching; spec [ui/battle.md](../ui/battle.md). Waves, the
  mothership in the last (about wave 5; wave 3 since 232, [act2.md](act2.md)) (destroying it wins); one loss condition, humanity's forces at
  zero (Earth falls with them); a forced takeover on its own clock (about 10 ticks a second,
  about 5 s between waves) with the base frozen; nothing the player does once it is joined
  matters; the model a graph (each unit attacks a subset of the other side, wider for longer
  range) that maps to a 2D picture round Earth.
  - **Design (Matt, 2026-12-02; 209).** The fleet comes from two factors, industry a day and
    combat strength, over a build-up; humanity builds automatically (each ship drawn from the
    unlocked types since 236, [act2.md](act2.md)). Eight ship types, 5 small and 3 big, each a fixed armament of abilities
    (kind, strength, targets, reach); within a size they sum to one budget. The model in
    hh-core, a pure seeded function in `Fx`, run by the view through wasm and by `hh-sim
    battle`. The Moon stays as scenery.
  - **At the arrival (Matt, 2026-12-02; 216; 232; 250).** Act 2's arrival is fought a wave at
    a time since 232, on the Space screen since 250 ([battle.md](battle.md), *The Space
    screen*); the fleet wiped out is the fall.
  - **Defaults (208, 209).** Also opened from the cheats menu (a button, no nav tile); the game
    runs on through the build-up and pauses once battle is joined. A continuous plane, reach
    a distance; the enemy closes to inside its reach. Repair counts double in the budget (at
    par a tender-only fleet won). Mixes from sweeps: among mixes nearly as good as the best,
    the one with the most ability kinds firing at once. The arrival in 2200 (storyline).
    One typed source of the build-up (`BattleSource`), today the mock controls.
  - **One frame a battle (Matt, 2026-12-02; 213).** The battle's frame holds one size from
    start to end: the ships move, the frame doesn't (no follow camera, no grow on joining).
    Ships draw slightly bigger in battle (Matt, 213). Default (213): the frame is the field
    to just past the fleet's leash, waves entering from beyond its edge.
