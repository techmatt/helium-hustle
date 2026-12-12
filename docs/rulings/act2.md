# Rulings: Act 2's calendar, falls and timelines

Part of Matt's standing rulings ([index](../rulings.md): what **locked** and **default** mean).
A new part (216), since [game.md](game.md) was near the size margin. The rules as built:
[rules/timeline.md](../rules/timeline.md); the story: [storyline.md](../storyline.md). The
battle at the arrival and Earth's fleet: [battle.md](battle.md) (238). Earth Tech:
[earth-tech.md](earth-tech.md) (248).

- **Act 2's projects (Matt, Dec 4; message 8082).** Every Act 2 project is timeline-scoped
  (global): a fall takes it; eternal projects come in Act 3+.
- **Calendar (Matt, 2026-12-02; 216).** 365 days a year; a day is still a tick. A retirement
  costs 5 years (placeholder, until talents shorten it). Act 1 always spans 2100 to 2120 and
  is one run (Matt, 2026-12-07; 288): the calendar is hidden in it, and the retirement at its
  end moves no calendar. Act 2's start sets the date to 2120 on Act 2's first run's first
  day in timeline 1, which runs to the arrival; every later timeline runs from 2100. The
  arrival is a fixed date, about 2200, replacing the draft's countdown from the Telescope and
  the push from Earth Tech and research; it does not move between timelines in Act 2. The
  player sees the arrival date clearly from Act 2's start in timeline 1 and from the first day (day 0) of
  every later timeline, Telescope or not. Story's `calendarYear` gives the real year, so Dr.
  Quinn's forum scene fires at 2140 on its own ([story-ui.md](story-ui.md), *Big beats*).
- **Fast speeds (Matt, 2026-12-02; 216).** 50x and 200x are a permanent research unlock
  (Accelerated Scheduling) costing about 2,000 science; a Cheats toggle, on by default,
  enables them for Matt's debugging ([game.md](game.md), *Speed*).
- **Fall and temporal reset (Matt, 2026-12-02; 216).** When Earth falls the mind is sent back.
  The temporal reset wipes what the design doc's reset table says: everything a retirement
  wipes, plus the calendar, ideology, adversaries' Attention, Earth Tech and persistent
  projects. Funding never survives. **Research goes back to its starting state** (Matt,
  2026-12-03; 219): the career forgets every item bought, kept (career-flag) items and their
  unlocks included, but for the permanent unlocks a ruling makes career-long: Programming
  ([programs.md](programs.md)) and Accelerated Scheduling (above): research lasts a run or
  forever, never a timeline ([game.md](game.md), *Research*; Electrochemistry is an Earth Tech
  row since 248). If later timelines play worse, the sim's timelines play or loadouts
  may be re-tuned. What passes back in phase 1: achievements, programs and
  loadouts, and two **timeline records**:
  - automatic, permanent pass-downs, each leveling off (the credit record by its ceiling; the
    investment record with no rank limit since Matt, Dec 8, 295, its factor leveling off by
    itself), named apart from a run's bests, and shown as their own strip on the Timeline view;
  - both count from the timeline's start: timeline 1's from the Act 2 reveal, not Act 1's
    runs (Matt, Dec 3; 234);
  - the best timeline's total credits give a credit multiplier;
  - each axis's summed positive investment gives a rank that lowers that axis's loss factor,
    which Matt reads as the Fund cross-penalty it takes (message 6840: "fund rationalists,
    then in the next timeline, rationalist 'downranking' won't hurt you as much");
  - both formulas are placeholders, closed-form, with their params in config.
  - **The wave bonus (Matt, Dec 10; 324).** A timeline's wave bonus is `1 +
    record_wave_bonus × W` (0.1; W its arrival waves won, wave 1 lost: 0), additive, any
    act's waves, so a "wave run" competes with a "metrics run". It multiplies each record's
    effect, not its stored value (the credit term, not the leading 1; the rank term in the
    cross-penalty divisor; the Earth Tech Focus base; the Insight carried). Each record is
    the ended timeline with the best boosted effect, chosen per record, so records may come
    from different timelines. The summary and the records' help text show each record's
    bonus and source, "×1.2 (2 waves)", in full sentences.
  - *(defaults, 324)* A boosted Earth Tech base may pass `record_focus_max` (Focus's whole
    share stays at most 1); on equal boosted effects the larger raw measure, then the
    earlier timeline, holds the record.

  After each fall a **timeline summary**, like the retirement summary, shows what improved
  against the prior timeline and what that does; it follows the first-fall scene or the
  later-falls modal. Timeline 2 then starts at 2100.
- **Scouts and intel (Matt, 2026-12-03; 225;
  [rules/scouts.md](../rules/scouts.md)).** Scouts are swarm ships with no weapons, high hull
  and speed: just another enemy type, one row each in the battle's enemy table, the calendar
  fight's numbers derived from those rows by a stated conversion; two types, Scout (from
  2160) and the heavier Surveyor (from about the 2180s). They come in **waves of 1 to 4 every
  7 to 9 years** from 2160 until the arrival, count and gap seeded; a wave's scouts take
  different places, so they split the fleet; arrival waves may carry a scout or two. **Intel:**
  each scout alive raises it a day (no arrival lump); each rank makes swarm ships about 1.1x
  stronger against human ships; a fall resets it; shown on the battle screen and adversary
  panel. **Movement** (241: random points, below, replaced 225's named sites): a scout dwells
  a few months at one point, then darts to another; Earth ships fight only where they are and
  travel by ship speed; targeting is automatic, the player never directs ships. **Escape:** a scout not destroyed within 7
  years teleports away. **First contact:** timeline 1's first scout gets story slides (it
  destroys a batch of Earth's cargo and trade ships, story only; humanity calls it hostile
  and starts building warships) and opens the battle screen; every later scout, any
  timeline, a modal. **Production:** K ship points a year from shipyard output (an Earth Tech
  track), scaled by the alert level (below, 226, replacing 225's start at the first scout); every ship takes one build time, keels laid as production funds them
  (250, shipyards.md); the fleet is cumulative. **Calibration:** with production just started the first
  scout most likely escapes, the next falls in about 5 years, later ones faster, closed-form
  (scaffold). A retirement touches none of it: it runs on the calendar through the gap.
  *(defaults, 225)* The Space nav tile (from the first scout ever,
  kept) opens the screen; one modal a wave, not a scout; K from the Industry track's points.
- **Alert level (Matt, 2026-12-03; 226;
  [rules/scouts.md](../rules/scouts.md)).** A bar of 10,000; warship
  output = shipyard output × the bar's fill. The battle screen shows the full shipyard
  output with the alert-level-reduced figure beside it. **The Telescope (Matt, Dec 10; 325;
  amendments 11354-11360):** the bar starts at 0 (`concern_start`, no head start) and runs
  from every timeline's start, one rule for all (timeline 1's: the reveal, where the
  Telescope stands); the bar, timeline 1's warship launch lines and banners and Ideologies'
  alert line first *show* at the first scout (display only; Dec 11, 330). **Growth:**
  no base rate (removed); the Deep Space Telescope adds a steady rate a day while it counts as
  completed, sized so one standing from day 0 fills about 60% of the bar by the first
  scout year (326, Matt, Dec 10: was a third; room under the bar keeps Nationalist worthwhile); Nationalist rank adds
  rank × a placeholder rate a day, at any time; each scout alive adds 10 a day. The
  Telescope's passive keeps science ×1.1 and lost Nationalist gain ×1.1; its card and the
  Alert help say it raises Earth's alert level. It never falls, ignores retirements, and
  starts over at 0 at a fall. The first wave is always a single scout in timeline 1. *(defaults, 226)* The single first
  wave is timeline 1's only (later ones draw theirs); the Nationalist rate is `concern_per_rank` a day per
  positive rank (Matt, Dec 7; 283: lowered so the Nationalist matters to the fleet without
  deciding it alone; 327: raised, rank play worthwhile: [battle.md](battle.md)); the bar grows through a retirement's gap like the rest of the calendar.
- **The Space view and random points (Matt, 2026-12-04; 241; design doc, Storyline tab;
  replaces 225's named sites).** One fixed, close framing: no camera moves,
  no big empty starfield; Earth fills a large part of the frame, the Moon off to one side, every
  place a scout can go inside the frame. Ships big and real, the picked sprites (`space_art`;
  the swarm's from `swarm_art`, since 261 crystal: [art.md](art.md)), each type readable at a glance. Nothing extra unless useful:
  no labeled places (L1-L5, high and low orbit) or rings. **Scouts move to random points:** a
  scout drifts slowly round a random point near Earth for a few months, visibly not still, then
  darts swiftly to a new point away from it; Earth's ships hunt it wherever it goes, still
  travel and fight only where they are, so several scouts still split the fleet. What looks
  good beats exact parameters. The side panel became 250's column of cards with dropdowns
  ([ui-views.md](ui-views.md), *The Space screen*). Bars: 225's scout timing and 239's counts still hold.
  *(defaults, 241)* A ship with no scout to hunt goes home to Earth and parks in an orbit
  round it (drawn); new ships are built at Earth; the drift is drawn, not a rule.
- **No Act 3+ draft in Act 2 (Matt, 2026-12-03; 219).** Acts 3 to 5's draft content stays out
  of Act 2's reach (the Chorus, a fifth Earth Tech track, is Act 3+: [earth-tech.md](earth-tech.md)).
- **Act 2 alignment (Matt, 2026-12-02; 216).** [arc.md](../arc.md) maps Act 2's story
  beats (The countdown to Silenced, listed in [storyline.md](../storyline.md)) to
  what phase 1 builds; a beat with no mechanic yet is marked unbuilt.
- **Act 2's main quest line (Matt, Dec 5; 258).** It holds only what the player must achieve;
  beats that come with time (the countdown, scouts, the arrival, Dr. Quinn's scenes) are
  scenes and banners, never quests. The chain: **The Lunar Frontier** (a Proving Grounds),
  **Artificial Cognition** (a global project, sized as a deliberate economic goal; its first
  completion opens Introspect and the Cortex for good, replacing Earth Tech's Introspection
  row; back every later timeline, rebuilt it boosts the Cortex: placeholder Insight +25%),
  **Feed the Yards** (299: 50 full pads launched in one timeline, earlier launches counting, set
  from a timeline 1 read: the generalist has 0 when it opens in 2177; its reward, for good, is the
  shipments bonus to shipyard output, which gives nothing and hides its line until then),
  **Earth's Armada** (Earth's fleet strength a share of the first wave's: placeholder; since 281 all of it, an even fight on 278's
  estimate, about where half fell on the old one; since 299 it opens the Ships group),
  **First Encounter** (beat wave 1; opens after the first fall, so timeline 2+'s goal),
  **Silence the Resonator** (destroy the mothership; ends Act 2). **Wave achievements (Matt,
  Dec 7; 290; placeholders):** wave 1 beaten gives +1,000 credits on the first run of later
  timelines, wave 2 Earth Tech growth +10%, wave 3 opens Act 3 (none yet: a record); their own
  Achievements section, "??" until the arrival has been seen, shown by cheats
  ([rules/achievements.md](../rules/achievements.md)). *(defaults, 290)* Earned on the wave's
  first win in any timeline; wave 1's credits apply from the next timeline's first run. **Fleet strength** shown is
  an estimate (since 319 each type's measured worth stands in for counters and pairs): the Space screen's strength card "Our fleet N ·
  Wave 1 ≈ M", the timeline summary the fleet's at the arrival. **The Countdown modal** (HELIOS's
  voice) ends Act 2's opening scene; the rule that retirements cost years is the Timeline
  view's text. Its narrative says "in eighty years" and the modal shows the date as a UI line
  (amendment 8409: narrative carries no digits). *(defaults, 258)* Fleet strength: Σ √(hull ×
  fire a second) a unit at its side's multiplier, wave 1 at today's intel with intel's extra
  units; **small numbers (Matt, Dec 6; 281):** one display scale on every estimate, wave 1
  about 100 (a pure rescale: ratios, odds and outcomes unchanged); no main quest open between Earth's Armada and timeline 1's fall; quest ids
  `qexperiments_service` and `qsilenced` kept, retitled; the Drones text a modal beat in 2199,
  timeline 1; the +25% on every completion, the first's too.
- **Act 2's steps to the fleet (Matt, Dec 8; 299).** Side quests **Know Thyself** (after
  Artificial Cognition: 3 talent points spent; +1 talent point for good) and **A Ship of Your
  Own** (beside Earth's Armada: one Ships project completed; once, a second ship of that class,
  or after an AEGIS the strongest other open class). Side rewards like these happen once: no
  small standing bonuses filling hover text. **Skipping a main quest:** when a later main
  quest's goal is met, every unfinished main quest before it in the same act completes too,
  silently (no modal or scene; rewards and unlocks given), then the later one completes as
  usual; only goals ordinary earlier play can't meet skip, and a fall alone skips nothing.
  *(default, 299)* Only First Encounter and Silence the Resonator skip (`skips_earlier`);
  Armada's fleet share does not, since ordinary fleet growth can meet it early.
  **Timeline 1's loss is certain:** in timeline 1 only, wave 1 keeps spawning until Earth's
  fleet is gone; the repeats stay out of the displayed strength, the odds and Armada's goal.
- **Act 2's yardsticks (Matt, Dec 6; 273).** Timeline 1 is a tutorial; **timeline 2 is the
  barometer** for Act 2: sim bars and pacing reads are judged on timeline 2. A reasonably
  skilled player beats the first mothership in **about 4 timelines** (a few pushing the
  tracked records, then a ship timeline; 331: the strongest player's, [battle.md](battle.md)). **Automation carries timeline length.** The arrival
  battle's own: [battle.md](battle.md), *Nothing wins at random*.
