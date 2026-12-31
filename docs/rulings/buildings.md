# Rulings: buildings

Part of Matt's standing rulings ([index](../rulings.md): what **locked** and **default** mean).
How buildings are bought, priced and run; card text and looks are [ui.md](ui.md), and
boredom's Recreation Dome [boredom.md](boredom.md). The rules: [../rules/buildings.md](../rules/buildings.md).

- **The Microwave Receiver is a project, not a building (Matt, Dec 26; 513, replacing 269's once-only
  building and 283's Earth Grid Expansion project).** One project about Buy Power, not two, and one building
  fewer: [projects.md](projects.md), *Buy Power*. Act 1 has no Buy Power.
- **Who is paid first in a shortage (Matt, Dec 30; 604).** Rows, each settled before the next: the
  propellant chain and power plants; Data Centers; Excavators and Launch Pads; Smelters and Refineries;
  Research Labs, Arbitrage Engines, Proving Grounds and Meditation Gardens; Fabricators, then later acts'
  buildings. One order for every upkeep resource; programs come before all of it. Why: a short spell
  without enough energy must not lock a base up. In Matt's play a Grid disruption stopped his Fuel Cells
  and they never restarted, as cheaper buildings took the energy Electrolysis Plants needed. A higher row
  short of what a lower one makes gets another try once that row is settled, and so does the row just
  settled, until nothing more can be paid. The Ice Extractor is last in its row: first, a base with little energy
  never restarts. A day that can pay everyone is played as before. **No special row for a base on Fusion
  Plants,** whose Excavators and Refineries wait for rows 1 to 3: an order that changes with what is
  switched on is a special case, and so little energy is rare and helped by pausing a program or buying
  power. Energy's breakdown lists its users in this order.
- **One output buff a building before any gets a second (Matt, 2026-12-07; 289).** No
  building gets a second buff before the others have a first: Deep Core Survey (extractors
  ×1.25) went, as Regolith Processing already buffs Excavators; Precision Lithography
  (Fabricators +50%, Act 2) took its place. Grid Recalibration left Act 1 for Earth Tech's
  Industry row 5: power plants +15% energy, each new one a flat 2,000 credits more. *Exception (default, 538):*
  Excavators get a second, as Matt's Lunar Cartography reward gives +15% ([projects.md](projects.md)).
  Grid Recalibration is a second on Solar Panels (after Panel Efficiency) and Fuel Cells (after Rich Fuel Mix),
  with its own price: the surcharge on each new plant.
- **No switching off a building with no upkeep (Matt, Dec 5; 269).** The card has no toggle
  for one, and any action or program verb that would switch it off is refused for it. *Default
  (269):* switching it on is refused too, so the program verb (`run` since 293, which
  replaced `pause` and `resume`) never offers it.
- **Ice Extractor price growth (Matt, Dec 5; 270).** ×1.6 a copy (was ×1.5); Modular
  Construction's cut takes it to ×1.55. Ice is meant to run short, so buying ice or
  propellant becomes a steady expense.
- **Energy in a price (Matt, 2026-12-08; 300).** Energy is something you spend to build, so
  Batteries limit how many copies of some buildings you can have: the Smelter (25), the
  Cryo Data Center (100) and Proving Grounds (100) add energy to the next copy's
  price, growing at the building's own `cost_scaling`; the rule refusing a price over its
  resource's cap does the rest, as for the Fusion Plant's 200. Their other costs and every
  other building stay as they were; Act 1 included.
- **Proving Grounds' price growth (Matt, Dec 5; 269).** ×1.1 a copy (was flat); land stays
  its main cost (Matt, Dec 24; 486: 6 land, was 8 since 299, and 600 credits; land should
  limit how many you build).
- **The building growth cut (Matt, Dec 5; 269; research since Dec 13, 350).** Modular
  Construction, research of 1000 science (*Blueprints*, per run as all research; an Act 3 row
  (Matt, Dec 19; 409: Act 2 has too many new mechanics), hidden until an Act 3 gate is designed,
  none yet; meant to be a poor buy until very late game),
  takes 0.05 off every building's price growth (×1.5 → ×1.45), for each building whose growth is
  above ×1.1, but not Proving Grounds. It was Earth Tech's Industry row
  2 until 350 (now Overclocking, [earth-tech-grid.md](earth-tech-grid.md)). **Floor:** the price growth of a building the cut reaches never goes below ×1.1 (Proving Grounds start at ×1.1,
  so neither the cut nor the floor applies to them, and the Cortex's percentage cut still does). Hitting the floor is a
  design bug: a check (a test) holds that no building reaches it under every research cut and
  the full Cortex stack; if one does, record it, and don't change content to avoid it. The Tachyon
  Condenser, Neodymium Mine and Dyson Foundry are Act 3+ content, placeholders until designed
  (Matt, 2026-12-08; they open only from Act 4's quests): left out of the cut, otherwise
  unchanged. *Defaults (269):* the flat
  cut comes before the Cortex's percentage cut (`1 + (s − 0.05 − 1) × m`); the floor is a config
  param and binds only buildings the cut reaches.
- **A Solar Panel makes 7 energy a day (Matt, Dec 28; 544; was 6).** Why: energy was too tightly tuned early
  on; advanced players can deal with it, and the balance run after it (545) strengthened the swarm. Nothing
  else about energy moved: Panel Efficiency still adds 1, and upkeeps, Buy Power and the Fuel Cell stay. A new
  run gains 3 a day before anything is built.
- **The Storage Depot's stores (Matt, Dec 20; 428).** A depot stores titanium 40 (was 30) and
  regolith 80 (was 75); its other four stores stay. Why: solar panels were too restrictive to
  build otherwise. The Vault's share moves with it.
- **Land's price growth (Matt, Dec 27; 520, replacing 515's ×1.3).** ×1.5 a purchase in every act, the
  first 200 credits. Why: at ×1.3 land was too cheap, and at ×1.5 Humanist's discount
  ([ideology.md](ideology.md), *What a rank does*) is worth far more credits, so it is the way to a
  large base.
- **Overclock (Matt, Dec 29; 577).** A run lasts 10 days and costs 3 energy and 1 science (was 5 days, 6
  energy); +5% each, multiplying, up to +30%, or +50% with Overclock Boost (was +50% and +100%). Nobody used
  it: holding both groups at the limit took about 3.6 processors. *The reasoning:* its cost is flat while its
  worth grows with the buildings it covers, so in upkeep it should break even with building more extractors
  at about 20 of them and pull ahead beyond. Factories break even earlier but are limited by what feeds
  them. **Overclocked factories use as much more material as they make more**, never more energy: the
  energy saved is much of the reason to overclock a mid-sized base. One rule for both groups; extractors use
  no material. A shortage applies to the raised upkeep with no special case. If it proves too strong late,
  charging building energy is the first thing to add. Its talent makes each run worth 10%
  ([cortex.md](cortex.md)). *Default (577):* the card's output and material lines both include it
  ([ui-cards.md](ui-cards.md), *Building card values*).
- **The Lava-Tube Vault (Matt, Dec 5; 269).** A sealed stretch of lava tube, opened by an
  Earth Tech node, Aerospace row 6 since 550 (row 1 before) ([earth-tech-grid.md](earth-tech-grid.md)). Each adds to every cap the Storage Depot raises 5 × the Depot's own gain
  for that cap; it costs 3,000 credits and 150 titanium, ×1.7 a copy (Matt, Dec 26; 513),
  takes no land (it's underground) and has no upkeep (so no switching off). Why: Storage Depots
  cost regolith against a regolith cap they raise, so with no talents they stop at 8; the Vault
  lifts that ceiling with credits. *Defaults (269):* the Vault's
  share scales with `storage_cap_mult` as a Depot's does; the growth cut reaches it.
- **The Fuel Cell Array and Rich Fuel Mix (Matt, Dec 16; 386, from 385's viability read).** The
  Fuel Cell Array costs 100 credits and 10 circuits, its price step ×1.3. Rich Fuel Mix, a new
  research (name and price placeholders), needs Electrochemistry (shown while its Fuel Cell
  Array pick is held) and makes each Fuel Cell burn 50% more propellant and make 50% more
  energy, before every other modifier. *Default (386):* its price "1.5× Electrochemistry's" is
  read as 1.5× Electrochemistry's last science price as research (before 248, 1,000), as
  Electrochemistry is an Earth Tech row now (question 386_1 to Matt).
