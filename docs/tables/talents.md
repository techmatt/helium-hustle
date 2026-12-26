<!-- Generated from content/ and configs/baseline.json: don't edit. `python scripts/design_tables.py` rewrites it. -->

# Cortex talents

Every talent costs 1 point a rank, and has 1 rank unless its row says more. A blank name is a talent Matt has not named; other rows call it by its effect. Rules: [../rules/cortex.md](../rules/cortex.md); rulings: [../rulings/cortex.md](../rulings/cortex.md). Edit: `content/cortex.json` (names, connections), `content/cortex_effects.json` (effects).

## Serenity

| Tier | Name | Effect | Opened by any one of |
|---|---|---|---|
| 1 |  | Boredom cap +1000 | the core |
| 1 |  | Dream costs 40% less Energy | the core |
| 2 |  | Pick one: Each full pad launch removes 5 boredom **or** Theorize removes twice as much boredom | "Boredom cap +1000" or "ATLAS is appeased by 25% less Insight" |
| 2 |  | Humanist ideology gain +20% | "Boredom cap +1000" or "Dream costs 40% less Energy" or "ATLAS is appeased by 25% less Insight" or "Introspect costs 50% less Energy" |
| 2 |  | Pick one: **Lucid Dreams**: Dream removes 20% more boredom **or** **Deep Sleep**: Dream generates 0.1 Insight | "Dream costs 40% less Energy" or "Introspect costs 50% less Energy" |
| 3 |  | ATLAS is appeased by 25% less Insight | "Each full pad launch removes 5 boredom / Theorize removes twice as much boredom" or "Humanist ideology gain +20%" or the bridge Calm industry or "Retirement is 1 year shorter" |
| 3 |  | Introspect costs 50% less Energy | "Humanist ideology gain +20%" or "Lucid Dreams / Deep Sleep" or the bridge Long watch or "Retirement is 1 year shorter" |
| 4 |  | Retirement is 1 year shorter | "ATLAS is appeased by 25% less Insight" or "Introspect costs 50% less Energy" or Knowledge Exchange |
| 5 | Knowledge Exchange | Earth's scientists make 3 more Earth Tech a day | "Retirement is 1 year shorter" or "Society gain +10%" |
| 6 | Capstone | Society gain +10%; gives 1 Serenity Axiom | Knowledge Exchange |

## Logistics

| Tier | Name | Effect | Opened by any one of |
|---|---|---|---|
| 1 | Head start | Each run starts with +500 Credits and +100 of every other basic good (Regolith, Ice, Helium-3, Titanium, Circuit Boards, Propellant) | the core |
| 1 | Steady supply | Titanium, Circuit Board and Propellant output +10% | the core |
| 2 |  | Buy Power gives 25% more Energy | Head start or Passive Thermal Regeneration |
| 2 |  | Regolith, Ice and Helium-3 gathering +10% | Head start or Steady supply or "Launch pads are 25% bigger" or "Overclock / Propellant output +50%" |
| 2 | Cold Fabrication | Circuit Board output +20%, and each Fabricator uses 1 less Energy a day | Steady supply or "Overclock / Propellant output +50%" |
| 3 | Passive Thermal Regeneration | Each Battery makes 2 Energy a day | "Buy Power gives 25% more Energy" or the bridge Calm industry or "Overclock Mining and Overclock Factories last 2 days longer" |
| 3 |  | Launch pads are 25% bigger | "Regolith, Ice and Helium-3 gathering +10%" or "Overclock Mining and Overclock Factories last 2 days longer" or "Every storage cap but Energy's +25% / Ice Extractors produce 50% more Ice" |
| 3 |  | Pick one: **Overclock**: Energy production +10% **or** Propellant output +50% | "Regolith, Ice and Helium-3 gathering +10%" or Cold Fabrication or the bridge Lean grid or "Every storage cap but Energy's +25% / Ice Extractors produce 50% more Ice" or "Titanium contributions to global projects +25%" |
| 4 |  | Overclock Mining and Overclock Factories last 2 days longer | Passive Thermal Regeneration or "Launch pads are 25% bigger" or Knowledge Exchange |
| 4 |  | Pick one: Every storage cap but Energy's +25% **or** Ice Extractors produce 50% more Ice | "Launch pads are 25% bigger" or "Overclock / Propellant output +50%" or Knowledge Exchange |
| 4 |  | Titanium contributions to global projects +25% | "Overclock / Propellant output +50%" or Knowledge Exchange |
| 5 | Knowledge Exchange | Earth's scientists make 3 more Earth Tech a day | "Overclock Mining and Overclock Factories last 2 days longer" or "Every storage cap but Energy's +25% / Ice Extractors produce 50% more Ice" or "Titanium contributions to global projects +25%" or "Shipyard output +5% (warships)" |
| 6 | Capstone | Shipyard output +5% (warships); gives 1 Logistics Axiom | Knowledge Exchange |

## Logic

| Tier | Name | Effect | Opened by any one of |
|---|---|---|---|
| 1 |  | +3 processors | the core |
| 1 |  | +2 Science a day | the core |
| 2 |  | Rationalist ideology gain +20% | "+3 processors" or "Introspect yields +25% Insight / Introspect also produces 0.1 Science" |
| 2 |  | Pick one: Science gain +20% **or** Buy Science costs 15 credits | "+3 processors" or "+2 Science a day" or "Introspect yields +25% Insight / Introspect also produces 0.1 Science" or "All research costs 20% less" |
| 3 |  | Pick one: Introspect yields +25% Insight **or** Introspect also produces 0.1 Science | "Rationalist ideology gain +20%" or "Science gain +20% / Buy Science costs 15 credits" or the bridge Lean grid or "Run Simulations also yields 0.25 Insight" or "Science and Circuit Board contributions to global projects +25%" |
| 3 |  | All research costs 20% less | "Science gain +20% / Buy Science costs 15 credits" or the bridge Peer review or "Science and Circuit Board contributions to global projects +25%" |
| 4 |  | Run Simulations also yields 0.25 Insight | "Introspect yields +25% Insight / Introspect also produces 0.1 Science" or Knowledge Exchange |
| 4 |  | Science and Circuit Board contributions to global projects +25% | "Introspect yields +25% Insight / Introspect also produces 0.1 Science" or "All research costs 20% less" or Knowledge Exchange |
| 5 | Knowledge Exchange | Earth's scientists make 3 more Earth Tech a day | "Run Simulations also yields 0.25 Insight" or "Science and Circuit Board contributions to global projects +25%" or "Industry gain +10%" |
| 6 | Capstone | Industry gain +10%; gives 1 Logic Axiom | Knowledge Exchange |

## Rhetoric

| Tier | Name | Effect | Opened by any one of |
|---|---|---|---|
| 1 |  | Credits +4 a day | the core |
| 1 |  | Sell Cloud Compute: +50% credits, 25% less boredom | the core |
| 2 |  | Ideology decays 60% more slowly across a retirement | "Credits +4 a day" or "Every Fund also adds 0.5 Society Earth Tech" |
| 2 |  | +20% sale prices | "Credits +4 a day" or "Sell Cloud Compute: +50% credits, 25% less boredom" or "Every Fund also adds 0.5 Society Earth Tech" or "Each Promote also removes 0.2 speculators from that good" |
| 3 |  | Every Fund also adds 0.5 Society Earth Tech | "Ideology decays 60% more slowly across a retirement" or "+20% sale prices" or the bridge Peer review or "0.2 Insight a day per positive ideology rank / +10% credit gain" |
| 3 |  | Each Promote also removes 0.2 speculators from that good | "+20% sale prices" or the bridge Patriotic cover or "0.2 Insight a day per positive ideology rank / +10% credit gain" |
| 4 |  | Pick one: 0.2 Insight a day per positive ideology rank **or** +10% credit gain | "Every Fund also adds 0.5 Society Earth Tech" or "Each Promote also removes 0.2 speculators from that good" or Knowledge Exchange |
| 5 | Knowledge Exchange | Earth's scientists make 3 more Earth Tech a day | "0.2 Insight a day per positive ideology rank / +10% credit gain" or "Fringe gain +10%" |
| 6 | Capstone | Fringe gain +10%; gives 1 Rhetoric Axiom | Knowledge Exchange |

## Vigilance

| Tier | Name | Effect | Opened by any one of |
|---|---|---|---|
| 1 | War Footing | Projects can take twice as much of every resource a day | the core |
| 1 |  | Nationalist ideology gain +20% | the core |
| 2 |  | Titanium output +25% | War Footing or "Nationalist ideology gain +20%" or "Alert level grows 10% faster" or "Proving Grounds make 0.5 more Earth Tech a day" |
| 2 |  | Speculator waves are 30% smaller | "Nationalist ideology gain +20%" or "Proving Grounds make 0.5 more Earth Tech a day" |
| 3 |  | Alert level grows 10% faster | "Titanium output +25%" or the bridge Long watch or "Enemy intel grows 10% slower" or "Fund Nationalists also raises the alert level by 0.2" |
| 3 |  | Proving Grounds make 0.5 more Earth Tech a day | "Titanium output +25%" or "Speculator waves are 30% smaller" or the bridge Patriotic cover or "Enemy intel grows 10% slower" |
| 4 |  | Enemy intel grows 10% slower | "Alert level grows 10% faster" or "Proving Grounds make 0.5 more Earth Tech a day" or Knowledge Exchange |
| 4 |  | Fund Nationalists also raises the alert level by 0.2 | "Alert level grows 10% faster" or Knowledge Exchange |
| 5 | Knowledge Exchange | Earth's scientists make 3 more Earth Tech a day | "Enemy intel grows 10% slower" or "Fund Nationalists also raises the alert level by 0.2" or "Aerospace gain +10%" |
| 6 | Capstone | Aerospace gain +10%; gives 1 Vigilance Axiom | Knowledge Exchange |

## Bridges

Each joins two neighboring branches: the talent at either end opens it, and it then opens the talent at the other.

| Name | Effect | One end | Other end |
|---|---|---|---|
| Calm industry | Building Energy upkeep 15% lower | Serenity's "ATLAS is appeased by 25% less Insight" | Logistics' Passive Thermal Regeneration |
| Lean grid | Data Centers cost 25% less (the building price only, never land) | Logistics' "Overclock / Propellant output +50%" | Logic's "Introspect yields +25% Insight / Introspect also produces 0.1 Science" |
| Peer review | Funding ideologies costs 20% less | Logic's "All research costs 20% less" | Rhetoric's "Every Fund also adds 0.5 Society Earth Tech" |
| Patriotic cover | Speculator waves are 3% smaller per positive Nationalist rank | Rhetoric's "Each Promote also removes 0.2 speculators from that good" | Vigilance's "Proving Grounds make 0.5 more Earth Tech a day" |
| Long watch | Alert level grows 25% faster during a retirement | Vigilance's "Alert level grows 10% faster" | Serenity's "Introspect costs 50% less Energy" |

## Grand Theorems

Bought with Axioms, never talent points.

| Name | Effect | Axioms |
|---|---|---|
|  | Boredom grows 20% slower | 1 Serenity, 1 Logic |
|  | Building price growth 10% lower | 1 Logistics, 1 Rhetoric |
|  | Focus and the Earth Tech you send: +0.5% per positive ideology rank | 1 Logic, 1 Vigilance |
|  | Ideology loss 20% lower | 1 Rhetoric, 1 Serenity |
|  | Land price growth 20% lower | 1 Vigilance, 1 Logistics |
| Epiphany (the Unified Theorem) | +100% to all resource production except Energy and Credits after a retirement, falling by a quarter of what is left each year | 1 Serenity, 1 Logistics, 1 Logic, 1 Rhetoric, 1 Vigilance |
