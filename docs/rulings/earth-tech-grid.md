# Rulings: Earth Tech's grid

Part of Matt's standing rulings ([index](../rulings-growth.md): what **locked** and **default** mean).
Split from [earth-tech.md](earth-tech.md) in 271 (that page near the size margin): what goes in
Earth Tech's rows and where. The rest of Earth Tech (tracks, pacing, control, the systems):
[earth-tech.md](earth-tech.md). The rows as built: [tables/earth-tech.md](../tables/earth-tech.md),
generated from content; how the special ones work: [rules/earth_tech_rows.md](../rules/earth_tech_rows.md).

- **The grid (Matt, Dec 5; 271; design doc, all approved).** Matt's approved grid is the
  content ([tables/earth-tech.md](../tables/earth-tech.md)), and every
  shipped row it didn't list was removed (Heavy Pad, Reusable Stages, Ablative Armor, Targeting
  Grid, Boredom Dampers, Open Archives, Public Outreach, Prefab Habitats, Automated Mining,
  Civic Forum, World Congress, the Materials and Power picks, Robotic Shipwrights, Industrial
  Policy, Fire Control, Quiet Mind, Assembly Lines, the old Mass Driver cargo node, every
  Placeholder). **Layout rules:** the 12 shared rows and their thresholds stay; the empty slots are
  Industry 6 and 10, Aerospace 10, Society 4 and 11, Fringe 3 and, until Chorus Tech opens, 11 (Matt, Dec 26; 513; Jan 1; 665: [chorus.md](chorus.md)), scattered: never the same pair twice, never R1, R2 or R12, never a whole
  empty column; capstones at R12, Axioms in R9-R11, second ship rows at R8 (Matt, Dec 28; 550: rows 8 and 9 swapped on all four tracks, thresholds staying by row). **Content rules:**
  buildings, projects and research come only from Earth Tech; upgrades increase scale and
  never replace a function, unless deliberately; an either/or is a tough choice, never one
  with an obvious winner; no foresight effects; Axiom add-ons and nodes don't repeat their
  track's passive lever. **Numbers:** vague amounts get concrete numbers, each
  checked against the params (Matt, Dec 15; 374); per-run bonuses on cheap commands stay
  tiny. **Names:** nothing is named that the design doesn't name. **Artificial Cognition**
  (Society R1 since 289, swapped with the Meditation Garden at R2 so its main quest doesn't
  wait on a late row; Matt, 2026-12-07) is the Earth Tech tutorial: its project's unlock moves from the quest to the
  row, the quest Artificial Cognition points there and still completes on the project, and
  the row shows its name from the start (270's flag). *(defaults, 271, open to Matt)* A
  "[research]" row opens a science-priced research item (Research panel, kept per run as all
  research is) rather than giving the effect itself; Fringe R8 is a `forever` project whose
  completion turns the row into the +10% science passive from then on (Matt's grid over 264's
  "no replacement nodes" for this one row); a row the design leaves unnamed shows a short
  effect label; **Industry row 2 is Overclocking (Matt, Dec 13; 350)**: reaching it opens
  Overclock Mining and Overclock Factories directly (Overclock Protocols research removed, so
  overclocking leaves Act 1, intended), Overclock Boost staying research shown once the
  commands are open; its old price growth cut is Modular Construction's, a Chorus Tech pick since 664
  ([chorus.md](chorus.md)); the Mass Driver is
  one launcher with a picked good (*The rebalance*, below), launching full when the
  energy on hand (at most the cap: Batteries hold it) covers its pulse, a full launch for 270's count; the Mining Charter is
  ×1.25 on every land gain (purchases, a run's starting land) and, once a completion, +25% of the land owned that day, free (Matt, 515); the Fusion Accord multiplies
  Helium-3's demand at launch, past the ceiling; Creative Frenzy's science (Fringe R7) is on all science made (`science_output_mult`'s scope since 499); the Fusion Plant's ignition is 200 energy (277; 271's 750,
  5× a Battery's cap, read −4% credits bought against barred, 200 +6.5%); a "Pick one" the design leaves unnamed reads "Pick one", and where the grid's two options aren't beside it, its parts follow: "Pick one: Heavy Lift or Launch pay +20%" (656).
- **The rebalance (Matt, Dec 26; 513, every number his).** Why: credits came too easily, loading was too
  easy, several rows were badly out of balance, and the game is detail-heavy, so where there is a choice,
  fewer buildings. No number here is retuned to make a sim player or a test pass.
  - **Industry:** R1's other pick is 20% less building energy upkeep; R7 is the Cryo Data Center alone
    (the Ice Extractors' research went); R6 is empty.
  - **Aerospace** (order Matt, Dec 28; 550): R1 the Laser Uplink, its price cut to suit row 1 (6,000 credits, 400
    circuit boards), aiming at a payback in about one early run with two processors on Run Simulations; its energy is 8,000
    since 613 (Matt, Dec 30; was 2,000), so that the player sets out to pay it ([projects.md](projects.md), *Power as a price*); R6 the
    Vault ([buildings.md](buildings.md)); R2 **Earth Grid Expansion**, which opens Buy Energy and
    offers the Microwave Receiver project; R4 Momentum Tether (R3 until 542: every track's first ship is at R3) halves a pad launch's propellant and its
    energy; R5 Heavy Lift or launches pay 20% more; R7 the Mass Driver; R11 Rapid Cycling, launches +20% pay,
    pads back in 10 days, not 20, and Mass Driver launches at half the energy (Matt, 550).
  - **Society:** R2's other pick is +15% ideology gain on every axis; R5 the Broadcast Tower says its nudge as every
    market's resting demand, 50% to 60%, read from the params; R6 the Mining Charter and R10 the Fusion
    Accord (they changed places); R7 the Philanthropy Foundation.
  - **Fringe:** R4 Theorize gives 0.1 Insight; R5 the shorter retirement gaps; R8's project, Lasting research, adds 2 a day to
    Earth's own research, for good (Matt, Dec 26; 514, in place of 513's daily science). He chose 2 over 3 so
    that Acts 3 to 5 have room to make the player feel powerful.
  - **Axiom nodes** each also give one talent point while held, gone with the timeline as the Axiom is; the Cortex names
    where it came from.
  - **The Mass Driver** answers loading being hard: no processor, upkeep, propellant or return wait. Each working
    segment does one free Load a day, by the command's own amount, so all that raises a Load reaches it; it
    launches 200 cargo for 200 energy; three or four segments should be plenty. **No cargo** stops it and keeps
    what is aboard, by its goods list or `set mass driver no cargo`; no new button.
- **The row grid (Matt, Dec 5; 268).** **12 shared rows:** every track has the same 12 rows,
  lined up across tracks; row k's threshold is `total × (k/12)^exponent`, `total` 1,000,000
  and `exponent` as params. *Matt, 2026-12-07 (289):* `exponent` 1, rows evenly spaced (was
  2): the squared curve crowded unlocks into Act 2's first retirements, when the player
  already has plenty to learn; the capstones stay put, and later first ship rows and a weaker
  early fleet are accepted, no balance chase. A content row names its row (1-12), not a threshold; a track
  may leave a row empty. **Axiom nodes:** five (one each in Industry, Aerospace and Society,
  two in Fringe), each one extra Axiom to the Cortex while held (it resets with the timeline,
  of its branch since 270) plus a nice passive bonus, its add-on. **Add-ons:** a row may carry
  a second, smaller effect; the hover card labels it "+ add-on". (268's mapping of the shipped
  rows and its Placeholders were replaced by the grid above.)
- **Capstones (Matt, Dec 4; 248).** One per track, its last row: hard to reach (a lot of
  direction) and very powerful. Industry: shipyard output +50% (warships). Aerospace: a
  global project giving humanity one unique supership, **AEGIS**, strong enough to let the
  player do much less elsewhere (placeholder: worth several Dreadnoughts in the battle mock).
  Society: **Unity**, since 271 funding one ideology lowers the others 50% less (it still
  needs Rhetoric talents and is never all-positive). Fringe: **Swarm Jammer**, a
  project that, once complete, removes a large amount of swarm intel every day (placeholder:
  enough to hold intel near zero at a normal scout pace). *(defaults, 248)* Capstone projects
  unlock while their row is held; AEGIS joins the fleet once, at completion, and is not
  rebuilt if lost; the Fringe project's grant and the Jammer run in the retirement gap too;
  the grant is Earth's own research, not counted as made.
- **Fringe's first branch (Matt, Dec 4; 248).** "Pick one", Fringe's first row (First
  Results): (a) a global project granting Fringe Earth Tech every day, or (b) a flat income
  buff (+10% on every credit since 271's grid; 248 had +20%). The intended trade: early the
  buff, mid-game the project, late game the buff again. The project grants about Earth's own
  passive rate on the other tracks (message 8075: the number in content), so Fringe gets
  roughly the share a track gets from Earth.
- **Electrochemistry (Matt, Dec 4; message 8082).** An early-ish Industry row (R1) that opens
  the Fuel Cell Array directly (a key reason to advance Industry early); the Electrochemistry
  research and the Chemical Energy Initiative are gone, so Fuel Cells are Act 2 only. Since
  289 the row is a "Pick one" (below).
- **A building row as a "Pick one" (Matt, 2026-12-07; 289).** Electrochemistry (Industry R1)
  and Meditation Garden (Society R2) each became a "Pick one" that keeps its row name: the
  building (Fuel Cell Array; Meditation Garden) or a bonus (since 513 buildings use 20% less energy; ideology gain +15%). Why:
  a player who needs the building can take it, and one who doesn't still gains. Only these
  two: Matt designs the other building rows' choices later.
- **Fringe row 4: Theorize gives Insight (Matt, Dec 22; 452, replacing 293's and 295's project
  there).** The row gives its effect as soon as it is reached, with no project first; what the
  project opened is the Metaprogramming research's ([programs.md](programs.md), *Three
  researches*). Row 7 is plain Creative Frenzy. That leaves row 8 the only row whose project
  replaces it.
- **Tech level (Matt, Dec 20; 431).** Each Earth Tech track has a Tech level: the nodes
  reached on it this timeline, 0 before the first. Level equals position, 1 to 12: an empty
  slot counts as a level like any other, and the capstone is level 12. "Tech level" is the
  name everywhere: the screen has a "Tech level" row of 1 to 12 above "Points to reach", its
  hovers and cards number a node by it, and programs read it
  ([programs-readings.md](programs-readings.md)).
