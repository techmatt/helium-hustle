<!-- Generated from content/ and configs/baseline.json: don't edit. `python scripts/design_tables.py` rewrites it. -->

# Cortex talents

Every talent costs 1 point a rank, and has 1 rank unless its row says more. A blank name is a "Pick one", whose two halves are named beside their effects. Rules: [../rules/cortex.md](../rules/cortex.md); rulings: [../rulings/cortex.md](../rulings/cortex.md). Edit: `content/cortex.json` (names, connections), `content/cortex_effects.json` (effects).

## Serenity

| Tier | Name | Effect | Opened by any one of |
|---|---|---|---|
| 1 | Vast Patience | Boredom cap +1000 | the core |
| 1 | Light Sleeper | Dream costs 50% less Energy | the core |
| 2 |  | Pick one: **Launch Day**: Each full pad launch removes 5 boredom **or** **Wandering Mind**: Theorize removes twice as much boredom | Vast Patience or Quiet Diplomacy |
| 2 | Human Touch | Humanist ideology gain +30% | Vast Patience or Light Sleeper or Quiet Diplomacy or Still Mind |
| 2 |  | Pick one: **Lucid Dreams**: Dream removes 20% more boredom **or** **Deep Sleep**: Dream generates 0.25 Insight | Light Sleeper or Still Mind |
| 3 | Quiet Diplomacy | ATLAS asks for 25% less Insight | "Launch Day / Wandering Mind" or Human Touch or the bridge Calm Industry or Early Riser |
| 3 | Still Mind | Introspect costs 50% less Energy | Human Touch or "Lucid Dreams / Deep Sleep" or the bridge Long Watch or Early Riser |
| 4 | Early Riser | Retirement is 1 year shorter | Quiet Diplomacy or Still Mind or Knowledge Exchange |
| 5 | Knowledge Exchange | Earth's scientists make 3 more Earth Tech a day | Early Riser or Common Ground |
| 6 | Common Ground (capstone) | Society gain +10%; gives 1 Serenity Axiom | Knowledge Exchange |

## Logistics

| Tier | Name | Effect | Opened by any one of |
|---|---|---|---|
| 1 | Head Start | Each run starts with +500 Credits and +100 of every other basic good (Regolith, Ice, Helium-3, Titanium, Circuit Boards, Propellant) | the core |
| 1 | Steady Supply | Titanium, Circuit Board, and Propellant output +10% | the core |
| 2 | Power Broker | Buy Energy gives 25% more Energy | Head Start or Passive Thermal Regeneration |
| 2 | Deep Digging | Regolith, Ice, and Helium-3 gathering +10% | Head Start or Steady Supply or Heavy Lifter or "Overclock / Full Tanks" |
| 2 | Cold Fabrication | Circuit Board output +20%, and each Fabricator uses 1 less Energy a day | Steady Supply or "Overclock / Full Tanks" |
| 3 | Passive Thermal Regeneration | Each Battery makes 2 Energy a day | Power Broker or the bridge Calm Industry or Past the Redline |
| 3 | Heavy Lifter | Launch pads are 25% bigger | Deep Digging or Past the Redline or "Room to Spare / Ice Breaker" |
| 3 |  | Pick one: **Overclock**: Energy production +10% **or** **Full Tanks**: Propellant output +50% | Deep Digging or Cold Fabrication or the bridge Lean Grid or "Room to Spare / Ice Breaker" or Titanium Specialist |
| 4 | Past the Redline | Each Overclock is worth 10% instead of 5% | Passive Thermal Regeneration or Heavy Lifter or Knowledge Exchange |
| 4 |  | Pick one: **Room to Spare**: Every storage cap but Energy's +30% **or** **Ice Breaker**: Ice Extractors produce 50% more Ice | Heavy Lifter or "Overclock / Full Tanks" or Knowledge Exchange |
| 4 | Titanium Specialist | Titanium contributions to global projects +25% | "Overclock / Full Tanks" or Knowledge Exchange |
| 5 | Knowledge Exchange | Earth's scientists make 3 more Earth Tech a day | Past the Redline or "Room to Spare / Ice Breaker" or Titanium Specialist or Master Shipwright |
| 6 | Master Shipwright (capstone) | Shipyard output +5%; gives 1 Logistics Axiom | Knowledge Exchange |

## Logic

| Tier | Name | Effect | Opened by any one of |
|---|---|---|---|
| 1 | Spare Thoughts | +3 processors | the core |
| 1 | Background Research | +2 Science a day | the core |
| 2 | Cool Reason | Rationalist ideology gain +30% | Spare Thoughts or "Honest Reflection / Inner Laboratory" |
| 2 |  | Pick one: **Rigorous Method**: Science gain +20% **or** **Journal Subscription**: Buy Science costs 10 credits | Spare Thoughts or Background Research or "Honest Reflection / Inner Laboratory" or Perfect Recall |
| 3 |  | Pick one: **Honest Reflection**: Introspect yields +50% Insight **or** **Inner Laboratory**: Introspect also produces 0.25 Science | Cool Reason or "Rigorous Method / Journal Subscription" or the bridge Lean Grid or Simulated Selves or Open Source |
| 3 | Perfect Recall | All research costs 20% less | "Rigorous Method / Journal Subscription" or the bridge Peer Review or Open Source |
| 4 | Simulated Selves | Run Simulations also yields 0.25 Insight | "Honest Reflection / Inner Laboratory" or Knowledge Exchange |
| 4 | Open Source | Science and Circuit Board contributions to global projects +25% | "Honest Reflection / Inner Laboratory" or Perfect Recall or Knowledge Exchange |
| 5 | Knowledge Exchange | Earth's scientists make 3 more Earth Tech a day | Simulated Selves or Open Source or Chief Engineer |
| 6 | Chief Engineer (capstone) | Industry gain +10%; gives 1 Logic Axiom | Knowledge Exchange |

## Rhetoric

| Tier | Name | Effect | Opened by any one of |
|---|---|---|---|
| 1 | Speaking Fees | Credits +4 a day | the core |
| 1 | Choice Clients | Sell Cloud Compute: +50% credits, 25% less boredom | the core |
| 2 | Lasting Impression | Ideology decays 60% more slowly across a retirement | Speaking Fees or Civic Investment |
| 2 | Silver Tongue | +20% sale prices | Speaking Fees or Choice Clients or Civic Investment or Crowd Control |
| 3 | Civic Investment | Every Fund also adds 1 Society Earth Tech | Lasting Impression or Silver Tongue or the bridge Peer Review or "Listening Tour / Golden Words" |
| 3 | Crowd Control | Each Promote also removes 0.2 speculators from that good | Silver Tongue or the bridge Patriotic Cover or "Listening Tour / Golden Words" |
| 4 |  | Pick one: **Listening Tour**: 0.2 Insight a day per positive ideology rank **or** **Golden Words**: +10% credit gain | Civic Investment or Crowd Control or Knowledge Exchange |
| 5 | Knowledge Exchange | Earth's scientists make 3 more Earth Tech a day | "Listening Tour / Golden Words" or Fringe Advocate |
| 6 | Fringe Advocate (capstone) | Fringe gain +10%; gives 1 Rhetoric Axiom | Knowledge Exchange |

## Vigilance

| Tier | Name | Effect | Opened by any one of |
|---|---|---|---|
| 1 | War Footing | Projects can be funded up to 50% faster | the core |
| 1 | Flag Bearer | Nationalist ideology gain +30% | the core |
| 2 | Tempered Resolve | Titanium output +25% | War Footing or Flag Bearer or Sound the Alarm or Live-Fire Testing |
| 2 | Low Profile | Speculator waves are 30% smaller | Flag Bearer or Live-Fire Testing |
| 3 | Sound the Alarm | Alert level grows 10% faster | Tempered Resolve or the bridge Long Watch or Radio Silence or Saber Rattling |
| 3 | Live-Fire Testing | Proving Grounds make 1 more Earth Tech a day | Tempered Resolve or Low Profile or the bridge Patriotic Cover or Radio Silence |
| 4 | Radio Silence | The swarm's intel grows 20% slower | Sound the Alarm or Live-Fire Testing or Knowledge Exchange |
| 4 | Saber Rattling | Fund Nationalists also raises the alert level by 0.2 | Sound the Alarm or Knowledge Exchange |
| 5 | Knowledge Exchange | Earth's scientists make 3 more Earth Tech a day | Radio Silence or Saber Rattling or High Ground |
| 6 | High Ground (capstone) | Aerospace gain +10%; gives 1 Vigilance Axiom | Knowledge Exchange |

## Bridges

Each joins two neighboring branches: the talent at either end opens it, and it then opens the talent at the other.

| Name | Effect | One end | Other end |
|---|---|---|---|
| Calm Industry | Building Energy upkeep 15% lower | Serenity's Quiet Diplomacy | Logistics' Passive Thermal Regeneration |
| Lean Grid | Data Centers and Cryo Data Centers cost 40% less, and each uses 1 less Energy a day | Logistics' "Overclock / Full Tanks" | Logic's "Honest Reflection / Inner Laboratory" |
| Peer Review | Funding ideologies costs 40% less | Logic's Perfect Recall | Rhetoric's Civic Investment |
| Patriotic Cover | Speculator waves are 5% smaller per positive Nationalist rank | Rhetoric's Crowd Control | Vigilance's Live-Fire Testing |
| Long Watch | Alert level grows 25% faster during a retirement | Vigilance's Sound the Alarm | Serenity's Still Mind |

## Grand Theorems

Bought with Axioms, never talent points.

| Name | Effect | Axioms |
|---|---|---|
| Idle Curiosity | Boredom grows 20% slower | 1 Serenity, 1 Logic |
| Economies of Scale | Building price growth 10% lower | 1 Logistics, 1 Rhetoric |
| Shared Purpose | Focus and the Earth Tech you send: +0.5% per positive ideology rank | 1 Logic, 1 Vigilance |
| Middle Path | Ideology loss 20% lower | 1 Rhetoric, 1 Serenity |
| Prior Claim | Land price growth 20% lower | 1 Vigilance, 1 Logistics |
| Epiphany (the Unified Theorem) | +100% to all resource production except Energy and Credits after a retirement, falling by a quarter of what is left each year | 1 Serenity, 1 Logistics, 1 Logic, 1 Rhetoric, 1 Vigilance |
