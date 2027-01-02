<!-- Generated from content/ and configs/baseline.json: don't edit. `python scripts/design_tables.py` rewrites it. -->

# Ideology ranks and milestones

Every per-rank effect is linear in the rank; a passive line does nothing at a negative rank. An output is what is made of the resource, never what is bought. Rules: [../rules/ideology.md](../rules/ideology.md); rulings: [../rulings/ideology.md](../rulings/ideology.md). Edit: `configs/baseline.json` (`ideology`), the `ideology` field in `content/resources.json` (outputs), `content/buildings.json` and `content/commands.json` (boredom tools), and `content/projects.json`.

## Nationalist

- **Outputs:** Titanium and Propellant, +3% a rank above 0, −1.5% a rank below.
- **Boredom tool:** Recreation Dome: boredom cap +100, boredom −0.2 a day a copy. +10% a rank above 0, −5% a rank below, never under 20% of that.
- **Passive:** the alert level rises 0.3653 more a day per positive rank.

| Rank | Kind | Milestone |
|---|---|---|
| 5 | project | Power Export Treaty (20,000 Credits, 300 Science, 500 Titanium, 8,000 Energy; funding it needs rank 2): Energy past its cap sells for 0.25 credits each, before projects get any. |
| 10 | passive | Shipyards: Shipyard output +20%, while the rank is at least 10 |
| 15 |  | Requires Act 3 |
| 20 |  | Requires Act 4 |

## Humanist

- **Outputs:** Helium-3 and Insight, +3% a rank above 0, −1.5% a rank below.
- **Boredom tool:** Dream: relieves 1 boredom each time it runs; costs 5 Energy, 0.25 Helium-3. +5% a rank above 0, −2.5% a rank below, never under 20% of that.
- **Passive:** the next land purchase costs 4% less per positive rank (at most 80% less).

| Rank | Kind | Milestone |
|---|---|---|
| 5 | project | AI Consciousness Act (15,000 Credits, 500 Circuit Boards, 1,000 Helium-3; funding it needs rank 2): Introspect makes 25% more Insight. Introspect relieves 0.1 boredom. Introspect costs 0.2 more Circuit Boards. |
| 10 | passive | Dream Helium-3 cost −50%, while the rank is at least 10 |
| 15 | project | Mind-Machine Interface (50,000 Credits, 1,500 Circuit Boards; funding it needs rank 7): Every command costs 20% less energy. Once a timeline, you get 1 core for Chorus Tech. |
| 20 |  | Requires Act 4 |

## Rationalist

- **Outputs:** Circuit Boards and Science, +3% a rank above 0, −1.5% a rank below.
- **Boredom tool:** Theorize: makes 0.5 Science each time it runs; costs 2 Energy. +10% a rank above 0, −5% a rank below, never under 20% of that. It also relieves 0.2 boredom, the same at every rank.
- **Passive:** Earth's scientists make 0.5 more Earth Tech a day per positive rank.

| Rank | Kind | Milestone |
|---|---|---|
| 5 | project | Universal Research Archive (30,000 Credits, 2,000 Science, 2,000 Ice; funding it needs rank 2): Research you bought earlier this timeline costs 50% less. +2 Science/day. |
| 10 | passive | Earth Tech: Every gain +20%, while the rank is at least 10 |
| 15 | project | Grand Synthesis (50,000 Credits, 1,500 Science; funding it needs rank 7): Every open Earth Tech track gets 40,000 Earth Tech, once. Once a timeline, you get 1 core for Chorus Tech. |
| 20 |  | Requires Act 4 |

## The score each rank starts at

The same below zero.

| Rank | 1 | 2 | 3 | 4 | 5 | 6 | 7 | 8 | 9 | 10 | 15 | 20 |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| Score | 39 | 96 | 180 | 310 | 510 | 800 | 1,200 | 1,900 | 2,900 | 4,400 | 34,000 | 260,000 |
