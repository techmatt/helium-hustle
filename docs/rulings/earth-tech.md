# Rulings: Earth Tech

Part of Matt's standing rulings ([index](../rulings-growth.md): what **locked** and **default** mean).
The rules as built: [rules/earth_tech.md](../rules/earth_tech.md); the view: [ui/earth-tech.md](../ui/earth-tech.md).
What goes in the rows (271's grid, the row grid, capstones, Fringe's first branch,
Electrochemistry): [earth-tech-grid.md](earth-tech-grid.md); the rows as built: [tables/earth-tech.md](../tables/earth-tech.md).

## The shape

- **Always active in Act 2 (Matt, 2026-12-03; 224).** No unlock project: the view, the funnel and
  growth run from Act 2's start in timeline 1 and from the first day (day 0) of every later timeline.
- **Three sources (Matt, 2026-12-04; 236).** **Passive**, Earth's own progress, even across all
  tracks but Fringe; **Focus**, a share of passive the player redirects to the checked tracks (nothing
  checked: nothing redirected, 220's default); **Active**, all the player sends (the
  funnel, the Proving Grounds, Experiment Lab runs (unbuilt)), even across the checked
  tracks, one checkbox a track. *(default, 224)* With nothing checked, Active spreads over every open track.
- **Focus is the main lever on the tracks (Matt, Dec 21; 444).** What the player sends is mostly an
  investment in the Earth Tech record, which raises Focus in later timelines. Why: three Proving Grounds
  made as much as all of Earth, so Focus was worth almost nothing.
- **Four tracks (Matt, Dec 4; 248; design doc, Earth Tech row).** Industry, Aerospace, Society and
  Fringe (a fifth, the Chorus, is Act 3+, not built). The Space track is Aerospace everywhere players
  see it (270: its Axiom "Aerospace Axiom", hover cards, docs); the Space panel (the battle view) keeps its name.
  *(default, 270)* The track id stays `space` (saves and keys).
- **Fringe (Matt, Dec 4; 248)** is tech humanity can do but that is sketchy: no passive growth, and it
  adds nothing to Focus's pool. Focus, an equal share as any ticked track (444), what HELIOS sends
  (funnel, Proving Grounds) and its own branch project grow it. Dr. Quinn opens it: in timeline
  1 when her forum scene (Scene 1, 2140, her age: message 8070) fires, whose third slide says why her
  group needs HELIOS (Matt's text; 582); a card right after it, *Fringe Research*, says how the track
  works ([story-ui.md](story-ui.md), *A card for each new system*). In every later timeline it is open from day 0.

## Scale and pacing

- **Pacing (Matt, Dec 4; 248).** 1 Earth Tech = 1 science. Tracks are sized far above HELIOS's
  science. On its own Earth reaches about a
  third of each track by the arrival (passive and the thresholds move together; Fringe
  excluded, having no passive). Filling a track in Act 2 needs many
  talent points and other boosts. Rough heuristics, not exact targets. Kept bar: ship unlocks spread
  along the tracks, each track's second ship row past its first half. *(default, 248)* The
  measure is `hh-sim timelines --earth-tech 20,2` (skilled, a 20% funnel and two Proving
  Grounds, the Charter bought first; the player's own funnel and ticks off, 272) in timeline 2.
- **Track scale (Matt; 444, Dec 21).** Tracks end at **1,000,000**, and passive is 10 a day a track. Every
  in-track relation scales with a track's end: the row thresholds, passive and Fringe's daily project
  at about passive's rate. What is made or sent, the funnel, the record's half-point and
  quests Catastrophic Success, Rules for Building and The Vault don't. Shipyard output doesn't come from track points
  ([shipyards.md](shipyards.md), *Shipyard output*), so the fleet moves only through when
  rows are reached (ship rows, Total Mobilization) and the tracks' levers.
- **Players invest to raise Earth's research (Matt, Dec 22; 448).** Act 2's numbers must leave
  room for later acts to escalate, so Earth's base, `track_total`, `record_focus_max`
  and `record_focus_half` stay as they are (447's pick, a higher Focus
  maximum and shorter tracks, refused).
- **Every timeline's start (Matt, Dec 28; 548; every timeline since Dec 30, 598).** Industry, Aerospace and
  Society start with 50,000, for the 20 years before 2120; Fringe starts at 0. It is Earth's own work: not
  counted as made, times no gain key. *Aim:* with nothing sent, row 1 comes in the first Act 2 run's
  retirement gap, so the second run opens with its picks. Timeline 1 still always falls.

## What grows the tracks

- **Earth's own research** is passive, plus what is listed here. Each addition is a total, split evenly over
  the tracks with passive growth, and counts as passive (Focus and the gain multipliers apply, the gaps too,
  not counted as made):
  - *Projects (Matt, Dec 21; 444):* Deep Space Telescope +4 a day, Artificial Cognition +3, Laser
    Uplink +2, in all, for as long as the project lasts.
  - *Science Institute Grant (Matt, Dec 22; 448):* a repeatable project,
    open from Act 2's start in every timeline, no limit, every cost growing a
    step a completion ([rules/costs.md](../rules/costs.md), *Projects*); each, for the rest of the timeline and through
    retirements, +2 a day and +1% Focus, absolute (20% becomes 21%),
    the whole capped at 100%; both views name the institutes as a source. *(default, 448)* The grant's
    card shows how many are funded, as any repeatable's.
  - *The Cortex:* +3 a day once in every branch, Logistics too (448), its Knowledge Exchange talent
    (449; [cortex.md](cortex.md), *The connections*).
  - *The Rationalist rank* (Matt, 515; [ideology.md](ideology.md), *What a rank does*) and *Lasting
    research*, Fringe row 8 ([earth-tech-grid.md](earth-tech-grid.md), *The rebalance*).
- **Focus's share, Earth Tech control (Matt, 2026-12-04; 246; "Focus" to the player, Dec 26, 510; Long
  arc tab, Planning timelines).** Each timeline is a plan to push one record. The share has two sources:
  the institutes (above) and a timeline record (the best Earth Tech made in a timeline sets a base, a
  closed form, growing timeline to timeline); no ideology rank gives it (Matt, 515).
  Focus at about 10-15% by the end of Act 2 is okay: tentative, to be
  judged by how it feels in play (Matt, Dec 22; 451). Shown on the Timeline records and the Focus tile.
- **The Cortex Theorem's bonus per positive rank (448; Matt, 515)** multiplies the points
  Focus redirects as well as what the player sends, never the part of Earth's research left
  where it was. No ideology's rank multiplies them rank by rank (Matt, 515); Rationalist's rank-10 passive
  still multiplies every gain ([tables/ideology.md](../tables/ideology.md)).
- **The funnel (Matt, 2026-12-03; 224; last in line since Dec 30, 606).** Science the player's own base needs
  comes before Earth Tech: once a day, after everything else has spent, Earth gets a 0-100% share of what is left
  of that day's new science, 1:1, never of science saved before. Why: the share came off every gain first, so at
  100% projects and research lived off old savings alone. No reserve for a research line waiting for science:
  saving up is the player's to program (`send science 0%`, then 100%). A plain setting on the view (steps of
  10%). *(default, 606)* Research bought by hand between two days counts in the next. A program's `send science <N>%` sets it too, in the slider's steps, as `focus <track>` sets
  the ticks (Matt, 2026-12-07; 293; [programs.md](programs.md)).
- **Proving Grounds (Matt, 2026-12-03; 224).** A building Earth leases to test in lunar
  conditions, unlocked by a research of about 250 science; Earth Tech at an amplified rate
  against the funnel, a little rent in credits, no science, several times an ordinary
  building's land. Its land is at land's own price, no discount; its own price grows ×1.1 a copy (269,
  [buildings.md](buildings.md)). It makes 2 a day (Matt, Dec 23; 481), 2.5 with the Vigilance talent
  ([cortex.md](cortex.md)). *(defaults, 224)* It replaces the Experiment Lab, and is The Lunar Frontier's goal (258).

## Rows

- **Reaching rows.** Upgrades come from one table, as tracks rise. *(defaults, 224)* They are reached
  on their own at a track threshold, nothing spent; a "Pick one" row is a free pick. The pick holds for
  the timeline (236). **An unpicked "Pick one" row doesn't hold up its track (Matt, 2026-12-07; 293):**
  later rows are reached at their thresholds as usual; only the unpicked row gives nothing until picked.
- **What shows (Matt, Dec 5; 270).** Each track's next unreached node always shows its name; later unseen
  nodes stay "??"; a per-row flag shows a node's name from the start (271: Artificial Cognition's).
  *(defaults, 270)* A locked track's next node stays "??" (nothing upcoming telegraphed); the next node
  shows its description too.
- **Ship rows (Matt, Dec 5; 270)** are named "<Ship>-class" ("Tender-class: Earth's yards build
  Tenders", and so for Hornet, Cutter, Dreadnought, Ranger and Carrier, 542). *(default, 270)* A ship
  row names its size ("Earth's yards build Tenders (light).", 542).
- **Axioms tied to branches (Matt, Dec 5; 270).** Each Axiom node grants a specific Cortex branch's
  Axiom: Industry Logic, Aerospace Vigilance, Society Serenity, Fringe's first Rhetoric, its second
  Logistics (each track's is the branch whose capstone boosts it; Logistics, with no track,
  takes Fringe's second); the Cortex's Axioms are typed by branch, and the Unified Theorem
  costs one of each.
- **Track passives (Matt, Dec 5; 270).** Every node reached in a track adds to that track's
  battle lever; blank rows don't count and a "Pick one" counts once. The levers and their
  placeholder rates: [tables/earth-tech.md](../tables/earth-tech.md), *Tracks*. *(defaults, 270)* A passive
  is additive, `1 + rate × nodes`, never below 0, a "Pick one" counting from when it is reached (picked or not).
- **Upgrades and boredom (Matt, 2026-12-04; 236).** No dedicated boredom sink; the existing tools (Dream
  and the like) grow stronger with upgrades: Society row 2's Meditation Garden and Fringe row 6's Dream
  research here, Efficient Dreaming in research, and Serenity's talents in the Cortex.
- **Moved out of Act 2 (Matt, 2026-12-04; 236):** compression (to Act 3, as mothership tech) and
  the control program (to Act 3 or later).

## What lasts

- **Persistence (Matt, 224, standing).** Earth Tech never decays, holds through retirements and the gap,
  and is wiped by a fall. *(default, 224)* The funnel and ticks are the mind's (a fall keeps them).
- **The retirement gap (Matt, 2026-12-03; 232; Focus in it since 444).** At each retirement the tracks get
  Earth's own research for the gap's days, split by the ticks and Focus share held at the
  retirement; what the player sends stops (no funnel, no Proving Grounds), and thresholds crossed reach
  upgrades as usual. *(default, 448)* The gap holds the Theorem's multiplier with the share. The
  Retirement panel says what Earth's scientists do in the gap; the left list's Earth Tech line shows only
  its rate (444). **Proving Grounds stay out of the gap (Matt, Dec 23; 481):** he considered it and
  dropped it, because it rewards a rush to build them in a run's last seconds.
- **Permanent unlocks (Matt, 2026-12-05; 264).** Earth Tech has no `forever` rows and no
  replacement nodes: every row goes with a fall.
  One deliberate exception, a row whose `forever` project replaces it once
  built, within one timeline (558): Fringe row 8 ("Lasting research", 271). A
  permanent unlock is a global project that grants its timeline buff every time it is built,
  the first build included, with no first-build special case beyond registering the
  permanent unlock (as Artificial Cognition does: its first completion opens the Cortex for
  good, and every build gives its Insight buff). The buff should be strong enough to justify
  rebuilding it sometimes.
- **Its quests (224).** The Cortex's unlock is the quest Artificial Cognition's project (258;
  [act2.md](act2.md), *Act 2's main quest line*), opened by Society row 1 (289). The Consensus Engine,
  Meta-Controller and Temporal Vault are deleted (never approved), and zero-cost Fund with the Consensus
  Engine. *(defaults, 224)* Their quests (Catastrophic Success, Rules for Building, The Vault) ask for
  400, 1,000 and 2,000 Earth Tech made in a timeline; The Vault sets the `vault` flag; Rules for Building keeps its place with
  no unlock until Act 3 is designed (Matt, 2026-12-07; 293: no Meta panel or reset plan, the
  startup program replacing them; Vault and Dyson drafts stay).
