# Rulings: mixed fleets and scale

Part of Matt's standing rulings ([index](../rulings-battle.md): what **locked** and **default** mean).
Split from [battle.md](battle.md) (375), since that part was near the size margin: how Earth's
fleet and the swarm mix types, and how many ships a battle fields. The rules as built:
[rules/arrival-fleets.md](../rules/arrival-fleets.md), [rules/arrival.md](../rules/arrival.md).

- **Mixed fleets (Matt, 2026-12-04; 238; design doc, Storyline tab;
  [rules/arrival-fleets.md](../rules/arrival-fleets.md)).** Mixed fleets beat single types in two ways.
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
  the best single type. **Leans (Matt, Dec 11; 337):** a mix pays off loosely, not by a
  codified rule; capital ships (Dreadnought, Carrier, Ark, Tender) lean toward the mothership
  and Lancers, small ships (Picket, Cutter, Hornet, Ranger) toward Drones. **(Matt, Dec 11;
  337)** The Ranger, a scout and Resonator hunter, leans only a little toward Drones and more
  toward the mothership and the fast role, and the Carrier's escort pair is × 2: on the full
  lean a Ranger-only fleet beat every mix. *(defaults, 342)* the Ranger also weak on Lancers
  (0.5), so a lone Ranger fleet meets a bad role; 238's bar holds at the shipped
  `swarm_scale` and 0.1 over it. **Roles** (message 7719): "one or two" counts roles, not rows: swarm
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
  stands for three); ships and swarm units drawn about 1.2 times the size. **Fewer, stronger
  ships (Matt, Dec 11; 337):** about 10-20 Earth ships when the mothership first falls (the
  strongest player's median), most types soon drawn as flocks so the screen stays full;
  Earth's yards build 70% or more of them. *(defaults, 337)* k = 3 on Earth's side alone (that
  fall's count on 336's rules over 15): each type's hull, fire and
  cost and the Ships projects' prices × 3, pair reaches × √3; `build_days` kept (255's
  ruling, by size); the swarm unchanged.
