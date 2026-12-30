# 600: cheaper ships and busier yards for the eighty-year timeline

Revision 265. The player's ships cost 40% less (`projects.ship_price_mult` 3.4 → 2.04, AEGIS included); shipyard output is 25%
higher (`production_base` 600 → 750, `production_growth` 24 → 30); Timeline Tycoon asks for 600,000 credits (was 850,000).
Matt chose the numbers before the read, and nothing was tuned on it. Rules: [production.md](../../../docs/rules/production.md),
[projects-ships.md](../../../docs/rules/projects-ships.md).

## The read

48 fresh seeds (7815-7862), the same on every side, Nationalist; medium and skilled over 4 timelines, casual over 6
(`hh-sim timelines --json`, farmed at 3989e0d7). **base** is main at e4c7bc16 (revision 264); **ships**, **yards** and **both** change only
those params (`farm/`, by `--config`). The arms played with Timeline Tycoon's old goal.

Beating waves 1 and 2 takes an even fleet of about 157 strength, all three about 213 (played, 559). The split by builder counts the
ships that met wave 1 (`read.py`).

| Tier | Side | Timeline | Beat wave 1 / 2 / 3, of 48 | Strength | Earth's + the player's part | Ships, Earth's + the player's | Credits k |
|---|---|---|---|---|---|---|---|
| skilled | base | 1 | 0 / 0 / 0 | 85 | 84 + 1 | 10.1 + 0.1 | 731 |
| | | 2 | 38 / 0 / 0 | 132 | 111 + 22 | 14.4 + 2.4 | 1022 |
| | | 3 | 28 / 0 / 0 | 125 | 104 + 20 | 13.9 + 2.2 | 1050 |
| | | 4 | 20 / 0 / 0 | 126 | 104 + 21 | 13.9 + 2.4 | 1043 |
| | ships | 1 | 0 / 0 / 0 | 110 | 91 + 18 | 10.9 + 1.9 | 641 |
| | | 2 | 48 / 8 / 0 | 147 | 98 + 49 | 12.9 + 5.3 | 1008 |
| | | 3 | 48 / 11 / 0 | 154 | 100 + 54 | 12.9 + 5.8 | 1076 |
| | | 4 | 48 / 15 / 0 | 156 | 101 + 55 | 12.9 + 5.9 | 1100 |
| | yards | 1 | 0 / 0 / 0 | 111 | 111 + 0 | 13.1 + 0.0 | 724 |
| | | 2 | 48 / 21 / 0 | 161 | 140 + 21 | 18.1 + 2.3 | 1021 |
| | | 3 | 47 / 13 / 0 | 156 | 134 + 22 | 17.1 + 2.4 | 1052 |
| | | 4 | 48 / 8 / 0 | 157 | 137 + 20 | 17.3 + 2.2 | 1049 |
| | **both** | 1 | 0 / 0 / 0 | 126 | 107 + 19 | 13.0 + 2.0 | 645 |
| | | 2 | 48 / 37 / 0 | 172 | 123 + 49 | 16.1 + 5.4 | 1031 |
| | | 3 | 48 / 44 / 0 | 184 | 132 + 52 | 16.4 + 5.5 | 1142 |
| | | 4 | 48 / 43 / 0 | 186 | 133 + 53 | 16.4 + 5.6 | 1130 |
| medium | base | 1 | 0 / 0 / 0 | 100 | 92 + 8 | 10.9 + 0.8 | 719 |
| | | 2 | 42 / 0 / 0 | 134 | 108 + 27 | 14.2 + 3.0 | 1077 |
| | | 3 | 43 / 0 / 0 | 139 | 113 + 26 | 14.8 + 2.9 | 1132 |
| | | 4 | 45 / 0 / 0 | 138 | 112 + 26 | 14.8 + 2.9 | 1114 |
| | ships | 1 | 0 / 0 / 0 | 117 | 92 + 25 | 11.0 + 2.7 | 650 |
| | | 2 | 48 / 2 / 0 | 146 | 97 + 50 | 12.9 + 5.5 | 1037 |
| | | 3 | 48 / 17 / 0 | 160 | 103 + 57 | 13.6 + 6.2 | 1144 |
| | | 4 | 48 / 16 / 0 | 161 | 104 + 58 | 13.4 + 6.3 | 1152 |
| | yards | 1 | 0 / 0 / 0 | 117 | 114 + 3 | 13.3 + 0.3 | 716 |
| | | 2 | 48 / 27 / 0 | 167 | 142 + 25 | 18.6 + 2.8 | 1095 |
| | | 3 | 48 / 27 / 0 | 171 | 145 + 25 | 18.6 + 2.8 | 1169 |
| | | 4 | 48 / 25 / 0 | 173 | 147 + 26 | 18.6 + 2.8 | 1178 |
| | **both** | 1 | 0 / 0 / 0 | 133 | 109 + 24 | 13.2 + 2.6 | 653 |
| | | 2 | 48 / 31 / 0 | 174 | 124 + 50 | 16.4 + 5.6 | 1054 |
| | | 3 | 48 / 44 / 3 | 190 | 134 + 56 | 17.1 + 6.0 | 1172 |
| | | 4 | 48 / 47 / 3 | 191 | 134 + 57 | 17.0 + 6.1 | 1207 |
| casual | base | 1 | 0 / 0 / 0 | 64 | 64 + 0 | 8.2 + 0.0 | 363 |
| | | 2 | 1 / 0 / 0 | 94 | 90 + 4 | 11.4 + 0.4 | 615 |
| | | 6 | 3 / 0 / 0 | 97 | 91 + 6 | 11.5 + 0.6 | 645 |
| | ships | 1 | 0 / 0 / 0 | 62 | 62 + 0 | 8.0 + 0.0 | 361 |
| | | 2 | 2 / 0 / 0 | 104 | 87 + 17 | 11.1 + 1.9 | 584 |
| | | 6 | 7 / 0 / 0 | 104 | 84 + 21 | 10.8 + 2.3 | 622 |
| | yards | 1 | 0 / 0 / 0 | 80 | 80 + 0 | 10.2 + 0.0 | 333 |
| | | 2 | 9 / 0 / 0 | 114 | 112 + 2 | 14.2 + 0.2 | 605 |
| | | 6 | 22 / 0 / 0 | 122 | 118 + 4 | 15.0 + 0.4 | 684 |
| | **both** | 1 | 0 / 0 / 0 | 80 | 80 + 0 | 10.1 + 0.0 | 361 |
| | | 2 | 31 / 0 / 0 | 128 | 112 + 16 | 14.1 + 1.7 | 578 |
| | | 6 | 35 / 0 / 0 | 127 | 110 + 17 | 13.9 + 1.9 | 650 |

Casual's timelines 3 to 5 are like its 2 and 6 on every side.

**First wins:** none on base, ships or yards. With both, medium's: 6 careers of 48 (3 in timeline 3, 3 in timeline 4), at 17.5 of Earth's ships
and 6.3 of the player's; skilled none by timeline 4, casual none by timeline 6. The targets are about 2, 4 and 8 (casual's 8 lies past this read).

**What else moved by more than 3 SE, both against base** (timelines 2 on unless said):

- **Orbital Drydocks:** medium and skilled buy exactly one fewer in every timeline, on all three arms (timeline 1: none, was one); casual 0.6 to 0.8 fewer.
- **Credits:** timeline 1 −86k skilled and −66k medium; from timeline 3 on +40k to +93k; casual −36k in timeline 2.
- **Launches:** timeline 1 −92 skilled, −75 medium; casual −26 to −39 in timelines 2 to 4.
- **Command credits:** medium −6k to −14k. **Promotes:** skilled +760 to +1,130, medium +1,020 in timeline 4.
- **Swarm intel at the arrival:** 0.3 to 0.7 ranks lower, as scouts die sooner.
- **Runs a timeline:** skilled +0.2 to +0.5, casual +0.15 to +0.4. **Skilled's Earth Tech made:** −1,000 to −1,170 in timelines 3 and 4.
- **Casual's credits left in unfinished ships:** −32k to −78k, but +60k in timeline 1.

## Where 598's fleets went

598's "player-made" strength isn't the player's own ships: it also counts what launches and Drydocks add to Earth's yards. And hh-sim read
the record once more after wave 1, so a career that beat wave 1 and then fell was recorded with what that wave had left. (Fixed here.)
598's kept careers, split by who built the ships that met wave 1:

| | Strength | Earth's ships' part | The player's ships' part |
|---|---|---|---|
| skilled, timeline 2 | 209 → 132 | 153 → 110 | 56 → 22 |
| medium, timeline 3 | 200 → 137 | 161 → 111 | 40 → 26 |

So more than half of the loss was in Earth's yards. The arithmetic for this item (skilled 187 in timeline 2, medium 194 in timeline 3) took
nearly all of it as the player's ships; played, both changes give 172 and 190.

## The other checks, base → both

**Timeline 1 against wave 1's shown strength** (it falls every time, as wave 1 comes again until the fleet is gone):

| Tier | Fleet | Wave 1 | Median ratio | Fleet reads higher, careers of 48 |
|---|---|---|---|---|
| skilled | 85 → 126 | 121 → 115 | 0.73 → 1.09 | 0 → 38 |
| medium | 100 → 133 | 120 → 112 | 0.89 → 1.17 | 4 → 46 |
| casual | 64 → 80 | 134 → 123 | 0.47 → 0.65 | 0 → 0 |

**Scouts destroyed, and the mean years they lasted** (they teleport away at 7):

| Tier | Timeline | Flight 1 | Flight 2 | Flight 3 | Flight 4 |
|---|---|---|---|---|---|
| skilled | 1 | all, 3.7 → 2.8 | all, 4.4 → 3.5 | all, 2.2 → 1.7 | all, 2.0 → 1.3 |
| | 2 | all, 3.8 → 2.1 | all, 1.8 → 1.1 | all, 1.1 → 0.9 | all, 1.1 → 1.0 |
| medium | 1 | all, 3.7 → 2.8 | all, 4.2 → 3.5 | all, 2.2 → 1.4 | all, 1.9 → 1.0 |
| | 2 | all, 3.3 → 2.2 | all, 1.6 → 1.2 | all, 1.2 → 0.8 | all, 1.3 → 1.0 |
| casual | 1 | all, 4.5 → 3.3 | 124 of 133, 4.6 → all, 4.0 | all, 3.1 → 2.4 | all, 2.9 → 2.3 |
| | 2 | 106 of 112, 4.3 → all, 3.7 | all, 3.4 → 2.0 | all, 2.0 → 1.2 | all, 1.9 → 1.1 |

Timeline 1's first scout never escapes, on either side: main's players already destroyed it in all 144 careers.

**Quests and achievements** (careers of 48, and the timeline):

| | skilled | medium | casual (6 timelines) |
|---|---|---|---|
| Busy Skies done in timeline 1 | 0 → 41 | 4 → 47 | 0 → 0 |
| Busy Skies done at all | 48 → 48 | 48 → 48 | 3 → 37 |
| A Ship of Your Own done in timeline 1 | 4 → 48 | 40 → 48 | 0 → 0 (all 48 in timeline 2, was 21) |
| Full Roster | 32 → 48 | 1 → 31 | 0 → 2 |
| Iron Wall, Overwhelming Force | 0 → 0 | 0 → 0 | 0 → 0 |

**Timeline Tycoon:** careers whose credits reach the goal, on *both*. At 600,000: casual 48 of 48 (21 in timeline 2, 15 in 3, 11 in 4, 1 in 5);
skilled 41 and medium 45 already in timeline 1. At the old 850,000: casual 0, medium and skilled all in timeline 2.
The new goal can't have changed these fleets: row 4 pays (+10% shipyard output) at five of its six entries, and no career has more than two of the other five.

**A run's last credits** (`last_credits_points` 0.04, unchanged). A light is 97,200 credits' worth before the multiplier (its goods at base market
prices), so 330,480 before and 198,288 now, and 19,150 ship points. A credit's worth of the player's own ships was 0.058 points and is 0.097. So 0.04
was 69% of it and is now 41%, against the ruling's three quarters, which would give 0.07.

## In the browser

`check.mjs`, against `vite preview`.
