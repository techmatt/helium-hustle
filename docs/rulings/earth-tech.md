# Rulings: Earth Tech

Part of Matt's standing rulings ([index](../rulings.md): what **locked** and **default** mean).
Split from [act2.md](act2.md) in 248, that page near the size margin. The rules as built:
[rules/earth_tech.md](../rules/earth_tech.md); the view: [ui/earth-tech.md](../ui/earth-tech.md).
What goes in the rows (271's grid, the row grid, capstones, Fringe's first branch,
Electrochemistry): [earth-tech-grid.md](earth-tech-grid.md); the rows as built: [tables/earth-tech.md](../tables/earth-tech.md).

- **Players invest to raise Earth's research (Matt, Dec 22; 448).** Act 2's numbers must leave
  room for later acts to escalate, so Earth's base, `track_total`, `record_focus_max`
  and `record_focus_half` stay as 444 left them (447's pick, a higher Focus
  maximum and shorter tracks, refused). **Science Institute Grant:** a repeatable project,
  open from Act 2's start in every timeline, no limit, every cost growing a
  step a completion ([rules/costs.md](../rules/costs.md), *Projects*); each, for the rest of the timeline and through
  retirements, +2 a day to Earth's own research and +1% Focus, absolute (20% becomes 21%),
  the whole capped at 100%; both views name the institutes as a source. **The Cortex** adds
  +3 a day to Earth's own research once in every branch, Logistics too: since 449 its
  Knowledge Exchange talent, no longer the capstone ([cortex.md](cortex.md), *The connections*). **The Cortex Theorem's bonus per positive rank** multiplies the points
  Focus redirects as well as what the player sends, never the part of Earth's research left
  where it was (Rationalist's own multiplier went in 515). The swarm is weaker meanwhile ([battle.md](battle.md), *Wave strength*).
  *(defaults, 448)* The gap holds the multiplier with the share; the grant's card shows how
  many are funded, as any repeatable's.
- **Earth's research ×10, Focus the main lever (Matt, Dec 21; 444).** Three Proving Grounds made
  as much as all of Earth, so Focus was worth almost nothing. Now **Focus is the main lever on
  the tracks**, and what the player sends is mostly an investment in the Earth Tech record,
  which raises Focus in later timelines. **Scale:** ×10 on what is measured in track points
  (passive, a track's length, the Fringe Institute); 1 science stays 1 Earth Tech, and the
  Proving Grounds, the funnel, the record's half-point and every amount of Earth Tech made or
  sent are unmoved. **Focus reaches Fringe**, an equal share as any ticked track; Fringe still
  adds nothing to the pool. **Focus lasts through the retirement gap**, at the ticks and share
  held at the retirement; what the player sends stops. **Projects raise Earth's rate:** Deep
  Space Telescope +4 a day, Artificial Cognition +3, Laser Uplink +2, in all, split over
  the tracks with passive growth and part of passive (Focus and the gain multipliers apply, the
  gaps too, not counted as made), for as long as the project lasts. The Retirement panel says
  what Earth's scientists do in the gap; the left list's Earth Tech line shows only its rate.
  *(defaults, 444)* The "every Fund
  adds Society Earth Tech" talent moved too (0.05 to 0.5). No save conversion (Matt, Dec 22; 448). Broad Front and Twin Capstones kept their goals (until 533),
  though sending now fills a tenth as much of a track.
- **Timeline 1's start (Matt, Dec 28; 548).** Industry, Aerospace and Society start Act 2 with 50,000 in
  timeline 1, for Act 1's 20 years; Fringe and later timelines start at 0. It is Earth's own work: not
  counted as made, times no gain key. *Aim:* with nothing sent, row 1 comes in the first Act 2 run's
  retirement gap, so the second run opens with its picks. Timeline 1 still always falls.
- **Earth Tech systems (Matt, Dec 5; 270).** **Aerospace:** the Space track is Aerospace
  everywhere players see it (its Axiom "Aerospace Axiom", hover cards, docs); the Space panel
  (the battle view) keeps its name. **Ship rows** are named "<Ship>-class" ("Tender-class:
  Earth's yards build Tenders", and so for Hornet, Cutter, Dreadnought, Ranger and Carrier, 542).
  **Visibility:** each track's next unreached node always shows its name; later unseen nodes
  stay "??"; a per-row flag shows a node's name from the start (271: Artificial Cognition's).
  **Axioms tied to branches:** each Axiom node grants a specific Cortex branch's Axiom,
  Industry Logic, Aerospace Vigilance, Society Serenity, Fringe's first Rhetoric, its second
  Logistics (each track's is the branch whose capstone boosts it; Logistics, with no track,
  takes Fringe's second); the Cortex's Axioms are typed by branch, and the Unified Theorem
  costs one of each. **Track passives:** every node reached in a track adds to that track's
  battle lever; blank rows don't count and a "Pick one" counts once. The levers and their
  placeholder rates: [tables/earth-tech.md](../tables/earth-tech.md), *Tracks*. *(defaults, 270)* The track id
  stays `space` (saves and keys); a passive is additive, `1 + rate × nodes`, never below 0,
  a "Pick one" counting from when it is reached (picked or not); Placeholder nodes count
  (they were nodes, not blank rows; 271 removed them); a locked track's next node stays "??" (nothing upcoming
  telegraphed); the next node shows its description too; a ship row names its size
  ("Earth's yards build Tenders (light).", 542).
- **Tracks and Fringe (Matt, Dec 4; 248; design doc, Earth Tech row).** Four tracks: Industry,
  Space (Aerospace since 270), Society, Fringe (a fifth, the Chorus, is Act 3+, not built). **Fringe** is tech
  humanity can do but that is sketchy: no passive growth; only Focus (444), what HELIOS sends
  (funnel, Proving Grounds) and its own branch project grow it. Dr. Quinn opens it: in timeline
  1 when her forum scene (Scene 1) fires, which says she connects HELIOS with her research
  group working on fringe science (placeholder text); in every later timeline it is open from
  day 0 (message 8070: Scene 1 stays at 2140, her age; "at the reveal" was the planner's
  error). 224's `qsilenced` requirement is dropped.
- **Pacing (Matt, Dec 4; 248, replacing 246's).** 1 Earth Tech = 1 science (the funnel stays
  1:1). Tracks are sized far above HELIOS's science income. On its own Earth reaches about a
  third of each track by the arrival (passive and the thresholds move together; Fringe
  excluded, having no passive). What the player sends is mostly for the Earth Tech record (444,
  replacing "about half of one track in a good timeline 2"); filling a track in Act 2 needs many
  talent points and other boosts. Rough heuristics, not exact targets. Kept bar: ship unlocks spread
  along the tracks, each track's second ship row past its first half (passive reaching
  Introspection went with the row, 258). *(default, 248)* The
  measure is `hh-sim timelines --earth-tech 20,2` (skilled, a 20% funnel and two Proving
  Grounds, the Charter bought first; the player's own funnel and ticks off, 272) in timeline 2.
- **Track scale (Matt, Dec 5; 255, 258; ×10 in 444).** Tracks end at **1,000,000** (444; 258
  had 100,000). Every in-track relation scales with them: row thresholds (ship yards,
  ship tech, Electrochemistry, capstones, each ×2 in 258; since 268 the row grid's, from the
  track's end), passive (10 a day a track; so Earth alone
  still reaches about a third of each track by the arrival) and Fringe's daily project at
  about passive's rate. **The Proving Grounds make 2 a day** (Matt, Dec 23; 481; 299 had
  1), 2.5 with the Vigilance talent ([cortex.md](cortex.md)). Unmoved: the funnel (1:1), the record's control
  half-point and quests 3.1, 3.2 and 4.1. Shipyard output no longer comes from track points
  ([shipyards.md](shipyards.md), *Shipyard output*), so the fleet moves only through the growth
  rows' timing.
- **Earth Tech control, "Focus" to the player (Matt, 2026-12-04; 246; Dec 26, 510; Long arc tab, Planning timelines).** Each
  timeline is a plan to push one record. Focus's share has two sources: institutes (448, above) and a timeline record
  (the best Earth Tech made in a timeline sets a base, a closed form, growing timeline to
  timeline); ideology ranks gave it 0.25% each until 515 (Matt), which moved Rationalist to Earth's own
  research. An
  ordinary timeline 1 ends near 1-2% control. *(Matt, Dec 22; 451, replacing "above 10% is late
  Act 2 at the earliest")* Focus at about 10-15% by the end of Act 2 is okay: tentative, to be
  judged by how it feels in play. Shown on the Timeline records and the Focus tile.
- **Design doc cleanup (Matt, 2026-12-04; 236's audit, unbuilt parts marked).** Earth Tech
  has three sources: **Passive**, Earth's own progress, even across all tracks; **Focus**, a
  share of passive the player redirects (Earth Tech control,
  above), to the checked tracks (nothing checked: nothing
  redirected, 220's default); **Active**, all the player sends (the
  funnel, the Proving Grounds, Experiment Lab runs (unbuilt)), even across the checked
  tracks, one checkbox a track, and, with Focus, multiplied only by a Cortex Theorem's part per positive rank (Matt, 515: the Rationalist multiplier went). The pick holds for the timeline.
  **An unpicked "Pick one" row no longer holds up its track (Matt, 2026-12-07; 293;
  replaces "branch points bank until picked" as built):** later rows are reached at their
  thresholds as usual; only the unpicked row gives nothing until picked. *(237 built Focus.)* The once-done
  node with a replacement in later timelines is superseded by the next ruling (264).
  Focus runs in the retirement gap (444). **Boredom:** no
  dedicated sink; the existing tools (Dream and the like) grow stronger with upgrades (no
  such upgrade yet). **Moved out of Act 2:** compression (to Act 3, as mothership tech) and
  the control program (to Act 3 or later).
- **Permanent unlocks (Matt, 2026-12-05; 264).** Earth Tech has no `forever` rows and no
  replacement nodes (both deleted, with their career state): every row goes with a fall.
  One deliberate exception (452: row 4's went), a row whose `forever` project replaces it once
  built: Fringe row 9 ("Lasting research", 271). A
  permanent unlock is a global project that grants its timeline buff every time it is built,
  the first build included, with no first-build special case beyond registering the
  permanent unlock (as Artificial Cognition does: its first completion opens the Cortex for
  good, and every build gives its Insight buff). The buff should be strong enough to justify
  rebuilding it sometimes.
- **Earth Tech (Matt, 2026-12-03; 224).** Always active
  in Act 2: no unlock project; the view, the funnel and growth run from Act 2's start in
  timeline 1 and from the first day (day 0) of every later timeline. **Funnel:** a 0-100% share of science
  income goes to Earth Tech 1:1 (248: 1 Earth Tech is 1 science, no conversion ratios) instead of to science, a plain setting on the view (steps of
  10%); the slider stays, and (Matt, 2026-12-07; 293, reversing this
  ruling's "not a program command") a program's `send science <N>%` sets it too, in the
  slider's steps, as `focus <track>` sets the ticks ([programs.md](programs.md)). **Proving Grounds:** a building Earth leases to test in lunar
  conditions, unlocked by a research of about 250 science; Earth Tech at an amplified rate
  against the funnel, a little rent in credits, no science, several times an ordinary
  building's land; its cost curve is land's own price, no discount (and ×1.1 a copy since 269,
  [buildings.md](buildings.md)). **Tracks:** the 220
  categories; each but Fringe grows a little on its own (248); funnel and Proving Grounds output split evenly
  across the ticked ones. **Upgrades:** minor, from one table, as tracks rise. **Persistence**
  (standing): never decays, holds through retirements and the gap, wiped by a fall.
  *(defaults, 224)* Upgrades are reached on their own at a track threshold, nothing spent;
  220's "Pick one" branches stay, a free pick; nothing ticked spreads output over every open
  track; the funnel and ticks are the mind's (a fall keeps them); the Proving Grounds replace the Experiment Lab (2.1's goal since 258); Boredom Dampers was a
  Society row (271's grid removed it).
- **Earth Tech, follow-up (Matt, 2026-12-03; 224).** The Cortex's unlock was Introspection,
  an early Society upgrade; since 258 it is quest 2.2 Artificial Cognition's project
  ([act2.md](act2.md), *Act 2's main quest line*), and Introspection's slot was Quiet Mind (gone in 271's grid;
  the project now opens from Society R1, since 289). The Consensus Engine, Meta-Controller and Temporal Vault
  are deleted (never approved). *(defaults, 224)* Their quests (3.1, 3.2, 4.1) ask for
  400, 1,000 and 2,000 Earth Tech made in a timeline (kept in 248: what the player sends
  kept its scale); 4.1 sets the `vault` flag; 3.2 keeps its place with no unlock until Act
  3 is designed (Matt, 2026-12-07; 293: the Meta panel and its reset plan deleted, the
  startup program replacing them; Vault and Dyson drafts stay); zero-cost Fund is gone with the Consensus Engine.
- **Earth Tech in the retirement gap (Matt, 2026-12-03; 232, parked P1, replacing 224's
  default).** At each retirement the tracks get Earth's own research for the gap's days, split by the
  player's ticks and Focus share as on a normal day (444; no funnel, no Proving Grounds); thresholds crossed reach upgrades as
  usual. **Proving Grounds stay out of the gap (Matt, Dec 23; 481):** he considered it and dropped it,
  because it rewards a rush to build them in a run's last seconds.
