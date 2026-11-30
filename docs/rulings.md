# Standing rulings

Matt's standing decisions about the game and the project, as they hold now, split by area so
each part has room to grow. A ruling marked **locked** changes only by Matt's decision; one
marked **default** is an executor's pick that stands until Matt overrides it. Engine and docs
rules that bind every item are in [CLAUDE.md](../CLAUDE.md); these pages are the why behind
several of them and the calls that are not code rules.

A new ruling, or a change to one, updates its line in its part in place. A part near the docs
size margin splits again (a new file here, a row below); never trim a ruling to make room.

**Rulings and docs record decisions, not derived numbers (Matt, 2026-11-28; 148).** A
ruling or a current doc carries a number only when the number is the decision (a target or
bar Matt chose). Parameter values live only in config and content and the generated tables;
a consequence of the current parameters (a duration, a count, "about N days") or an
illustrative figure is stated as the relation instead. Reports and write-ups
(`experiments/results/`) are dated history and exempt.

| Part | What it holds |
|---|---|
| [rulings/game.md](rulings/game.md) | Pillars, speed, tuning and placeholders, Act 1 (no legacy numbers, the main quest line 1.1-1.6, Burnout and rivals off the line, side quests' permanent rewards, staggered unlocks, the prose round-trip and one text per purpose, story modals and the quest text format), No-cargo pads, no self-launching pads, adversaries (speculators: credits earned, splash, "Speculators: N"), the day's rate, rules port picks |
| [rulings/projects.md](rulings/projects.md) | Project scopes (global projects, funding cap, the Deep Space Telescope), resources per project (three; capstones four or five), the Telescope as Act 1's capstone (four costs sized from a skilled run 3: circuits and science ~70% of its output, credits and titanium ~90% of what it pays), Act 1 as a three-run arc (run 2 retires at rank 5, the Telescope in run 3), the sanity floor for content sized from sim output (for the Telescope a reported check), bonus stacking, starting buildings as free extras, the retirement gap, the swarm's clock |
| [rulings/boredom.md](rulings/boredom.md) | Boredom as a speed governor, numbers easy to think through (soft goal), escalation, one modifier per ideology axis (tagged buildings), each axis's boredom tool (Dome, Dream, Theorize), axis nudges, sell refunds, major ranks, whole-unit building prices and rank thresholds, the AI Consciousness Act, Sell Cloud Compute's 0.3 boredom |
| [rulings/programs.md](rulings/programs.md) | Programs: the line template, steps, editing never moves the pointer, locked lines, `if`, `else`, the language unlocking early, commands only as program lines, no partial purchases (full cost or nothing, the cap-overflow skip), Programming (unlocks the Programs view), loadouts, the Programs view (Text and Blocks, one gutter, repeat counts first), readings, `fund`, program tabs (processor counts, status lights) |
| [rulings/engine.md](rulings/engine.md) | Architecture, numbers, fingerprints pin play (not the config), rules-history rows, content files one row per line, light testing per item, saves (breaking changes, migration) |
| [rulings/sim.md](rulings/sim.md) | Sim players, sim players are proxies (fix the player, never shrink content; the skilled search plays the three-run arc, run 3's economy), the hands-off measure, the view, the oracle, play logs across rules changes, ideology parity (committed players and their targets), plans and the plan search (wasteful buying in its score, casual's research phase), the human floor, skilled run-1 projects, the roster, the live autoplayer (the debug toolbar), Set current quest (the skilled player, then forced completions), warning checks, the judge paused, agent code |
| [rulings/ui.md](rulings/ui.md) | Art direction, project and research art (research affordability), the Telescope's reference look, building art (compact cards), building lines, building card values (effective, ▲, math on hover), nothing upcoming telegraphed, Hide completed, Ideologies view (×m on each card), the Adversaries view and tracker (the speculators' mood and portrait, the adversary palette, never an ideology's, near colors fine but never identical), dates as years and days, program slot letters, project funding, the bottom bar and run summary, the nav (one layout, its order), icons, scope icons, kept research (gold ∞ chip), Buildings sections (Capacity second, packed into rows by fit), pads short of propellant (yellow), chip colors, cheats, screenshots |
| [rulings/ui-views.md](rulings/ui-views.md) | Mock views (UI ahead of its system, placeholder data behind cheats): the Cortex mock, the Timeline and Earth Tech views (their data interfaces, tiles, states; the Timeline's pass 2: lanes by type, resources, runs table, retirement played out, no stats strip; candidate specs [ui/timeline.md](ui/timeline.md), [ui/earth-tech.md](ui/earth-tech.md)) |
| [rulings/story-ui.md](rulings/story-ui.md) | Quest mechanics text (never in narrative; UI font on a warm tint, rewards as headlines), story voice and page breaks (real breaks only, no DRAFT marker), act scenes (full-screen slides, cards, the objective modal, once a career, act bands replay them, fades through black), Act 1's faint transits (no void; HELIOS-1 notes them, Earth doesn't care), Story cards (collapsed, one unbroken spine), the right panel (side quests, Events) and popups (a quest boundary's completion and intro modals, triggers first and the boundary last, hide seen, project completions), the Recent Activity filter, Story art and title (a band shows its act's card), quest pictures, the ending (no Ending modal) |
