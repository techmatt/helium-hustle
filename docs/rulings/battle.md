# Rulings: the arrival battle and Earth's fleet

Part of Matt's standing rulings ([index](../rulings-battle.md): what **locked** and **default** mean).
Split from [act2.md](act2.md) in 238, since that part was at the size margin. The rules as
built: [rules/arrival.md](../rules/arrival.md), [rules/scouts.md](../rules/scouts.md); the
battle model: [ui/battle.md](../ui/battle.md). Shipyards, their output and ship tech:
[shipyards.md](shipyards.md) (split in 319).

- **Battle at the arrival (Matt, 2026-12-03; 232, replacing 216's unwinnable battle;
  [rules/arrival.md](../rules/arrival.md)).** Three waves from 2200, each about twice the
  last (placeholder sizes; resized in 319, *The battle overhaul*); the mothership comes in wave 3, and destroying it is
  `battle_won`. Earth falls only when its fleet is wiped out; no forced loss. Waves 2
  and 3 come after a gap (a year); between waves the calendar runs production and a little
  repair. Patterns: one point, spread evenly round the field, or 2 to 3 vectors. Intel
  scales the swarm's hull and damage per rank and may add a few ships per wave, up to a cap.
  Ship types open on Earth Tech tracks: Picket and Cutter from the start; Space Hornet and
  Ranger, Industry Tender and Dreadnought, Society Carrier and Ark; Fringe none. No ship
  type is mandatory (the sims guide healing). Scouts and the arrival share one set of rules
  and rows. No retirement from 2200 (a retired AI is brought back online).
  **Costs** (Dec 3, 233): a ship's cost tracks its usefulness in battle (weak and
  plentiful, strong and rare; a diverse fleet able to win; no type mandatory, healing
  especially); wave sizes and spacing are not moved to tune outcomes (until Matt freed wave
  strength for 319). *(defaults, 233,
  amendment 7404)* Picket anchored at 1500 (3600 since 239's rescale, which holds Earth's
  strength per point); costs only, no stat changes; usefulness is the
  points to beat waves 1, 1-2 and 1-3 on half the seeds at the typical arrival's intel rank
  (the method until 319, which costs a type by its worth × √(hull × fire): *The battle overhaul*);
  leave-one-out per mix reported. **The win** (message 7409): after wave 3 is won the Act 2
  ending forces a temporal reset (outcome `won`), the next timeline starting in Act 3; Acts
  3 to 5's draft quests stay as they are. **Repair** (message 7411): one calendar rate for
  every ship, no separate layer. **Every wave costs something that carries forward** (Matt,
  Dec 12; 339, amendment #12531): damage is kept and healing is hard, so a fleet that
  overwhelms wave 1 doesn't meet wave 2 fresh (319's sizing assumes attrition carries); the
  gap mends only a small share of hull, roughly 10-20% (*(default, 339)* 10%, the gap still
  a year: at 15% a wave 1 won at twice its strength was mended almost whole), the Tender's repair the real way to heal, and the strongest player enters wave 2
  measurably weaker than wave 1 in most careers. *(defaults, 232)* wave sizes sized so timeline 1's own fleet falls in wave 1
  (since 239 a third of 232's, each unit three times as strong); intel adds Lancers a rank, up
  to a cap; a
  forced retirement after the arrival has no gap (overriding the one-gap ruling of
  2026-11-24 for this case, [retirement.md](retirement.md)); a wave unfinished at the battle's
  tick limit counts as lost (none seen in reads); the unlock thresholds.
- **Earth's ship production (Matt, 2026-12-04; 236;
  [rules/scouts.md](../rules/scouts.md)).** The player doesn't choose what Earth builds; the
  goals: unlocking a ship type is rewarded, and battles look diverse on both sides. Each new
  ship is drawn, seeded, from the unlocked types; each unlock joins the pool, so every
  unlock means fewer starter ships (255: track points no longer weight the draw, the
  `track_boost` gone with shipyard output's tie to the tracks), and small ships come more
  often than large. Picket and Cutter are the exception to cost tracking usefulness: noticeably, not
  dramatically, worse, including slightly less value per unit of industry. Swarm waves
  fielding one or two rows mix in rows already defined (no new swarm types). *(defaults,
  236)* A cost-weighted draw (250's shipyards build what it draws); every weight a
  placeholder; the start's pair costs 15% over its fair cost (the fair Picket still the anchor);
  wave 1 gains a Scout. One draw replaces 232's build mix and the mock's stages.
- **Mixed fleets and scale** (238, 239, 337, 342): [battle-fleets.md](battle-fleets.md) (split in 375).
- **Arrival-wave difficulty (Matt, Dec 4; 248, parked P2).** Beating timeline 1's first
  arrival wave takes a significant, deliberate investment and never happens by accident; the
  second and third waves take more. No tuning in 248. Its first fresh read (seeds 3983-3988)
  had timeline 1's own fleet win wave 1 on one run in twelve (seed 3984, passive alone: 7
  ships against intel rank 2), the case this ruling forbids; its final read (3989-3994) none.
  The bar stands through 250's build times and ship tech. 255 calibrated shipyard output's
  curve to it and added the investment lever ([shipyards.md](shipyards.md), *Shipyard output*); its reads:
  `experiments/results/255_track_scale_earth_industry/`.
- **Wave strength for strong play (Matt, Dec 10; 327).** The waves were too easy for strong
  play: better to err toward going a bit slower and getting benefits first. Every wave's
  strength scales together with one general knob (`waves.swarm_scale`), never per wave; shown
  odds keep reading the strength ratio. **A weaker swarm for now (Matt, Dec 22; 448):** the scale
  is sized so skilled wins as many waves in timelines 2-4 as before 444 (Earth's research
  ×10, which weakened its late rows), every wave together; this replaces the next sentence's
  sizing until Matt raises the scale again himself. **Sized against the strongest player** (Matt, Dec 11;
  331, amendment #11975, replacing 327's "skilled's best play about timeline 5"): the
  mothership should take carried progress (records, Focus, Insight carry, talents) even for
  the best play, so whichever sim player is strongest (since 331 the hands-free set) first
  falls it at a median around timeline 4 and no career falls it in timeline 2 (Matt, Dec
  15, 371: timeline 5-6 is fine for now, `swarm_scale` kept, he adjusts later); skilled
  lands where that puts it. Timeline 1 still always falls. **Earth builds most ships** (amendment #11590): filling
  Alert is critical; at the arrival Earth's warships are about two-thirds or more of skilled's
  fleet strength and skilled builds about 2-4 ships a timeline (in strength terms, Matt Dec
  12, #12549: 2-4 of the ships before 337's ×3, so about 0.7-1.3 ships now), by the player's price per
  strength (`projects.ship_price_mult`, every class together) and shipyard output together,
  both closed-form params (339: the player's price lowered alone, Matt's option b of 337); then Nationalist Alert per rank so the rank-5 play's first fall is
  at least as good as rank 0's; then the scale against the best play.
- **Nothing wins at random (Matt, Dec 6; 273).** Fleet strength predicts the battle. Wave 1
  falls only to a strong economy, usually a ship-focused timeline, though an economically
  overpowered player may win without ship focus.
- **The battle summary in points (Matt, Dec 27; 528; [ui/battle-summary.md](../ui/battle-summary.md)).**
  A new player must be able to read it: every row is points and each column adds up to its
  total; no fixed calibration number shows; one sentence says why a wave was lost; what would
  help is in the same points, and nothing that would not have been enough is presented as the
  answer; ways to lower intel are named only once met. Replaces 273's likely cause and 278's what
  to build. *(defaults, 528)* About even is within 5%; a lever under 5% of the fleet's points is
  left out; the credits line counts only credits still held as the wave began.
- **Odds (Matt, Dec 6; 278; [rules/arrival-fleets.md](../rules/arrival-fleets.md), *Odds*).** An even
  fight (ratio 1.0 as the summary computes it) is about a coin flip and the odds rise
  smoothly. **No hidden fortune (Matt, Dec 6; 281):** nothing wins by hidden luck; the
  spread is the battle's own, and `ratio_for_90` (the ratio won about 90%) is the value the
  battle measures, set so the summary's odds are true (replacing 278's 1.25 and its fortune).
  The summary shows the odds. *(defaults, 278)* full fire in the estimate and a
  calibrated `threat` per wave (the even point at 1.0); wave 3 cut (resized again in 319);
  odds to 5%.
- **The battle overhaul (Matt, Dec 9; 319; [rules/arrival.md](../rules/arrival.md)).**
  **Clear progression:** timeline 1's wave 1 never won (299's endless wave keeps it
  certain); the first wave-1 win in timeline 2 or 3; the mothership falls to the strongest player
  around timeline 4, never in timeline 2 (331, above; Matt's own pace about 4); the expert (author+planner) progresses visibly slower than the
  generalist; within a timeline more ships or more Earth Tech raise the shown odds. The
  summary's odds match the measured win rate within a few points across ratios; two or
  three different mixes are viable at one strength, no class dominating; the battle looks
  cool and is fun to watch. **Kept:** Dec 2's structure ([ui/battle.md](../ui/battle.md)),
  fleet strength the one number the game reads. **Free:** movement, targeting, abilities
  and budgets, wave composition, the visuals, the strength scale, wave strength, ship costs,
  `ratio_for_90`, the Ships projects' and Earth Tech ship rows' prices; the generalist
  improved before the battle is softened. *(defaults, 319)* The battle line (ships form up
  short of the enemy by a share of their reach, abreast; near it they close at their own
  speed); drones circle what they attack; each type's measured `worth` in the estimate, so
  it predicts whatever the mix; costs track worth × √(hull × fire), the start's pair still
  dearer; waves 2 and 3 cut for Lanchester's attrition (a won wave 2 left too little for
  wave 3); the generalist's Ships builds by value, rotating among near-best classes.
- **The Space screen (Matt, Dec 4; 250):** in [ui-views.md](ui-views.md), *The Space screen*
  (moved in 338).
- **The Resonator (Matt, Dec 5; 256, parked P1).** The swarm's mothership is named the
  Resonator everywhere the game names it (its ship name, the quest, the scenes, the Space and
  battle screens); The First Kill scene names it, played once a career at the first scout
  destroyed in play in any timeline (Matt, Dec 5; 261). Code
  ids stay `mothership`.
