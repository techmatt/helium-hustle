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
step shows itself when it happens; the game just doesn't warn ahead of it, and today's rate is shown (the Retirement page's forecast gives the steps: 643).

**The four design lists as built** (Cortex talents, the Earth Tech grid, achievements, ideology
milestones) are pages generated from content, [tables/](tables/README.md): the parts below hold the
decisions and reasons, never a copy of a list (Matt, Dec 22; 451).

| Part | What it holds |
|---|---|
| [rulings/game.md](rulings/game.md) | Pillars, speed, tuning and placeholders, short names, the Selene stipend, the prose round-trip, what card text and quest text say, story modals, the day's rate, rules port picks, no benefit from the last timeline alone, research costs and how long research lasts, over-cap stock |
| [rulings/launches.md](rulings/launches.md) | Launches and command credits both viable, prices in both acts, titanium, the pads' return and cargo, a launch's energy, one Load at a time, Mass Driver launches |
| [rulings/achievements.md](rulings/achievements.md) | Real time only to check automation, the grid: its rows, what each pays, its timeline targets, hands-free runs and timelines, Conscience Vote |
| [rulings/adversaries.md](rulings/adversaries.md) | Speculators and demand as one mechanic, Promote, the Arbitrage Engines and market research, speculators as a scaling problem, how strong adversaries are in each act, fixed countdowns, Threat Forecasting, CIPHER ([his own page](rulings/cipher.md)), ATLAS and his cycle of actions |
| [rulings/act1.md](rulings/act1.md) | Act 1 as one run, its end clearing ideology (635), the design doc's beats, the main quest line, Double Duty, the Excavator and the Refinery, Burnout, side quests' permanent rewards, staggered unlocks, mostly a tutorial, No-cargo pads, no self-launching pads |
| [rulings/projects.md](rulings/projects.md) | Funding never easy, energy costs, scopes, the funding cap, resources per project, Buy Energy, the cost line, the Telescope, the sanity floor, the Science Institute Grant, sharing a short resource, how bonuses stack, starting buildings, the starter projects |
| [rulings/projects-ships.md](rulings/projects-ships.md) | Player-built ships: which classes the player can build (625), their prices, their popup (667); excess production funding projects |
| [rulings/act2-quests.md](rulings/act2-quests.md) | The quests that teach programs, hands-free play and dreaming (564, 582: Parallel Processing, Letting Go, The Base Runs Itself, Electric Sheep; what each gives), the side quests with small lasting rewards (501), Big Launch (513) |
| [rulings/retirement.md](rulings/retirement.md) | The retirement gap, the softer ideology fade and a carried score under 5 dropped (548), the swarm's clock, the Retirement page's layout (514) |
| [rulings/act2.md](rulings/act2.md) | The calendar, fast speeds, the fall and temporal reset, what passes back, nothing in the game that is not designed (609), projects' timeline scope, alignment with the design, the main quest line and its steps to the fleet, the fleet strength estimate, the yardsticks, wave achievements |
| [rulings/buildings.md](rulings/buildings.md) | Who is paid first in a shortage, one buff a building, the Microwave Receiver, switching off, Proving Grounds, the building growth cut, the Lava-Tube Vault, the Storage Depot, the Ice Extractor, energy in a price, the Solar Panel, Overclock, the Fuel Cell Array |
