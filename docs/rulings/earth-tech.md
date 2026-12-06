# Rulings: Earth Tech

Part of Matt's standing rulings ([index](../rulings.md): what **locked** and **default** mean).
Split from [act2.md](act2.md) in 248, that page near the size margin. The rules as built:
[rules/earth_tech.md](../rules/earth_tech.md); the view: [ui/earth-tech.md](../ui/earth-tech.md).

- **Earth Tech systems (Matt, Dec 5; 270).** **Aerospace:** the Space track is Aerospace
  everywhere players see it (its Axiom "Aerospace Axiom", hover cards, docs); the Space panel
  (the battle view) keeps its name. **Ship rows** are named "<Ship>-class" ("Tender-class:
  Earth's yards build Tenders", and so for Hornet, Dreadnought, Ranger, Carrier and Ark).
  **Visibility:** each track's next unreached node always shows its name; later unseen nodes
  stay "??"; a per-row flag shows a node's name from the start (for the next item's content).
  **Axioms tied to branches:** each Axiom node grants a specific Cortex branch's Axiom,
  Industry Logic, Aerospace Vigilance, Society Serenity, Fringe's first Rhetoric, its second
  Logistics (each track's is the branch whose capstone boosts it; Logistics, with no track,
  takes Fringe's second); the Cortex's Axioms are typed by branch, and the Unified Theorem
  costs one of each. **Track passives:** every node reached in a track adds to that track's
  battle lever; blank rows don't count and a "Pick one" counts once. Placeholders: Industry
  Earth production +2% a node, Aerospace warship combat strength +2%, Society Earth concern
  rises 2% faster, Fringe the swarm's intel grows 4% slower. *(defaults, 270)* The track id
  stays `space` (saves and keys); a passive is additive, `1 + rate × nodes`, never below 0,
  a "Pick one" counting from when it is reached (picked or not); Placeholder nodes count
  (they are nodes, not blank rows); a locked track's next node stays "??" (nothing upcoming
  telegraphed); the next node shows its description too; a ship row keeps its weapons note
  ("Earth's yards build Tenders (repair and flak).").
- **Tracks and Fringe (Matt, Dec 4; 248; design doc, Earth Tech row).** Four tracks: Industry,
  Space (Aerospace since 270), Society, Fringe (a fifth, the Chorus, is Act 3+, not built). **Fringe** is tech
  humanity can do but that is sketchy: no passive growth and no Focus; only what HELIOS sends
  (funnel, Proving Grounds) and its own branch project grow it. Dr. Quinn opens it: in timeline
  1 when her forum scene (Scene 1) fires, which says she connects HELIOS with her research
  group working on fringe science (placeholder text); in every later timeline it is open from
  day 0 (message 8070: Scene 1 stays at 2140, her age; "at the reveal" was the planner's
  error). 224's `qsilenced` requirement is dropped.
- **Fringe's first branch (Matt, Dec 4; 248).** "Pick one", Fringe's first row: (a) a global
  project granting Fringe Earth Tech every day, or (b) a flat income buff (placeholder +20% on
  every credit). The intended trade: early the buff, mid-game the project, late game the buff
  again. The project grants about Earth's own passive rate on the other tracks (message 8075:
  the number in content), so Fringe gets roughly the share a track gets from Earth.
- **Capstones (Matt, Dec 4; 248).** One per track, its last row: hard to reach (a lot of
  direction) and very powerful. Industry: Earth production +50% (warships). Space: a
  global project giving humanity one unique supership, **AEGIS**, strong enough to let the
  player do much less elsewhere (placeholder: worth several Dreadnoughts in the battle mock).
  Society: **Unity**, funding one ideology axis no longer lowers the others while held.
  Fringe: **Swarm Jammer**, a global project that, once complete, removes a large amount of
  swarm intel every day (placeholder: enough to hold intel near zero at a normal scout pace).
  Upgrades below the capstones stay placeholder rows, re-thresholded to the scale.
  *(defaults, 248)* Capstone projects unlock while their row is held; AEGIS joins the fleet
  once, at completion, and is not rebuilt if lost; the Fringe project's grant and the Jammer
  run in the retirement gap too; the grant is Earth's own research, not counted as made.
- **The row grid (Matt, Dec 5; 268).** **12 shared rows:** every track has the same 12 rows,
  lined up across tracks; row k's threshold is `total × (k/12)^exponent`, `total` 100,000
  and `exponent` 2 as params. A content row names its row (1-12), not a threshold; a track
  may leave a row empty. **Capstones** sit at row 12; each track's second ship row at row 9
  or later; Industry's growth rows (Industrial Policy, Robotic Shipwrights) and Fire Control
  at row 8 or later, past what passive alone reaches. **Axiom nodes:** five (one each in
  Industry, Space and Society, two in Fringe), all in rows 7-11; each grants one extra Axiom
  to the Cortex while held (it resets with the timeline) plus a nice passive bonus, a
  placeholder: Industry Earth production +10%, Space Earth's warships +10% combat strength,
  Society and both Fringe nodes +10% gain of a resource. **Add-ons:** a row may carry a
  second, smaller effect; the hover card labels it "+ add-on". Mapping: every shipped row
  keeps its ability and order within its track, moved to the nearest allowed row; Mass
  Driver moves from Industry to Space; Orbital Foundry (Assembly Lines' extractor bonus
  again, Assembly Lines an add-on since 269) is removed; empty rows get "Placeholder" nodes (+1% to their track's gain only),
  but for one empty slot in Society and two in Fringe (rows 5 and 7). Matt is still
  reviewing what goes in the rows. *(defaults, 268)* Keeping every row's order is impossible
  under the row rules (Industry's Policy at 8+ and Space's Fire Control at 8+, each with an
  Axiom in 7-11), so two rows move ahead: Materials before Industrial Policy, Launch before
  Fire Control; Mass Driver is Space's row 2 (row 1 since 269, [buildings.md](buildings.md)); each Axiom node's bonus is its add-on; the
  resources are credits (Society), energy and titanium (Fringe); Placeholders are found by id
  (`placeholder_<track>_<row>`); Society's empty row is row 3; First Results stays Fringe's
  first row (row 1, the Dec 4 ruling below), its Placeholder in row 2.
- **Electrochemistry (Matt, Dec 4; message 8082).** An early-ish Industry row that opens the
  Fuel Cell Array directly (a key reason to advance Industry early); the Electrochemistry
  research and the Chemical Energy Initiative are gone, so Fuel Cells are Act 2 only.
- **Pacing (Matt, Dec 4; 248, replacing 246's).** 1 Earth Tech = 1 science (the funnel stays
  1:1). Tracks are sized far above HELIOS's science income. On its own Earth reaches about a
  third of each track by the arrival (passive and the thresholds move together; Fringe
  excluded, having no passive). A skilled player's Proving Grounds and labs, in a good
  timeline 2, add only about half of one track; filling a track in Act 2 needs many talent
  points and other boosts. Rough heuristics, not exact targets. Kept bar: ship unlocks spread
  along the tracks, each track's second ship row past its first half (passive reaching
  Introspection went with the row, 258). *(default, 248)* The
  measure is `hh-sim timelines --earth-tech 20,2` (skilled, a 20% funnel and two Proving
  Grounds, the Charter bought first) in timeline 2; 248's read fell short (8-22% of a track),
  258's track scale (below) lands it near half.
- **Track scale (Matt, Dec 5; 255, then 258).** Tracks end at **100,000** (258; 255 had
  50,000, from 84,000). Every in-track relation scales with them: row thresholds (ship yards,
  ship tech, Electrochemistry, capstones, each ×2 in 258; since 268 the row grid's, from the
  track's end), passive (0.92 a day, so Earth alone
  still reaches about a third of each track by the arrival) and Fringe's daily project at
  about passive's rate. **The Proving Grounds make 2 a day** (258, was 4; any number 2 or
  more, so it beats a science lab). Unmoved: the funnel (1:1), the record's control
  half-point and quests 3.1, 3.2 and 4.1. Earth production no longer comes from track points
  ([battle.md](battle.md), *Earth production*), so the fleet moves only through the growth
  rows' timing. Why 258 moved it: 255's read had a 20% funnel and 2 Proving Grounds ticking
  two tracks past both ends by timeline 2's arrival, against about half of one track.
- **Earth Tech control (Matt, 2026-12-04; 246; Long arc tab, Planning timelines).** Each
  timeline is a plan to push one record. Focus's share has two sources: a timeline record
  (the best Earth Tech made in a timeline sets a base, a closed form, growing timeline to
  timeline) and ideology, 0.25% per positive rank summed over the axes (placeholder). An
  ordinary timeline 1 ends near 1-2% control; above 10% is late Act 2 at the earliest. Shown
  on the Timeline records and the Focus tile.
- **Design doc cleanup (Matt, 2026-12-04; 236's audit, unbuilt parts marked).** Earth Tech
  has three sources: **Passive**, Earth's own progress, even across all tracks; **Focus**, a
  share of passive the player redirects (Earth Tech control; since 246 from the Earth Tech
  record and 0.25% per positive rank, below), to the checked tracks (nothing checked: nothing
  redirected, 220's default); **Active**, all the player sends (the
  funnel, the Proving Grounds, Experiment Lab runs (unbuilt)), even across the checked
  tracks, one checkbox a track, and multiplied by Rationalist standing, Active only (220's
  mock value, 1 + 2.5% per positive rank, a placeholder). Branch points bank until picked;
  the pick holds for the timeline. *(237 built Focus and the multiplier.)* The once-done
  node with a replacement in later timelines is superseded by the next ruling (264).
  *(default, 237)* Focus stays out of the retirement gap, as the funnel does. **Boredom:** no
  dedicated sink; the existing tools (Dream and the like) grow stronger with upgrades (no
  such upgrade yet). **Moved out of Act 2:** compression (to Act 3, as mothership tech) and
  the control program (to Act 3 or later).
- **Permanent unlocks (Matt, 2026-12-05; 264).** Earth Tech has no `forever` rows and no
  replacement nodes (both deleted, with their career state): every row goes with a fall. A
  permanent unlock is a global project that grants its timeline buff every time it is built,
  the first build included, with no first-build special case beyond registering the
  permanent unlock (as Artificial Cognition does: its first completion opens the Cortex for
  good, and every build gives its Insight buff). The buff should be strong enough to justify
  rebuilding it sometimes.
- **Earth Tech (Matt, 2026-12-03; 224; design doc, Act 2 build plan row E).** Always active
  in Act 2: no unlock project; the view, the funnel and growth run from Act 2's start in
  timeline 1 and from the first day (day 0) of every later timeline. **Funnel:** a 0-100% share of science
  income goes to Earth Tech 1:1 (248: 1 Earth Tech is 1 science, no conversion ratios) instead of to science, a plain setting on the view (steps of
  10%), not a program command. **Proving Grounds:** a building Earth leases to test in lunar
  conditions, unlocked by a research of about 250 science; Earth Tech at an amplified rate
  against the funnel, a little rent in credits, no science, several times an ordinary
  building's land; its cost curve is land's own price, no discount (and ×1.1 a copy since 269,
  [buildings.md](buildings.md)). **Tracks:** the 220
  categories; each but Fringe grows a little on its own (248); funnel and Proving Grounds output split evenly
  across the ticked ones. **Upgrades:** minor, from one table, as tracks rise. **Persistence**
  (standing): never decays, holds through retirements and the gap, wiped by a fall.
  *(defaults, 224)* Upgrades are reached on their own at a track threshold, nothing spent;
  220's "Pick one" branches stay, a free pick; nothing ticked spreads output over every open
  track; the funnel and ticks are the mind's (a fall keeps them); the Proving Grounds replace the Experiment Lab (2.1's goal since 258); Boredom Dampers is a
  Society row.
- **Earth Tech, follow-up (Matt, 2026-12-03; 224).** The Cortex's unlock was Introspection,
  an early Society upgrade; since 258 it is quest 2.2 Artificial Cognition's project
  ([act2.md](act2.md), *Act 2's main quest line*), and Introspection's slot is Quiet Mind, an
  ordinary Society row. The Consensus Engine, Meta-Controller and Temporal Vault
  are deleted (never approved). *(defaults, 224)* Their quests (3.1, 3.2, 4.1) ask for
  400, 1,000 and 2,000 Earth Tech made in a timeline (kept in 248: what the player sends
  kept its scale); 3.2 and 4.1 set the `reset_plan` and
  `vault` flags; zero-cost Fund is gone with the Consensus Engine.
- **Earth Tech in the retirement gap (Matt, 2026-12-03; 232, parked P1, replacing 224's
  default).** At each retirement every passive track (not Fringe) gets its passive growth for the gap's days
  (passive only: no funnel, no Proving Grounds); thresholds crossed reach upgrades as
  usual.
