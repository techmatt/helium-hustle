# Standing rulings

Matt's standing decisions about the game and the project, as they hold now, split by area so
each part has room to grow. A ruling marked **locked** changes only by Matt's decision; one
marked **default** is an executor's pick that stands until Matt overrides it. Engine and docs
rules that bind every item are in [CLAUDE.md](../CLAUDE.md); these pages are the why behind
several of them and the calls that are not code rules.

A new ruling, or a change to one, updates its line in its part in place. A part near the docs
size margin splits again (a new file here, a row below); never trim a ruling to make room.
The index is five pages: the game's parts below; boredom and ideology, the Cortex and Earth Tech in
[rulings-growth.md](rulings-growth.md); the scouts, the battle and the shipyards in
[rulings-battle.md](rulings-battle.md); programs in
[rulings-programs.md](rulings-programs.md); the engine, the sim players, art
and the UI in [rulings-tools.md](rulings-tools.md). A new part's row goes
on the page of its area. Before designing a change to a mechanic, `git grep -i` its name in
`docs/rulings/`: a default may already cover the case (393 found one after building).

**Rulings and docs record decisions, not derived numbers (Matt, 2026-11-28; 148).** A
ruling or a current doc carries a number only when the number is the decision (a target or
bar Matt chose). Parameter values live only in config and content and the generated tables;
a consequence of the current parameters (a duration, a count, "about N days") or an
illustrative figure is stated as the relation instead. Reports and write-ups
(`experiments/results/`) are dated history and exempt.

**How player-facing text is worded** is one page, [text-rules.md](text-rules.md) (Matt, Dec 26; 502):
the parts below keep layout and what each field is for, and point there. A new text rule goes there.

**No hidden mechanics (Matt, Dec 24; 488).** Anything that changes a number the player gets (what
they are paid, pay, make or are allowed) is shown where that number is shown: its card, its
breakdown or its hover. An exception needs Matt's explicit reason, recorded beside it. An executor
that thinks a balance goal needs a hidden factor asks instead of adding it. What prompted it was
310's fade of a command's credits over a run: "a very bad, hidden mechanic that we don't want
without explicit reasoning behind it." *Exceptions:* boredom's growth steps (Matt, Dec 24; 489): each
step shows itself when it happens; the game just doesn't warn ahead of it, and today's rate is shown.

**The four design lists as built** (Cortex talents, the Earth Tech grid, achievements, ideology
milestones) are pages generated from content, [tables/](tables/README.md): the parts below hold the
decisions and reasons, never a copy of a list (Matt, Dec 22; 451).

| Part | What it holds |
|---|---|
| [rulings/game.md](rulings/game.md) | Pillars, speed (a new career at 1x, 368; a new run at the setting's, 435), tuning and placeholders, no legacy numbers, short names (461: seven renamed), the Selene stipend (536, 541), the prose round-trip and one text per purpose, naming who acts on Earth (299), stating only conditions that can vary (Dec 11), terse card text and group notes only for special behavior (353), a card's text never repeating an effect it lists (448), story modals and the quest text format, the day's rate, rules port picks, no benefit from the last timeline alone, research costs and lasting a run or forever (248), the Sandbox run (256), over-cap stock (267: production stops at the cap, transfers may pass it, energy and boredom hard-capped) |
| [rulings/launches.md](rulings/launches.md) | Launches and command credits both viable (550), prices the same in both acts (489), buying titanium to ship not worth it (495), the pads' return (403) and 100 cargo (513), a launch's energy (405), one Load at a time, a Mass Driver launch counts (513), eased early (541) |
| [rulings/achievements.md](rulings/achievements.md) | Achievements: real time only to check automation (273), the achievements grid (282: rows of 6 pay with one missing, Sandbox counts; 321: Matt's set, earned from Act 2 only, rows reveal by quest; 532: a hands-free runs and a hands-free timelines row, what hands-free means, the marker; 337: no tile in Act 1; 330: Conscience Vote none carried; 533: each row's goals aim at a timeline, 2 to 6; 502, 532: what each row pays, no auto-research) |
| [rulings/adversaries.md](rulings/adversaries.md) | Adversaries: speculators and demand as one mechanic (483: a crowd on each market in fixed waves sized by credits earned, one demand level a good, no Attention for anyone; 485: Promote lifts demand, only engines remove speculators, several goods should pay; 548: market research gates, a crowd under 1 leaves), speculators a scaling Act 2 problem the counters never solve (310: Disrupt removed), light in Act 2 and a threat from Act 3 (273), fewer and more formidable (477), every adversary on a fixed countdown with the balance rule (306), Threat Forecasting, ATLAS (Act 2's rival AI: he notices land owned past a mark (307), then a fixed six-month cycle of Land rush, Grid disruption and Lunar fracking, each with its own Insight price, fixed when announced (477); acting before Insight opens, amendment #10402) |
| [rulings/act1.md](rulings/act1.md) | Act 1 is one run (288: no boredom cap or retirement, the Telescope retires the run, no records, side quests and projects moved to Act 2), the design doc's beats, the main quest line, the Excavator with First Light and the Refinery on Basic Blueprints (544), Burnout and the rival AI off the line, side quests' permanent rewards, staggered unlocks, mostly a tutorial, No-cargo pads, no self-launching pads |
| [rulings/projects.md](rulings/projects.md) | Funding never easy or automatic, all of them out of reach until very late, most energy costs 4,000 to 8,000 (537), project scopes (global projects, no run-only projects and rank-opened faction projects since 246, funding cap, the Deep Space Telescope), resources per project (three, energy not counted; capstones four or five; Artificial Cognition and AEGIS four, 521), Buy Power 30 for 20, 40 for 40 with the Receiver, never scaled (521), power as a price (300: 50 energy a day, energy costs on some projects), six costs swapped to resources projects ignored (462), a full cost line "✓ Funded", its rate kept (409), the Telescope as Act 1's capstone (four costs shared by the axes, Matt's numbers), Act 1 as one run (288), the sanity floor for content sized from sim output (for the Telescope a reported check), the Science Institute Grant (448), a short resource shared by the same percentage (504), player-built ships and excess funding (299; 506: funded projects first; ship prices raised in 300 for about one a run), bonus stacking, bonuses on what is made and never on what is bought (499), a project's daily production modified as a building's (486), starting buildings as free extras, the Foundation Grant and Lunar Cartography (538), the two starters everyone may always take (538-540) |
| [rulings/act2-quests.md](rulings/act2-quests.md) | The quests that teach programs, hands-free play and dreaming (564: Parallel Processing, Letting Go, The Base Runs Itself, Electric Sheep), the side quests with small lasting rewards (501), Big Launch (513) |
| [rulings/retirement.md](rulings/retirement.md) | The retirement gap, the softer ideology fade and a carried score under 5 dropped (548), the swarm's clock |
| [rulings/act2.md](rulings/act2.md) | Act 2's calendar (365-day years, a retirement's 8 years (358; its slower fades), Act 1 spanning 2100-2120 in one run, its end's retirement moving no calendar, timeline 1 from 2120 and later ones from 2100, a fixed arrival about 2200 shown from the start), fast speeds (two researches from Act 1's Friends in High Places, 563), the fall and temporal reset (what it wipes, research included, what passes back: the timeline records, the timeline summary; 324: each record the timeline with the best effect × its wave bonus, 1 + 0.1 per arrival wave won; 534: what is carried in is never counted as gained), no Act 3+ draft in Act 2, Act 2's projects timeline-scoped (message 8082), Act 2 alignment (arc rows per design beat, unbuilt ones marked), Act 2's main quest line (258: goals only, Lunar Frontier to Silence the Resonator, Artificial Cognition opening the Cortex, fleet strength shown as an estimate, in small numbers since 281 (355: wave 1 at intel rank 0 reads 100); 344: Space's at the hull now, against the next wave; 348: one estimate at the hull now everywhere), Act 2's steps to the fleet (299: Feed the Yards (363: only launches while it is open, 12), Know Thyself, A Ship of Your Own, skipping a main quest (564: told in one popup), timeline 1's certain loss), Act 2's yardsticks (273: timeline 2 the barometer, the first mothership in about 4 timelines for an average player (542: 2 with optimal play, 8 casual), automation carries timeline length), wave achievements (290: +1,000 first-run credits, Earth Tech growth +10%, Act 3; "??" until the arrival) |
| [rulings/buildings.md](rulings/buildings.md) | Buildings (269): one buff a building before a second (289; not Excavators, 538), the Microwave Receiver a project, not a building (513), no switching off a building with no upkeep, Proving Grounds ×1.1, the building growth cut (−0.05, the ×1.1 floor and its check, the placeholder buildings left out; Modular Construction research since 350, Act 3 since 409), the Lava-Tube Vault (Aerospace row 6 since 550, 5 Depots of caps for credits, no land; 513's prices), the Storage Depot's stores (428: titanium 40, regolith 80), the Ice Extractor ×1.6 (270), energy in a price (300: Smelter, Data Center, Proving Grounds; Batteries bound the copies), the Solar Panel's 7 energy (544), Overclock's length, cost, limits and materials (577), the Fuel Cell Array's price and Rich Fuel Mix (386) |
