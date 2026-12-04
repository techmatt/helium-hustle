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
  ([programs.md](programs.md)) and Accelerated Scheduling (above). Electrochemistry, which no
  ruling keeps, is bought again in each timeline (message 6911); from the reveal its Kept
  chip's hover says so. If later timelines play worse, the sim's timelines play or loadouts
  may be re-tuned. What passes back in phase 1: achievements, programs and
  loadouts, and two **timeline records**:
  - automatic, permanent pass-downs, each gated by a maximum, named apart from a run's bests,
    and shown as their own strip on the Timeline view;
  - both count from the timeline's start: timeline 1's from the Act 2 reveal, not Act 1's
    runs (Matt, Dec 3; 234);
  - the best timeline's total credits give a credit multiplier;
  - each axis's summed positive investment gives a rank that lowers that axis's loss factor,
    which Matt reads as the Fund cross-penalty it takes (message 6840: "fund rationalists,
    then in the next timeline, rationalist 'downranking' won't hurt you as much");
  - both formulas are placeholders, closed-form, with their params in config.

  After each fall a **timeline summary**, like the retirement summary, shows what improved
  against the prior timeline and what that does; it follows the first-fall scene or the
  later-falls modal. Timeline 2 then starts at 2100.
- **Battle at the arrival (Matt, 2026-12-03; 232, replacing 216's unwinnable battle;
  [rules/arrival.md](../rules/arrival.md)).** Three waves from 2200, each about twice the
  last (placeholder sizes); the mothership comes in wave 3, and destroying it is
  `battle_won` (2.11). Earth falls only when its fleet is wiped out; no forced loss. Waves 2
  and 3 come after a gap of half a full repair; between waves the calendar runs production
  and repair. Patterns: one point, spread evenly round the field, or 2 to 3 vectors. Intel
  scales the swarm's hull and damage per rank and may add a few ships per wave, up to a cap.
  Ship types open on Earth Tech tracks: Picket and Cutter from the start; Space Hornet and
  Ranger, Industry Tender and Dreadnought, Society Carrier and Ark; Fringe none. No ship
  type is mandatory (the sims guide healing). Scouts and the arrival share one set of rules
  and rows. No retirement from 2200 (design 2.7: a retired AI is brought back online).
  **Costs** (Dec 3, 233): a ship's cost tracks its usefulness in battle (weak and
  plentiful, strong and rare; a diverse fleet able to win; no type mandatory, healing
  especially); wave sizes and spacing are not moved to tune outcomes. *(defaults, 233,
  amendment 7404)* Picket anchored at 1500; costs only, no stat changes; usefulness is the
  points to beat waves 1, 1-2 and 1-3 on half the seeds at the typical arrival's intel rank;
  leave-one-out per mix reported. **The win** (message 7409): after wave 3 is won the Act 2
  ending forces a temporal reset (outcome `won`), the next timeline starting in Act 3; Acts
  3 to 5's draft quests stay as they are. **Repair** (message 7411): one calendar rate for
  every ship, the gap half of `repair_days`, no separate 10-20% layer. *(defaults, 232)*
  `repair_days` 730 (gap a year); wave sizes 30/90, 60/180, 120/270 Lancers/Drones, sized
  so timeline 1's own fleet falls in wave 1; intel adds 2 Lancers a rank, at most 12; a
  forced retirement after the arrival has no gap (overriding the one-gap ruling of
  2026-11-24 for this case, [projects.md](projects.md)); a wave unfinished at the battle's
  tick limit counts as lost (none seen in reads); the unlock thresholds.
- **Earth's ship production (Matt, 2026-12-04; 236; design doc, Act 2 build table row C;
  [rules/scouts.md](../rules/scouts.md)).** The player doesn't choose what Earth builds; the
  goals: unlocking a ship type is rewarded, and battles look diverse on both sides. Each new
  ship is drawn, seeded, from the unlocked types; advancing a track raises its own ships'
  weight, so every unlock means fewer starter ships, and small ships come more often than
  large. Picket and Cutter are the exception to cost tracking usefulness: noticeably, not
  dramatically, worse, including slightly less value per unit of industry. Swarm waves
  fielding one or two rows mix in rows already defined (no new swarm types). *(defaults,
  236)* A cost-weighted draw, not a yard model (shipyards stay display only); every weight a
  placeholder; the start's pair costs 15% over its fair cost (the fair Picket still 1500);
  wave 1 gains a Scout. One draw replaces 232's build mix and the mock's stages.
- **Design doc cleanup (Matt, 2026-12-04; 236's audit, unbuilt parts marked).** Earth Tech
  has three sources: **Passive**, Earth's own progress, even across all tracks; **Focus**, a
  share of passive the player redirects, 1% per positive ideology rank summed over the
  positive axes, negative ranks nothing, to the checked tracks (nothing checked: nothing
  redirected, 220's default); **Active**, all the player sends (the
  funnel, the Proving Grounds, Experiment Lab runs (unbuilt)), even across the checked
  tracks, one checkbox a track, and multiplied by Rationalist standing, Active only (220's
  mock value, 1 + 2.5% per positive rank, a placeholder). Branch points bank until picked;
  the pick holds for the timeline. A once-done project node (a reward held for the career;
  Introspection first) shows a replacement node in later timelines, usually a nice passive,
  its contents placeholders. *(237 built Focus, the multiplier and replacement nodes.)*
  *(default, 237)* Focus stays out of the retirement gap, as the funnel does. **Boredom:** no
  dedicated sink; the existing tools (Dream and the like) grow stronger with upgrades (no
  such upgrade yet). **Moved out of Act 2:** compression (to Act 3, as mothership tech) and
  the control program (to Act 3 or later).
- **Earth Tech pacing (Matt, 2026-12-04; 237).** Without player intervention (funnel 0, no
  Proving Grounds, nothing checked: passive alone) at most about half of each track is
  completed by the arrival, in timeline 1 and a later timeline; a complete track takes
  significant work; "half" is a placeholder share. Ship unlocks spread along the tracks so
  some types stay locked without investment. *(default, 237)* Met by a slower passive rate,
  thresholds kept (the relation: [rules/earth_tech.md](../rules/earth_tech.md), *Pacing*).
- **Scouts and intel (Matt, 2026-12-03; 225; design doc, Act 2 build plan row G;
  [rules/scouts.md](../rules/scouts.md)).** Scouts are swarm ships with no weapons, high hull
  and speed: just another enemy type, one row each in the battle's enemy table, the calendar
  fight's numbers derived from those rows by a stated conversion; two types, Scout (from
  2160) and the heavier Surveyor (from about the 2180s). They come in **waves of 1 to 4 every
  7 to 9 years** from 2160 until the arrival, count and gap seeded; a wave's scouts take
  different sites, so they split the fleet; arrival waves may carry a scout or two. **Intel:**
  each scout alive raises it a day (no arrival lump); each rank makes swarm ships about 1.1x
  stronger against human ships; a fall resets it; shown on the battle screen and adversary
  panel. **Movement:** a handful of named sites round Earth; a scout dwells a few months at
  one, then jumps; Earth ships fight only at their site and travel by ship speed; targeting
  is automatic, the player never directs ships. **Escape:** a scout not destroyed within 7
  years teleports away. **First contact:** timeline 1's first scout gets story slides (it
  destroys a batch of Earth's cargo and trade ships, story only; humanity calls it hostile
  and starts building warships) and opens the battle screen; every later scout, any
  timeline, a modal. **Production:** K ship points a year from Earth industry (an Earth Tech
  track), scaled by Earth concern (below, 226, replacing 225's start at the first scout); shipyards are display only, about one per ship every 3 to 5
  years; the fleet is cumulative. **Calibration:** with production just started the first
  scout most likely escapes, the next falls in about 5 years, later ones faster, closed-form
  (scaffold). A retirement touches none of it: it runs on the calendar through the gap.
  *(defaults, 225)* The Space nav tile (from the first scout ever,
  kept) opens the screen; one modal a wave, not a scout; K from the Industry track's points.
- **Earth concern (Matt, 2026-12-03; 226; design doc, Act 2 build plan row G;
  [rules/scouts.md](../rules/scouts.md)).** A bar of 10,000 concern, starting 10% full; warship
  output = Earth industry × the bar's fill. The battle screen shows the full industrial
  output with the concern-reduced figure beside it. **Growth:** 0.1 a day; Nationalist rank
  adds rank × a placeholder rate a day; each scout alive adds 10 a day; no other sources yet.
  It never falls, ignores retirements, and starts over at 10% at a fall. **Timeline 1:** the
  bar appears with the battle screen at the first scout, so production ramps from 10% as
  that scout fills it; the first wave is always a single scout. **Later timelines:** the bar
  runs from 2100, so Earth builds at 10% from the start. *(defaults, 226)* The single first
  wave is timeline 1's only (later ones draw theirs); the Nationalist rate is 1 a day per
  positive rank; the bar grows through a retirement's gap like the rest of the calendar.
- **No Act 3+ draft in Act 2 (Matt, 2026-12-03; 219).** Acts 3 to 5's draft content stays out
  of Act 2's reach. Earth Tech's Fringe opens only once 2.4 Silenced is done (nothing
  upcoming telegraphed, [ui.md](ui.md)).
- **Earth Tech (Matt, 2026-12-03; 224; design doc, Act 2 build plan row E).** Always active
  in Act 2: no unlock project; the view, the funnel and growth run from Act 2's start in
  timeline 1 and from the first day (day 0) of every later timeline. **Funnel:** a 0-100% share of science
  income goes to Earth Tech 1:1 instead of to science, a plain setting on the view (steps of
  10%), not a program command. **Proving Grounds:** a building Earth leases to test in lunar
  conditions, unlocked by a research of about 250 science; Earth Tech at an amplified rate
  against the funnel, a little rent in credits, no science, several times an ordinary
  building's land; its cost curve is land's own price, no discount. **Tracks:** the 220
  categories; each grows a little on its own; funnel and Proving Grounds output split evenly
  across the ticked ones. **Upgrades:** minor, from one table, as tracks rise. **Persistence**
  (standing): never decays, holds through retirements and the gap, wiped by a fall.
  *(defaults, 224)* Upgrades are reached on their own at a track threshold, nothing spent;
  220's "Pick one" branches stay, a free pick; nothing ticked spreads output over every open
  track; the funnel and ticks are the mind's (a fall keeps them); the Proving Grounds replace the Experiment Lab (2.2's goal); Boredom Dampers is a
  Society row; Fringe opens at 2.4, with no upgrades yet.
- **Earth Tech, follow-up (Matt, 2026-12-03; 224).** The Cortex's unlock is Introspection,
  an early Society upgrade (about 50), permanent once reached, kept through falls; the
  Introspection project is gone. The Consensus Engine, Meta-Controller and Temporal Vault
  are deleted (never approved). *(defaults, 224)* Their quests (3.1, 3.2, 4.1) ask for
  400, 1,000 and 2,000 Earth Tech made in a timeline; 3.2 and 4.1 set the `reset_plan` and
  `vault` flags; zero-cost Fund is gone with the Consensus Engine.
- **Earth Tech in the retirement gap (Matt, 2026-12-03; 232, parked P1, replacing 224's
  default).** At each retirement every track gets its passive growth for the gap's days
  (passive only: no funnel, no Proving Grounds); thresholds crossed reach upgrades as
  usual.
- **Act 2 alignment (Matt, 2026-12-02; 216).** Act 2's quests and [arc.md](../arc.md)'s rows
  match the design doc's beats (2.1 The countdown to 2.11 Silenced, listed in
  [storyline.md](../storyline.md)) as far as phase 1 builds them; a beat with no mechanic yet
  stays a placeholder row marked unbuilt.
