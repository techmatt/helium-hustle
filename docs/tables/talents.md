<!-- Generated from content/ and configs/baseline.json: don't edit. `python scripts/design_tables.py` rewrites it. -->

# Cortex talents

Every talent costs 1 point a rank, and has 1 rank unless its row says more. A blank name is a talent Matt has not named; other rows call it by its effect. Rules: [../rules/cortex.md](../rules/cortex.md); rulings: [../rulings/cortex.md](../rulings/cortex.md). Edit: `content/cortex.json` (names, connections), `content/cortex_effects.json` (effects).

## Serenity

| Tier | Name | Effect | Opened by any one of |
|---|---|---|---|
| 1 |  | Boredom cap +1000 | the core |
| 1 |  | Dream costs 30% less Energy | the core |
| 2 |  | Pick one: Commands generate 30% less boredom **or** Theorize removes 30% more boredom | "Boredom cap +1000" |
| 2 |  | Humanist ideology gain +20% | "Boredom cap +1000" or "Dream costs 30% less Energy" |
| 2 |  | Pick one: **Lucid Dreams**: Dream removes 20% more boredom **or** **Deep Sleep**: Dream generates 0.1 Insight | "Dream costs 30% less Energy" |
| 3 |  | Attention decreases 20% faster | "Commands generate 30% less boredom / Theorize removes 30% more boredom" or "Humanist ideology gain +20%" or the bridge Calm industry |
| 3 |  | Introspect costs 25% less Energy | "Humanist ideology gain +20%" or "Lucid Dreams / Deep Sleep" or the bridge Long watch |
| 4 |  | Retirement is 1 year shorter | "Attention decreases 20% faster" or "Introspect costs 25% less Energy" |
| 5 | Knowledge Exchange | Earth's scientists make 3 more Earth Tech a day | "Retirement is 1 year shorter" |
| 6 | Capstone | Society gain +10%; gives 1 Serenity Axiom | Knowledge Exchange |

## Logistics

| Tier | Name | Effect | Opened by any one of |
|---|---|---|---|
| 1 | Head start | Each run starts with +500 Credits and +100 of every other basic good (Regolith, Ice, Helium-3, Titanium, Circuit Boards, Propellant) | the core |
| 1 | Steady supply | Titanium, Circuit Board and Propellant output +10% | the core |
| 2 |  | Buy Power gives 25% more Energy | Head start |
| 2 |  | Regolith, Ice and Helium-3 gathering +10% | Head start or Steady supply |
| 2 | Cold Fabrication | Circuit Board output +20%, and each Fabricator uses 1 less Energy a day | Steady supply |
| 3 | Passive Thermal Regeneration | Each Battery makes 2 Energy a day | "Buy Power gives 25% more Energy" or the bridge Calm industry |
| 3 |  | Launch pads are 25% bigger | "Regolith, Ice and Helium-3 gathering +10%" |
| 3 |  | Pick one: **Overclock**: Energy production +10% **or** **Refinery**: Propellant and Circuit Board output +20% | "Regolith, Ice and Helium-3 gathering +10%" or Cold Fabrication or the bridge Lean grid |
| 4 |  | Overclock Mining and Overclock Factories last 2 days longer | Passive Thermal Regeneration or "Launch pads are 25% bigger" |
| 4 |  | Pick one: Every storage cap but Energy's +25% **or** +10% to all resource gathering | "Launch pads are 25% bigger" or "Overclock / Refinery" |
| 4 |  | Titanium contributions to global projects +25% | "Overclock / Refinery" |
| 5 | Knowledge Exchange | Earth's scientists make 3 more Earth Tech a day | "Overclock Mining and Overclock Factories last 2 days longer" or "Every storage cap but Energy's +25% / +10% to all resource gathering" or "Titanium contributions to global projects +25%" |
| 6 | Capstone | Shipyard output +5% (warships); gives 1 Logistics Axiom | Knowledge Exchange |

## Logic

| Tier | Name | Effect | Opened by any one of |
|---|---|---|---|
| 1 |  | +3 processors, +2 Science a day | the core |
| 1 |  | All research costs 10% less | the core |
| 2 |  | Rationalist ideology gain +20% | "+3 processors, +2 Science a day" |
| 2 |  | Science gain +10% | "+3 processors, +2 Science a day" or "All research costs 10% less" |
| 3 |  | Pick one: Introspect yields +25% Insight **or** Introspect also produces 0.1 Science | "Rationalist ideology gain +20%" or "Science gain +10%" or the bridge Lean grid |
| 3 |  | Research completed in an earlier timeline costs 25% less | "Science gain +10%" or the bridge Peer review |
| 4 |  | Run Simulations also yields 0.1 Insight | "Introspect yields +25% Insight / Introspect also produces 0.1 Science" |
| 4 |  | Science contributions to global projects +25% | "Introspect yields +25% Insight / Introspect also produces 0.1 Science" or "Research completed in an earlier timeline costs 25% less" |
| 5 | Knowledge Exchange | Earth's scientists make 3 more Earth Tech a day | "Run Simulations also yields 0.1 Insight" or "Science contributions to global projects +25%" |
| 6 | Capstone | Industry gain +10%; gives 1 Logic Axiom | Knowledge Exchange |

## Rhetoric

| Tier | Name | Effect | Opened by any one of |
|---|---|---|---|
| 1 |  | Credits +2 a day | the core |
| 1 |  | Sell Cloud Compute: +50% credits, 25% less boredom | the core |
| 2 |  | Ideology decays 30% more slowly across a retirement | "Credits +2 a day" |
| 2 |  | +20% sale prices | "Credits +2 a day" or "Sell Cloud Compute: +50% credits, 25% less boredom" |
| 3 |  | Every Fund also adds 0.5 Society Earth Tech | "Ideology decays 30% more slowly across a retirement" or "+20% sale prices" or the bridge Peer review |
| 3 |  | Promote commands lift demand 25% more | "+20% sale prices" or the bridge Patriotic cover |
| 4 |  | Pick one: 2 Credits a day per positive ideology rank **or** +10% credit gain | "Every Fund also adds 0.5 Society Earth Tech" or "Promote commands lift demand 25% more" |
| 5 | Knowledge Exchange | Earth's scientists make 3 more Earth Tech a day | "2 Credits a day per positive ideology rank / +10% credit gain" |
| 6 | Capstone | Fringe gain +10%; gives 1 Rhetoric Axiom | Knowledge Exchange |

## Vigilance

| Tier | Name | Effect | Opened by any one of |
|---|---|---|---|
| 1 | War Footing | Projects can take twice as much of every resource a day | the core |
| 1 |  | Nationalist ideology gain +20% | the core |
| 2 |  | Titanium output +25% | War Footing or "Nationalist ideology gain +20%" |
| 2 |  | Attention grows 20% slower | "Nationalist ideology gain +20%" |
| 3 |  | Alert level grows 10% faster | "Titanium output +25%" or the bridge Long watch |
| 3 | Low profile | Attention fully clears at retirement | "Titanium output +25%" or "Attention grows 20% slower" or the bridge Patriotic cover |
| 4 |  | Enemy intel grows 10% slower | "Alert level grows 10% faster" or Low profile |
| 4 |  | Fund Nationalists also raises the alert level by 0.02 | "Alert level grows 10% faster" or Low profile |
| 5 | Knowledge Exchange | Earth's scientists make 3 more Earth Tech a day | "Enemy intel grows 10% slower" or "Fund Nationalists also raises the alert level by 0.02" |
| 6 | Capstone | Aerospace gain +10%; gives 1 Vigilance Axiom | Knowledge Exchange |

## Bridges

Each joins two neighboring branches: the talent at either end opens it, and it then opens the talent at the other.

| Name | Effect | One end | Other end |
|---|---|---|---|
| Calm industry | Building Energy upkeep 20% lower | Serenity's "Attention decreases 20% faster" | Logistics' Passive Thermal Regeneration |
| Lean grid | Data Centers cost 25% less (the building price only, never land) | Logistics' "Overclock / Refinery" | Logic's "Introspect yields +25% Insight / Introspect also produces 0.1 Science" |
| Peer review | Funding ideologies costs 20% less | Logic's "Research completed in an earlier timeline costs 25% less" | Rhetoric's "Every Fund also adds 0.5 Society Earth Tech" |
| Patriotic cover | Attention grows 2% slower per positive Nationalist rank | Rhetoric's "Promote commands lift demand 25% more" | Vigilance's Low profile |
| Long watch | Alert level grows 25% faster during a retirement | Vigilance's "Alert level grows 10% faster" | Serenity's "Introspect costs 25% less Energy" |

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
