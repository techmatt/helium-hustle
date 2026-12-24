# 488: hidden mechanics audit

What changes a number the player gets, pays or is allowed, and the game never tells them (Dec 24,
rules revision 198). Report only: nothing here was changed.

**How it was read.** Five readers took every page of `docs/rules/` against the engine, the content
and the web UI's source; five others tried to refute each finding. Then the built game was opened at
two checkpoints (Act 2's start, and timeline 4's start) and its panels and hovers were read.
"Built game" marks what was seen there; everything else rests on code reading. How often a case
comes up in play was not measured.

## Findings, most important to a player first

| # | What it does | How large in ordinary play | What the game shows now | Who and why | Recommend |
|---|---|---|---|---|---|
| 1 | Launches pay ×3.5 from Act 2 (`act2_pay_mult`) | A full 100 He-3 pad at 50% demand: 500 credits in Act 1, 1,750 in Act 2 | The total only, "Would pay N credits now". The factor is not on the pad, nor in Stats' Active modifiers. Built game | 310 (Matt's aim that launches be Act 2's main income; ×3.5 in Act 1 broke its pacing). No reason for hiding it | Show it in a pay breakdown |
| 2 | Every credit command, and the Power Export Treaty and Proving Grounds, pays more than its number: × the credits record passed down and × credit bonuses (Fringe Dividends, Society Axiom, Electrochemistry, Rhetoric) | From timeline 2. At timeline 4's start: card +5, paid 7.5 a day. A 2.05M record with its waves gives ×1.67 | The card's number leaves it out. The Timeline view says "every new timeline gets ×1.49 credits"; Stats' modifiers list does not. Pads include it. Built game | 216, 248, 271, 324. No reason recorded | Show the paid number, factors on hover |
| 3 | Timeline 1's first arrival wave can't be won: it comes back 5 s after each clear until the fleet is gone | Every timeline 1; 0% at any strength | Before: a strength estimate, and help saying a clearly stronger fleet likely wins. After a loss: "about 90%" and "the odds left that chance", which is false | Matt, 299 (`docs/rulings/act2.md`, `docs/rulings/battle.md`). The rule is his; no reason for the false odds | Tell after the loss; before it, Matt's call |
| 4 | Launch pay = cargo × base price × demand × bonuses, and no screen splits it | Base prices: He-3 10, titanium 6, circuit boards 15, propellant 4 | Base prices are nowhere; an empty pad reads "Would pay 0". Built game | No reason recorded | Show prices, and the breakdown of row 1 |
| 5 | Boredom's growth steps up by phase, then every year | 0.1, 0.2, 0.5, 1, 3 a day from days 0, 200, 500, 1,000, 2,000; then ×1.25 a year | Stats: today's rate and "phase 1 of 5". Not when the next step comes, nor its size. Built game | Godot port and 129; 309 removed the popups. No reason recorded | Show the next step's day and size |
| 6 | New runs start with 10% of the career's best run credits; Act 1's end sets that best to 5,000, a timeline's end to 0 | 500 credits at Act 2's start | "Starting credits 500" with no rule or hover. Stats lists "Best run credits 5,000" beside "Longest run 0 days": a run nobody had. Built game | Matt, 288 and 358. No reason for hiding | Give the row a hover; relabel the 5,000 |
| 7 | Promote closes 1% of the gap to full demand, so it does less the higher demand is | +0.5 points at 50%, +0.1 at 90%; bonuses ×1.1 to ×1.3 | "Raise the demand level of Helium-3." No size. Built game | Matt, 483 and 485. No reason for hiding | Show today's gain on the card |
| 8 | Fund's real gain and loss differ from its text | Gain ×1.1 with an achievement; the other axes' loss as low as −0.28 with a rank 8 record | The card always says "+1" and "0.5". True figures only behind "Show score breakdown" on Ideologies. Built game | 429 | Show the real numbers on the card |
| 9 | Land's price: ×1.5 a step (×1.4 with a Theorem), ×0.85 Lunar Cartography, up to ×4 in ATLAS's Land rush | Every land buy | "+15 land for 200 credits"; the hover says only "Click to buy land". Building costs do have a breakdown. Built game | No reason recorded | Give it a cost breakdown |
| 10 | Quest 2.b says rank 5 on every axis "in any runs", but a timeline's end wipes the ranks it counts | Up to a timeline's worth of ideology work | 0 / 5 at timeline 4's start, while Ideologies shows "Career best rank: 5" for Nationalist. Built game | 095, 288. No reason recorded | Fix the text, or keep the ranks (Matt) |
| 11 | Each swarm intel rank adds a Lancer to every arrival wave (at most 4) | Wave 1's estimated strength is 100 at rank 0, 135 at rank 2 (121 without the extra ships), 181 at rank 4 (146 without) | Adversaries says ranks make ships "stronger". The extra ships show only after the battle | Matt, 232. No reason for hiding | Name it in the intel rank's text |
| 12 | Warships counter one another, and some pairs help or screen each other | ×0.5 to ×1.7 damage; pairs ×2 to ×3; a fleet moves at its slowest ship's speed | No numbers and no list of who beats whom before a battle | Matt, 235, 238, 337. No reason for hiding | Show strengths and weaknesses on ship cards |
| 13 | Ship types cost different ship points and differ in strength per point | 11,450 (Tender) to 148,050 (Dreadnought) ship points, AEGIS 750,000; strength 9 (Picket) to 114 (Dreadnought); the starting pair costs 15% over its worth; Lean Fleet's limit is 320,000 points | Build years only. No point cost, no strength, no progress toward the limit | 233, 236, 238, 319, 321. No reason recorded | Show cost and worth on ship cards |
| 14 | The Nationalist rank held at retirement keeps raising Earth's alert at full rate for all 8 years away, though the score fades | Rank 5: about 72% of the alert bar in one gap | Only that scores fade while you are away | Executor default, 226 | Tell it on Retirement, or fade both (Matt) |
| 15 | The timeline records' curves level off: Earth Tech Focus 25% × E/(E + 100K), credits 1 + C/(C + 1M), × the waves won | 178K Earth Tech gives 19.21%; 693K credits gives ×1.49 | The results and the wave bonus are shown, not that more adds ever less. Built game | Matt, 216 and 246. No reason for hiding | One hover line with the curve |
| 16 | Boredom resistance: the longest run cuts boredom growth, and boredom from commands too | 0 until about 1,670 days; 1.4% at 10 years, 6.7% at 30, 25% at most (100 years) | The amount, on Retirement, the run summary and Stats ("−1.6% Growth (longest run)"). Not where it starts or stops, nor that it covers commands. Built game | Matt, 371 and 372 | Keep it; add the start and cap to the hover |

## Minor

**Economy and launches**
- Each launch cuts its good's demand 15%, and demand drifts back 2% a day: neither size is told. A
  batch of 5 full pads averages 74% of the first one's pay.
- The Fusion Accord's ×1.5 is missing from the demand hover.
- The Broadcast Tower levels off at +10 points.
- Launch Pads fires in pad order, so the first pads get the best price.
- Selling a Launch Pad destroys its cargo; a refund past the storage cap is lost.
- In 1.2 and 1.3 the pads are Titanium-only (in effect, only propellant is blocked).
- A speculator wave under 5 doesn't land and nothing says so.
- Energy the Treaty sells reads "goes unused" or "Lost to cap", and its income is missing from the
  Credits rate. Projects take excess energy before it does (299's default).
- When something is scarce: programs before buildings, Program A first, buildings in content order,
  projects in file order rather than screen order; a project can read "Stalled" when it isn't.
- Buy Power costs 1% more per unit over 100 peak energy.
- A live Overclock is missing from the building cards it boosts (145's default).

**Programs and boredom**
- Command cards don't name what changed a cost or yield (only Dream does); a locked card says only
  "Locked".
- Processors lost come off the last programs, for good.
- `while` is checked after every line, and `until done` has exceptions no text states.

**Career, records and ideology**
- A record's "rank" is summed investment; Two Minds counts score gained; production achievements
  count net production.
- Retirement's Starting credits leaves out the +500 talent and +1,000 achievement (timeline 4's
  start: "Starting credits 0", though the run began with 1,000; built game).
- The longest run is not in Retirement's list of what carries over.
- Stats' "Career" totals are the timeline's (built game: 0 at timeline 4's start).
- A retirement the arrival cuts short still fades scores for the full 8 years.
- A forced retirement after the arrival costs no years.

**Research, Earth Tech, projects**
- The research price doesn't name talents or the Rationalist rank; Earth Tech gain multipliers are
  not named; what counts toward the Earth Tech record isn't told.
- A finished Earth Tech track keeps taking its share.
- Contribution talents cut project costs unmarked, ships and Forever projects included.
- The Research Archive's 2 science is multiplied (about 3 in practice).
- The ATLAS price talent waits for his next announcement; Epiphany's text overclaims (it covers
  buildings only).
- Feed the Yards' count resets when Earth falls; the Shipyard names launches before that quest.

**Space**
- The shipyard launch bonus fades, stops at +25%, and counts part-full pads by share (270).
- Scout flights' gap and size, and the Surveyor's year, are untold; timeline 1's first flight is
  always one scout.
- Jammer and Telescope amounts are missing from their cards.
- The Hornet's card misleads against scouts (its damage is split by targets).
- In timeline 1 the alert and yards run unseen from 2120 to 2160. Matt's 325 and 330 asked for the
  quiet; a candidate for a recorded exception.

**Drafts (Act 3 on):** the super timeline's carry and the repel threshold of 3,000 aren't told.

## A docs mismatch, not fixed

`docs/rules/timeline-records.md` line 17 says a launch's shown pay is before the credit multiplier.
The code shows it after (as the built game's pads do).

## Coverage

Read against code: every page of `docs/rules/` (46): achievements, arrival, arrival-fleets, atlas,
boredom, buildings, career, cheats, commands, cortex, costs, day, demand, dream, earth_tech,
earth_tech_rows, economy, events, events-conditions, events-display, ideology, modifiers, numbers,
production, the ten programs pages, projects, projects-rewards, projects-rows, projects-ships,
research, research-rows, scouts, shipments, speculators, timeline, timeline-records and the README.

Not checked, or only in part:
- Cheats and Sandbox: read, but excluded as findings.
- Act 3 and later drafts: in passing only.
- In the built game: no battle, ship card, ATLAS action, project or retirement was played through,
  so rows 3 and 11 to 14 rest on code reading.

## The fade, in the built game

Timeline 4's start, one processor on Sell Cloud Compute: 7.5 credits a day on day 1, and still 7.5
after about 500 days and 3,800 credits of sales. The engine test
`a_commands_credits_do_not_fade_with_the_runs_sales` holds the same after 1,000,000.
