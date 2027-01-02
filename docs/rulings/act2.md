# Rulings: Act 2's calendar, falls and timelines

Part of Matt's standing rulings ([index](../rulings.md): what **locked** and **default** mean).
A new part (216), since [game.md](game.md) was near the size margin. The rules as built:
[rules/timeline.md](../rules/timeline.md); the story: [storyline.md](../storyline.md). The
battle at the arrival and Earth's fleet: [battle.md](battle.md) (238). Earth Tech:
[earth-tech.md](earth-tech.md) (248). Scouts and intel, the alert level and the Space view:
[scouts.md](scouts.md) (345). The quests that teach and the lasting side quests:
[act2-quests.md](act2-quests.md) (564).

- **Act 2's projects (Matt, Dec 4; message 8082).** Every Act 2 project is timeline-scoped
  (global): a fall takes it. One exception, ruled later: Lasting
  research is kept for good ([earth-tech.md](earth-tech.md), *Permanent unlocks*).
- **Calendar (Matt, 2026-12-02; 216).** 365 days a year; a day is still a tick. A retirement
  costs 8 years (Matt, 2026-12-14; 358: was 5, his placeholder); Serenity's talent cuts 1 year,
  Fringe ×0.6 and achievement row 2 ×0.9 stay. Ideology's half-life is set with the gap
  ([retirement.md](retirement.md), 548; ATLAS runs by the calendar: Matt, Dec 23; 477). Act 1 always spans 2100 to 2120 and
  is one run (Matt, 2026-12-07; 288): the calendar is hidden in it, and the retirement at its
  end moves no calendar. Act 2's start sets the date to 2120 on Act 2's first run's first
  day in timeline 1, which runs to the arrival. **Every later timeline starts in 2120 too (Matt, Dec 30;
  598):** the game is a lot to plan, so this cuts about a run from each, and leaves one rule: the
  player always has eighty years. The
  arrival is a fixed date, about 2200, replacing the draft's countdown from the Telescope and
  the push from Earth Tech and research; it does not move between timelines in Act 2. The
  player sees the arrival date clearly from Act 2's start in timeline 1 and from the first day (day 0) of
  every later timeline, Telescope or not. Story's `calendarYear` gives the real year, so Dr.
  Quinn's forum scene fires at 2140 on its own ([story-ui.md](story-ui.md), *Big beats*).
- **Fast speeds (Matt, 2026-12-02; 216; Dec 29; 563).** 50x and 200x are two permanent research
  unlocks, on sale from Friends in High Places in Act 1: Accelerated Scheduling (500 science) for 50x, then Priority
  Scheduling (1,000; placeholder name) for 200x, the prices placeholders. Cheats offer neither: a
  toggle did until 563 ([game.md](game.md), *Speed*).
- **Fall and temporal reset (Matt, 2026-12-02; 216).** When Earth falls the mind is sent back.
  The temporal reset wipes what the design doc's reset table says: everything a retirement
  wipes, plus the calendar, ideology, ATLAS's cycle, Earth Tech and persistent
  projects. Funding never survives. **Research goes back to its starting state** (Matt,
  2026-12-03; 219): the career forgets every item bought, kept (career-flag) items and their
  unlocks included, but for the permanent unlocks a ruling makes career-long: the three program
  researches ([programs.md](programs.md)) and the two fast speeds' (above): research lasts a run or
  forever, never a timeline but for Resonance Theory ([game.md](game.md), *Research*; Electrochemistry is an Earth Tech
  row since 248). If later timelines play worse, the sim's timelines play or loadouts
  may be re-tuned. What passes back in phase 1: achievements, programs and
  loadouts, and **timeline records**, the first two:
  - automatic, permanent pass-downs, each with diminishing returns but the Insight record, a flat share (the credit record without a ceiling, Matt, 550; the
    investment record with no rank limit since Matt, Dec 8, 295, its factor leveling off by
    itself), named apart from a run's bests, and shown as their own strip on the Timeline view;
  - both count from the timeline's start: timeline 1's from the Act 2 reveal, not Act 1's
    runs (Matt, Dec 3; 234);
  - the best timeline's total credits give a credit multiplier, `(1 + C / 1,000,000) ^ 0.35` with no
    ceiling (Matt, Dec 28; 550; replaces 525's half at 3,000,000 and ×2 ceiling), `C` counted before the
    record's own multiplier, so repeating a timeline never raises it; the wave bonus stays;
  - each axis's summed positive investment gives a rank that lowers that axis's loss factor,
    which Matt reads as the Fund cross-penalty it takes (message 6840: "fund rationalists,
    then in the next timeline, rationalist 'downranking' won't hurt you as much"). 0.02 per rank
    (Matt, Dec 27; 528; was 0.1): the record was too strong for too little effort, and playing
    several ideologies should not be straightforward before Act 3. The page states it as a
    percent less, naming the two other ideologies;
  - both formulas are placeholders, closed-form, with their params in config.
  - **The wave bonus (Matt, Dec 10; 324).** A timeline's wave bonus is `1 +
    record_wave_bonus × W` (0.1; W its arrival waves won, in timeline 1 too: 625), additive, any
    act's waves, so a "wave run" competes with a "metrics run". It multiplies each record's
    effect, not its stored value (the credit term, not the leading 1; the rank term in the
    cross-penalty divisor; the Earth Tech Focus base; the Insight carried). Each record is
    the ended timeline with the best boosted effect, chosen per record, so records may come
    from different timelines. The Timeline view and the records' help text show each
    record's bonus and source, "×1.2 (2 waves)", in full sentences (the timeline's end
    summary only what changed: Matt, 357).
  - **Carried is never gained (Matt, Dec 27; 534).** What is carried into a timeline never counts
    toward that timeline's own total: every record and achievement counts only what was gained in its
    own run or timeline, because a carry that counts itself builds on itself. What a player does with
    a carry does count: talents spent from carried Insight are spent in this timeline (Full Mind), and
    a start that makes a goal easier is what timelines are for. Buildings granted at a run's start
    count for Boomtown ([achievements.md](achievements.md)).
  - *(defaults, 324)* A boosted Earth Tech base may pass `record_focus_max` (Focus's whole
    share stays at most 1); on equal boosted effects the larger raw measure, then the
    earlier timeline, holds the record.

  After each fall a **timeline summary**, like the retirement summary, shows what improved
  against the prior timeline and what that does; it follows the first-fall scene or the
  later-falls modal. Timeline 2 then starts in 2120.
- **The game holds only what is designed (Matt, Dec 30; 609; replaces 219's "no draft in Act 2's reach").** The
  placeholders for later acts are deleted, not hidden; those acts live only in the design doc. The first arrival
  won plays the end of Act 2, closing on the card "To be continued", and play goes on ([story-ui.md](story-ui.md),
  *The end of Act 2*). A save whose state holds a field since removed is set
  aside, in any act, with no conversion (which revisions still load: [engine.md](engine.md), *Saves*).
- **Act 2 alignment (Matt, 2026-12-02; 216).** [arc-act2.md](../arc-act2.md) maps Act 2's story
  beats (the design doc's, The countdown to Silenced) to
  what phase 1 builds; a beat with no mechanic yet is marked unbuilt.
- **The Lunar Frontier removes 400 boredom, once ever (Matt, Dec 28; 548),** to help a player who
  struggles in the first Act 2 run. Flat: no rank, talent or modifier changes it. What is left over
  under 400 is lost, accepted: never banked, and the cap isn't raised for it.
- **Act 2's main quest line (Matt, Dec 5; 258).** It holds only what the player must achieve;
  beats that come with time (the countdown, scouts, the arrival, Dr. Quinn's scenes) are
  scenes and banners, never quests. The chain: **The Lunar Frontier** (a Proving Grounds),
  **Artificial Cognition** (a global project, sized as a deliberate economic goal; its first
  completion opens Introspect and the Cortex for good, replacing Earth Tech's Introspection
  row; back every later timeline, rebuilt it boosts the Cortex: placeholder Insight +25%),
  **Parallel Processing** and **Letting Go** (564: [act2-quests.md](act2-quests.md)),
  **Feed the Shipyards** (only launches made while it is open count, 363: counting the whole
  timeline's, a steady shipper finished it the day it opened; 30 full pads, any cargo: Matt, Dec 30; 590:
  at 12, Matt's own play opened the next quest in 2152, years before the first scouts;
  exact timing isn't critical, as players will be at vastly different stages; its reward, for good, is the
  shipments bonus to shipyard output, which gives nothing and hides its line until then), **The Base Runs Itself** (564), **Busy Skies** (Earth's fleet
  strength at the first wave's: since 281 an even fight; opens once a timeline has ended, so timeline 2+'s goal),
  **First Encounter** (beat wave 1),
  **Silence the Resonator** (destroy the mothership; ends Act 2). *Feed the Shipyards (Matt, Dec 29;
  582; was Feed the Yards, before Letting Go):* a player can reach it around 2151 in timeline 1, when
  almost nobody believes the date, so its story is freighters and stations short of metal and fuel,
  not a fleet. Letting Go first, since it always needs a new run (595): the calendar is then nearer the
  first scouts. *Busy Skies waits for timeline 2 (Matt, Dec 30; 602; kept in 625):* its goal, wave 1's
  strength, is unknown until met ([battle.md](battle.md)). Wave 1 beaten in timeline 1 (625) completes First Encounter and skips
  Busy Skies, as any won wave skips what is before it, though neither's turn has come, so neither's story is told (629); Silence the Resonator opens there and stays the quest. No goal is locked to a year: a fast player would have no main quest for years. *Busy Skies' story (Matt,
  Dec 30; 609; replaces 590's, which left out war and the arrival; was Earth's Armada, id `qearths_armada`):* it
  always opens after a fall, so the player has seen the swarm and the story says so. It can open in any year of a
  later timeline, so story and payoff must read true in 2120 and in 2190. No hint about mixing colors: the
  Ships group and the Space screen explain it. **Wave achievements (Matt,
  Dec 7; 290; placeholders):** one a wave, their rewards in
  [tables/achievements.md](../tables/achievements.md) (wave 3's is a record only: 609); their own
  Achievements section, "??" until the arrival has been seen, shown by cheats
  ([rules/achievements.md](../rules/achievements.md)). *(defaults, 290)* Earned on the wave's
  first win in any timeline; wave 1's credits apply from the next timeline's first run. **Fleet strength** shown is
  an estimate (since 555 its three colors combined, [battle-fleets.md](battle-fleets.md)): the Space screen's strength card "Earth's fleet N ·
  Wave K ≈ M" (344), the timeline summary the fleet's at the arrival. **One estimate (Matt
  approved 345's E1; 348):** each ship at its hull now (√ of its hull share), for Busy Skies'
  `fleet_share`, the chart, the summary and the Space screen alike. **The Countdown modal** (HELIOS's
  voice) ends Act 2's opening scene; the rule that retirements cost years is the Timeline
  view's text. Its narrative says "in eighty years" and the modal shows the date as a UI line
  (amendment 8409: narrative carries no digits). *(defaults, 258)* Fleet strength: Σ √(hull ×
  fire a second) a unit at its side's multiplier, wave 1 at today's intel; **small numbers (Matt, Dec 6; 281):** one display scale on every estimate, the one that had wave 1 at
  100 at intel rank 0 (Matt, Dec 13; 355), kept as wave 1 grew to 130 (625); no main quest open between The Base Runs Itself and timeline 1's fall; quest ids
  `qexperiments_service` and `qsilenced` kept, retitled; The Swarm (Matt's text; 609) a modal beat in 2199,
  timeline 1; the +25% on every completion, the first's too.
- **Act 2's steps to the fleet (Matt, Dec 8; 299).** Side quests **Know Thyself** (after
  Artificial Cognition: 3 talent points spent; +1 talent point for good) and **A Ship of Your
  Own** (with the Ships group, in whichever timeline Earth Tech opens the first class, 625: one Ships project completed; once, 2,000 Science: test data
  from the first warship built on the Moon; Matt, Dec 30; 608, was a free second ship). Side rewards like these happen once: no
  small standing bonuses filling hover text (but 501's three conveniences and Electric Sheep: [act2-quests.md](act2-quests.md)). **Skipping a main quest:** when a later main
  quest's goal is met, every unfinished main quest before it in the same act completes too,
  with its rewards and unlocks and no modal or scene of its own, then the later one completes as
  usual; one popup after the win's own, **Ahead of Schedule**, lists them and what each gave
  (Matt, Dec 29; 564; silent until then); only goals ordinary earlier play can't meet skip, and a fall alone skips nothing.
  *(default, 299)* Only First Encounter and Silence the Resonator skip (`skips_earlier`);
  Busy Skies' fleet share does not, since ordinary fleet growth can meet it early.
  **Timeline 1's loss is certain,** to wave 2 since 625 ([battle.md](battle.md)); the repeats stay out of the displayed strength.
- **The teaching quests and the side quests with lasting rewards** (564, 501, 513):
  [act2-quests.md](act2-quests.md).
- **Act 2's yardsticks (Matt, Dec 6; 273).** Timeline 1 is a tutorial; **timeline 2 is the
  barometer** for Act 2: sim bars and pacing reads are judged on timeline 2. A reasonably
  skilled player beats the first mothership in **about 4 timelines** (a few pushing the
  tracked records, then a ship timeline; by skill since 542: [battle.md](battle.md)). **Automation carries timeline length.** The arrival
  battle's own: [battle.md](battle.md), *Nothing wins at random*.
