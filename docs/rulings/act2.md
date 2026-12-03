# Rulings: Act 2's calendar, falls and timelines

Part of Matt's standing rulings ([index](../rulings.md): what **locked** and **default** mean).
A new part (216), since [game.md](game.md) was near the size margin. The rules as built:
[rules/timeline.md](../rules/timeline.md); the story: [storyline.md](../storyline.md).

- **Calendar (Matt, 2026-12-02; 216).** 365 days a year; a day is still a tick. A retirement
  costs 5 years (placeholder, until talents shorten it). Act 1 always spans 2100 to 2120,
  however many retirements, and the calendar is hidden in Act 1. Act 2's start sets the date
  to 2120 in timeline 1, which runs to the arrival; every later timeline runs from 2100. The
  arrival is a fixed date, about 2200, replacing the draft's countdown from the Telescope and
  the push from Earth Tech and research; it does not move between timelines in Act 2. The
  player sees the arrival date clearly from Act 2's start in timeline 1 and from day 1 in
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
  ([programs.md](programs.md)) and Accelerated Scheduling (above). Electrochemistry, which no
  ruling keeps, is bought again in each timeline (message 6911); from the reveal its Kept
  chip's hover says so. If later timelines play worse, the sim's timelines play or loadouts
  may be re-tuned. What passes back in phase 1: achievements, programs and
  loadouts, and two **timeline records**:
  - automatic, permanent pass-downs, each gated by a maximum, named apart from a run's bests,
    and shown as their own strip on the Timeline view;
  - the best timeline's total credits give a credit multiplier;
  - each axis's summed positive investment gives a rank that lowers that axis's loss factor,
    which Matt reads as the Fund cross-penalty it takes (message 6840: "fund rationalists,
    then in the next timeline, rationalist 'downranking' won't hurt you as much");
  - both formulas are placeholders, closed-form, with their params in config.

  After each fall a **timeline summary**, like the retirement summary, shows what improved
  against the prior timeline and what that does; it follows the first-fall scene or the
  later-falls modal. Timeline 2 then starts at 2100.
- **Battle at the arrival (Matt, 2026-12-02; 216).** At the arrival the battle view takes over
  (the 209 model, [ui/battle.md](../ui/battle.md)). It is unwinnable for now: it simulates
  quickly to the loss, and the loss is the fall. Its integration inputs stay at 209's
  placeholders ([ui-views.md](ui-views.md), *Space battle*).
- **No Act 3+ draft in Act 2 (Matt, 2026-12-03; 219).** Acts 3 to 5's draft content stays out
  of Act 2's reach. The Consensus Engine (a placeholder, likely to be deprecated) needs 2.4
  Silenced, so Act 3; the Earth Lab lists a tech only once its quest is done (nothing
  upcoming telegraphed, [ui.md](ui.md)).
- **Act 2 alignment (Matt, 2026-12-02; 216).** Act 2's quests and [arc.md](../arc.md)'s rows
  match the design doc's beats (2.1 The countdown to 2.11 Silenced, listed in
  [storyline.md](../storyline.md)) as far as phase 1 builds them; a beat with no mechanic yet
  stays a placeholder row marked unbuilt.
