# Rulings: the arrival battle and Earth's fleet

Part of Matt's standing rulings ([index](../rulings.md): what **locked** and **default** mean).
Split from [act2.md](act2.md) in 238, since that part was at the size margin. The rules as
built: [rules/arrival.md](../rules/arrival.md), [rules/scouts.md](../rules/scouts.md); the
battle model: [ui/battle.md](../ui/battle.md).

- **Battle at the arrival (Matt, 2026-12-03; 232, replacing 216's unwinnable battle;
  [rules/arrival.md](../rules/arrival.md)).** Three waves from 2200, each about twice the
  last (placeholder sizes); the mothership comes in wave 3, and destroying it is
  `battle_won`. Earth falls only when its fleet is wiped out; no forced loss. Waves 2
  and 3 come after a gap of half a full repair; between waves the calendar runs production
  and repair. Patterns: one point, spread evenly round the field, or 2 to 3 vectors. Intel
  scales the swarm's hull and damage per rank and may add a few ships per wave, up to a cap.
  Ship types open on Earth Tech tracks: Picket and Cutter from the start; Space Hornet and
  Ranger, Industry Tender and Dreadnought, Society Carrier and Ark; Fringe none. No ship
  type is mandatory (the sims guide healing). Scouts and the arrival share one set of rules
  and rows. No retirement from 2200 (a retired AI is brought back online).
  **Costs** (Dec 3, 233): a ship's cost tracks its usefulness in battle (weak and
  plentiful, strong and rare; a diverse fleet able to win; no type mandatory, healing
  especially); wave sizes and spacing are not moved to tune outcomes. *(defaults, 233,
  amendment 7404)* Picket anchored at 1500 (3600 since 239's rescale, which holds Earth's
  strength per point); costs only, no stat changes; usefulness is the
  points to beat waves 1, 1-2 and 1-3 on half the seeds at the typical arrival's intel rank;
  leave-one-out per mix reported. **The win** (message 7409): after wave 3 is won the Act 2
  ending forces a temporal reset (outcome `won`), the next timeline starting in Act 3; Acts
  3 to 5's draft quests stay as they are. **Repair** (message 7411): one calendar rate for
  every ship, the gap half of `repair_days`, no separate 10-20% layer. *(defaults, 232)*
  `repair_days` 730 (gap a year); wave sizes sized so timeline 1's own fleet falls in wave 1
  (since 239 a third of 232's, each unit three times as strong); intel adds Lancers a rank, up
  to a cap; a
  forced retirement after the arrival has no gap (overriding the one-gap ruling of
  2026-11-24 for this case, [projects.md](projects.md)); a wave unfinished at the battle's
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
- **Mixed fleets (Matt, 2026-12-04; 238; design doc, Storyline tab;
  [rules/arrival.md](../rules/arrival.md)).** Mixed fleets beat single types in two ways.
  **Counters:** each human ship type does extra damage to one or two swarm types and less to
  the others; swarm waves field three or more types, so a single-type fleet always meets a
  bad matchup and a mix covers them; the table is a placeholder, labeled as one in config.
  **Signature pairs:** a few pairs help each other (examples: Tenders repair nearby ships;
  Carriers launch small craft that fight beside escorts; big ships screen small ones, 235's
  `field.screen`); which pairs is a placeholder, two or three new ones enough. Still: cost
  tracks usefulness, except that the starter pair is noticeably worse, including in value
  per industry (its penalty may move, a dramatic change fine); some ships are usually lost
  unless superiority is overwhelming; scout fights use the same rules. *(defaults, 238)*
  Counters multiply only humanity's fire, and an attack takes the types it counters most
  first; the Carrier's craft are a fire boost to small ships near a Carrier, not units;
  the new pairs are Carrier and small escorts, Ranger spotting for Hornets, and a Tender's
  repair of big ships; in the calendar's scout fights the counter applies and a damage pair
  counts when both types are at the site; the bar for "clearly fewer points" is 10% under
  the best single type. **Roles** (message 7719): "one or two" counts roles, not rows: swarm
  (Drone), line (Lancer), heavy (mothership) and fast (the weaponless Scout and Surveyor), the
  fast role on light, quick types, never a big hull such as the Dreadnought.
- **Scale (Matt, 2026-12-04; 239; design doc, Storyline tab;
  [rules/arrival.md](../rules/arrival.md)).** Swarms can be big, while Earth's ships are
  fewer, with more power per unit; the goal is a battle that looks beautiful and feels epic.
  **Placeholder budget:** Earth fields at most about 40 ships in any battle, a swarm wave at
  most about 150 units: a budget for counts, not a target. The budget binds played arrivals
  and the winning mixes, not offline calibration grids (single-type fleets are a measuring
  tool, reported; message 7750). No spatial index. *(defaults, 239)* One factor, 3, on both
  sides: every ship's hull and fire, and the Drone's and Lancer's with a third as many a
  wave; the one-off mothership, Scout and Surveyor unchanged; pair reaches × √3 (each ship
  stands for three); ships and swarm units drawn about 1.2 times the size.
- **Arrival-wave difficulty (Matt, Dec 4; 248, parked P2).** Beating timeline 1's first
  arrival wave takes a significant, deliberate investment and never happens by accident; the
  second and third waves take more. No tuning in 248. Its first fresh read (seeds 3983-3988)
  had timeline 1's own fleet win wave 1 on one run in twelve (seed 3984, passive alone: 7
  ships against intel rank 2), the case this ruling forbids; its final read (3989-3994) none.
  The bar stands through 250's build times and ship tech. 255 calibrated shipyard output's
  curve to it and added the investment lever (*Shipyard output*, below); its reads:
  `experiments/results/255_track_scale_earth_industry/`.
- **Nothing wins at random (Matt, Dec 6; 273).** Fleet strength predicts the battle. Wave 1
  falls only to a strong economy, usually a ship-focused timeline, though an economically
  overpowered player may win without ship focus. After each wave the battle summary shows
  both sides' strength, what's behind it and a loss's likely cause
  ([ui/battle.md](../ui/battle.md), *The battle summary*).
- **Odds (Matt, Dec 6; 278; [rules/arrival.md](../rules/arrival.md), *Odds*).** An even
  fight (ratio 1.0 as the summary computes it) is about a coin flip and the odds rise
  smoothly. **No hidden fortune (Matt, Dec 6; 281):** nothing wins by hidden luck; the
  spread is the battle's own, and `ratio_for_90` (the ratio won about 90%) is the value the
  battle measures, set so the summary's odds are true (replacing 278's 1.25 and its fortune).
  The summary shows the odds ("ahead 1.20× — about 90%"); a loss's cause weighs shipyard
  output, the alert level and ship tech. *(defaults, 278)* full fire in the estimate and a
  calibrated `threat` per wave (the even point at 1.0); wave 3 cut to 30 Lancers and 70
  Drones; odds to 5%.
- **Shipyards (Matt, Dec 4; 250; [rules/production.md](../rules/production.md)).**
  **Build time per type (Matt, Dec 5; 255, replacing 250's one build time):** small ships
  about 2-3 years, big ones about 3-4 (placeholders, by size); little effect on the overall
  game, it makes the yards more interesting. No shipyard count and no buying a yard: while building, a ship draws its cost ÷ build time
  a year from realized production, and a new keel is laid whenever unspent production can
  fund another, so more production builds more ships at once. The type drawn stays 236's.
  *(default, 250)* A bank of unspent production; a keel is laid while it covers the next
  ship's day's draw, and keels draw oldest first, so at most the newest is short and nothing
  sits idle; ships under construction keep building between arrival waves; the mock builds
  by the same rule.
- **Shipyard output (Matt, Dec 5; 255; [rules/production.md](../rules/production.md)).**
  Its own curve, X + Y × (years since 2100), by the calendar, so a given year's production is
  the same in every timeline; it no longer comes from Earth Tech track points. The alert level
  still sets the warship share. **Two kinds of upgrade:** growth rows multiply Y from the day
  reached (no jump), level multipliers multiply the whole figure at once (Total
  Mobilization ×1.5). Closed form, piecewise: production = (X + Σ Y × growth multiplier in
  force × years in each stretch) × level multipliers; the Space screen's production dropdown
  shows both. X and Y are calibrated (no upgrades) to the arrival-wave ruling above.
  **The investment lever (Matt, Dec 5; message 8310):** X and Y stay the base (passive never
  wins wave 1); the Industry growth rows sit past passive's third of the track (about
  33,000+ since 258's doubled scale), so only what HELIOS sends reaches them (or Focus, itself bought by sends' record
  and ranks), and are strong enough to matter (×1.25
  to ×1.5 each, placeholders); likewise any ship tech row below the third. Bar: a skilled
  player investing in Industry and Space (funnel and Proving Grounds) beats timeline 2's
  wave 1 on roughly half of seeds, passive alone almost never; timeline 1 stays a loss.
  *(defaults, 255; doubled by 258)* Industrial Policy ×1.25 at 35,000 and Robotic Shipwrights
  ×1.25 at 48,000; Fire Control moved to 35,000. 255's fresh read (seeds 4013-4024): passive 0 of 12
  in both timelines; the investor 9 of 12 in timeline 2, and 1 of 12 in timeline 1 (open for
  Matt: "stays a loss").
- **Shipments raise shipyard output (Matt, Dec 5; 270; [rules/production.md](../rules/production.md)).**
  Shipyard output × (1 + 0.25 × L / (L + half)), L this timeline's launches, each weighted by
  how full the pad was (a full pad counts 1). A bonus, never required; Promote and market
  prices don't affect it. Since 299 it is Feed the Yards' reward: nothing, line hidden, until
  then. Shown as its own line in the Space panel's Shipyard output
  breakdown. *(default, 270)* `half` is 60, half a skilled player's weighted timeline-1 end
  total (the sim's skilled player ends timeline 1 near 100-135, 4 seeds; the midpoint count
  itself was not read),
  so a skilled timeline 1 ends near two thirds of the most; Earth Tech's track passives
  (Industry output, Aerospace strength, Society alert level, Fringe intel) are its
  [earth-tech.md](earth-tech.md) entry.
- **Earth ship tech (Matt, Dec 4; 250; [rules/production.md](../rules/production.md)).** A
  combat-strength multiplier for human ships, mirroring Swarm intel's: a few Space-track
  Earth Tech rows each give a placeholder +10%. Space becomes the combat track; the rows sit
  among its placeholders. *(defaults, 250)* Three rows (Fire Control, Ablative Armor,
  Targeting Grid) replace Staged Burns, Cislunar Relay and Ion Drives; they multiply (×1.1
  each, as intel's ranks do) and, like intel, raise hull and fire.
- **The Space screen (Matt, Dec 4; 250; spec [ui/space.md](../ui/space.md)).** Gravitas: important beats can't be missed, things feel big, details sit in
  dropdowns. **Layout:** a column of cards left of the Earth image (the image may shrink a
  little), each a big headline number, one plain sentence and a dropdown with the breakdown;
  Earth's cards blue, the Swarm's red. Top down: the countdown (years to the arrival, the
  date); the alert level (its fill and "The shipyards run at N% of their output"; its
  sources and daily rate); shipyard output (realized ship points a year; full
  output and its sources); shipyards (each ship under construction with type, progress and
  ETA; the fleet as ship icons by type); the strength matchup ("Our ships ×A · Swarm ×B",
  intel's rank, its bar to the next and "+N a day from K scouts"; each source); the scouts
  here, each with its time until it teleports away. **Key beats:** a scout's arrival, a wave
  closing, a ship launched and a battle starting show a banner across the top of every view;
  the Space tile pulses while scouts are here; first-of-kind beats keep their modals.
  **Battle here:** an arrival wave is fought on the Space screen, not a separate panel: on its
  day the game switches to Space, the calendar pauses while it plays, the cards collapse to a
  slim strip of battle cards (our ships, theirs, the strength matchup, waves to come) so the
  fight gets most of the screen, then a result banner with Continue (or the fall's scene).
  *(defaults, 250)* A banner stays about 6 seconds, clicks passing through it to the controls under it
  (297), three at most; a wave
  closes when its last scout is gone (destroyed or teleported away); the cheats menu's battle
  mock keeps its own panel.
- **The Resonator (Matt, Dec 5; 256, parked P1).** The swarm's mothership is named the
  Resonator everywhere the game names it (its ship name, the quest, the scenes, the Space and
  battle screens); The First Kill scene names it, played once a career at the first scout
  destroyed in play in any timeline (Matt, Dec 5; 261). Code
  ids stay `mothership`.
