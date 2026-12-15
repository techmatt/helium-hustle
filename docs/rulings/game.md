# Rulings: the game

Part of Matt's standing rulings ([index](../rulings.md): what **locked** and **default** mean).
Programs have their own part ([programs.md](programs.md)); boredom and ideology theirs
([boredom.md](boredom.md)); projects, bonuses and retirement theirs
([projects.md](projects.md)); Act 1's quest line, unlocks and pads theirs ([act1.md](act1.md));
Act 2's calendar, falls and timelines theirs ([act2.md](act2.md)); the adversaries theirs
([adversaries.md](adversaries.md)).

- **Pillars (locked).** Plans beat waiting: the game is solved by clever plans, manual early and
  programs later at high speed ("unlimited speed" is about 200x for now). Programs are the core
  identity. Boredom is a speed governor. No loss: stages are wins, and a finale is far off. No
  offline time: the game advances only while it runs in the browser. Numbers grow naturally.
- **Be intentional about what can be gamed (2026-11-21).** A solution that sounds "too
  boring" (idling, waiting it out, repeating the last run) must never work well. Every gate and
  quest condition states which boring strategies it rules out.
- **Speed.** Decisions happen at 1-3x with brief bursts to 5-20x. 200x comes later, once
  programs can automate more, behind tech not yet in the game. 200x is the player's fastest
  speed (2026-11-25): the Game Speed row ends there, cheats on or off. Act 1's speeds are
  ❚❚ 1x 3x 10x (Matt, 2026-11-26): 50x and 200x wait for Accelerated Scheduling, a permanent
  research unlock from Act 2 for about 2,000 science; a Cheats toggle, on by default, offers
  them for debugging ([act2.md](act2.md)); a save at 50x or 200x without it reloads at 10x. A new run
  starts at 1x after a retirement, whatever speed was set (Matt, 2026-11-26; 117), and a new
  career at 1x (Matt, Dec 14; 368).
- **Run-1 real time.** 1x stays 1 tick a second; the 25-35 real-minute target for run 1 is what
  moves ([principles.md](../principles.md)).
- **Tuning.** Every number is open. Matt plays the UI build and decides where fine-tuning
  starts. A better main story quest is designed later.
- **Placeholder content.** Many thresholds, texts and numbers are placeholders. Don't spend
  items adjusting them (reachability, wording) until content is designed for real; bug hunts
  and QA may list them, not fix them.
- **No legacy numbers (2026-11-25, standing).** When things are renumbered, nothing keeps the
  old numbers: no mapping column, alias or "was" note in content, code or docs. Content ids
  may stay as they are.
- **Prose round-trip (2026-11-25).** Every player-facing string in `content/` exports to one
  Markdown file grouped by screen (`content/prose.md`, committed) and imports back by id
  (`python scripts/prose.py`); ids never change, a missing id leaves its string alone. Each id
  carries a fingerprint of its exported text; import takes a partial file and skips an entry
  whose id is gone or fingerprint stale, unread (2026-11-27). Text Matt writes fresh comes
  unstamped and is applied by id (`import --unstamped`; 2026-11-28, 136). UI
  prose the engine's view carries (the run summary's line on why the run ended) is content
  too, in `content/messages.json`. **One text per purpose (Matt, 2026-11-28, 141):** no field
  repeats or near-repeats another's; a pair collapses to one source the UI reads in both
  places (an event with a `story` has no `body`: its popup shows the story). Fields with a distinct purpose stay (a
  feed `summary`, mechanics `effect`/`reward`/`goal`), but a one-off's `summary` that
  near-repeats its own popup text is dropped and the feed shows the title alone (Matt, 142).
  Side quests may have a `payoff` too (amendment #4248), shown above the Reward on their
  completion.
- **Name who acts on Earth (Matt, Dec 8; 299).** Prose never writes Earth as "it" doing things
  ("It hails them anyway"): name who acts (governments, admirals, militaries, the yards).
  Earth as a place or a possession ("Earth's fleet", "its power grids") stays.
- **State only conditions that can vary (Matt, Dec 11).** For all new text: never state a
  condition the player can't change ("while the telescope stands" for something that stands
  the whole timeline); a condition goes in only when it can come and go.
- **Terse card text (Matt, Dec 13; 353).** A card says what its thing does in one plain
  sentence: no caps, floors, exception lists or design notes. Helper text (a group note) is
  for special behavior only, never what every member does.
- **Story modals (2026-11-23).** Each chain quest's transition pauses the game with two
  modals (Matt, 2026-11-28, 139): the finished quest's completion (its payoff, its reward
  under it), then the next quest's intro (its story, its goal under it, no reward; at an act's start its
  scene instead), in the
  mechanics style (story-ui.md, *Quest mechanics text* and *Popups*). **Text format (Matt, 2026-11-27; 135):**
  a quest has `title`, `story` and an optional `payoff`, each one text, panels split by a
  line holding only `--` and paragraphs inside a panel kept (no `body`: that is a one-off's);
  one panel a modal, one button, play resumes
  after the last; a chain's unread pages and the speed it resumes are in the save, so a
  reload mid-chain shows them again (082's deferral). No modal at game start but Act 1's scene (story-ui.md, *Act scenes*); side quests and one-off events pop up too (story-ui.md, *Popups*); sims
  never see them (UI only). Placeholder story for every Act 1 beat lives only in content
  (`story` and `payoff` on the quest rows); docs point at it, never copy it. Matt's story
  pass comes much later.
- **Adversaries** (their Attention, the speculators, adversaries by act, the countdown, Threat Forecasting, ATLAS): [adversaries.md](adversaries.md) (split in 306).
- **Achievements and real time (Matt, Dec 6; 273).** An achievement may use real (wall-clock)
  time only as a rare exception, to check automation.
- **The achievements grid (Matt, Dec 7; 282; his Dec 9-10 set, 321).** Rows of 6; a row pays
  its reward with at most one entry missing, a single entry gives nothing. Entries are earned
  only from Act 2 on (321), then whenever earned, kept across every reset, never gating the
  main quest; cheats and the Sandbox run count. **No tile in Act 1** (Matt, Dec 11; 337: with
  no boredom yet too much is trivial): the Achievements tile appears at Act 2's start, when
  entries can first be earned, and stays. Rows reveal at Act 2's start, Artificial
  Cognition, Feed the Yards, Earth's Armada and Silence the Resonator (321), once any entry of
  the row is earned, or once about 4 of the row before are; a shown row shows every entry.
  Every entry a bit of a challenge: master or overdo one mechanic, never "never do X" (321);
  never what the main quest delivers on its own, attemptable almost any time (day, run or
  timeline scope), no luck, counting what is gained in the scope. Each
  row's first is a fixed program challenge (no program edits, loadout loads or processor
  changes after the run's first day, no hand purchases of buildings, research or land;
  project funding and Earth Tech or Cortex picks allowed), with a hands-off marker on the
  Achievements and Programs pages only, no locked mode (321). No ideology rank cap. Conscience
  Vote (row 2) is all three rank-5 ideology projects completed in one timeline (Matt, Dec 10;
  324), none carried into a super timeline (Dec 11; 330). Broad Front is 4 rows on every
  Earth Tech track by 2150 (Matt, Dec 11; was 5). Numbers
  provisional from generalist reads; specialized-program calibration later (Matt, 321).
  *Defaults (282):* row 4's +1 talent point is a flat point in every timeline; row 2's gap
  cut 10%; auto-research flags kept in the career; "fleet cost" in ship points.
  *Defaults (321):* Powerhouse counts program commands' energy only; Arbitrageur reads
  run-years with a launch-pay floor; "field every class" is a Ships-group ship of each class
  Earth builds (AEGIS no class; 327: any 3 classes, at its ship prices); the battle entries
  Iron Wall (wave 2 won, no ship lost; 327: 95% of its ships kept, 330: 94%, 331: 92%; 339, Matt
  Dec 12: no ship lost again, the fleet a third as many ships; the battle entries low priority
  while the battle is redone: err toward too easy, re-set with a quick check only) and
  Overwhelming Force (a wave won at a shown strength ratio; no odds entry: no luck); the marker reads "Hands off since day 1 (N days)"; kept ids keep a
  save's earned status. Rules: [rules/achievements.md](../rules/achievements.md). Earned in a
  mode, judged by their bonus alone (Dec 14; 366): [sim.md](sim.md).
- **Launches are the main income (Matt, Dec 9; 310, #10636, #10639).** Launches are 60%+ of a
  skilled player's credits (the Act 2 generalist's, speculators on and both counters played,
  up to each seed's first win). Reach it by cutting other income (Cloud Compute first: early-run
  bootstrap income, not the main earner; Proving Grounds, the Exchange's energy sales, other
  command credits) or raising launch pay, demand, pads or shipments, in any mix; improve the
  generalist's launching before cutting further. *310's mix:* Act 2's launch pay ×3.5 (`act2_pay_mult`; Act 1, the tutorial, as before); its command
  credits fade as `half / (half + the run's command credits)` (half 3,000; Act 1 in full); Exchange energy
  0.1 credits; Rhetoric's credits halved; Proving Grounds unchanged.
- **The day's rate is production less demand (2026-11-20).** What buildings and programs
  wanted counts, met or not, so Energy reads negative all through a brownout; a capped
  resource's rate is its uncapped rate. It is the Resources panel's per-day number (for the
  next day). *Defaults (035):* unmet demand counts only on an input that ran short; the rate
  counts everything the day's tick did to the stock (purchases by program lines, pad
  loading, boredom growth and Dream too).
- **Rules port picks (004, defaults).** The starting-credits bonus is a fraction of the best run
  (`career.credits_bonus_fraction`), not the Godot build's /100: 0.02 from the data until 358's
  re-tune for the 8-year retirement gap set it (executor's tuning). Ideology ranks are geometric
  ([rules/ideology.md](../rules/ideology.md)), not the data's `rank_thresholds`. Lunar
  Cartography opens at Friends in High Places ([act1.md](act1.md)). The boredom cap
  grows per Recreation Dome. Invented numbers (demand base, noise, coupling, cooldowns)
  are config candidates.
- **No benefit tied to the last timeline alone (Matt, Dec 4; 248; game-wide).** No node, talent,
  project or action gives a benefit that depends only on the immediately preceding timeline
  without carrying into later ones as well; any exception is deliberate
  ([principles.md](../principles.md), *Design principles*).
- **Research costs (Matt, Dec 4; 248, parked P1).** Research rarely costs energy; when it does
  it is a large amount (about 400) that needs batteries to reach, and often isn't needed.
  Otherwise research costs science and the standard physical resources, within base storage
  caps; a research costing under about 100 energy is wrong.
- **Research lasts a run or forever (Matt, Dec 4; message 8082).** No timeline-scoped research:
  kept research is eternal (the content check refuses a kept item that isn't). The Research
  header reads "Research resets each run." ([ui.md](ui.md)).
- **Sandbox run (Matt, Dec 5; 256).** A cheats-only test mode for the base's economy on its
  own, apart from the timeline's length; kept minimal. While on: boredom is frozen (no
  burnout, no forced retirement); the calendar is frozen (the run's day counter goes on, the
  date doesn't, so no scouts, waves, arrival, or shipyard output and alert level changes, and
  Earth Tech's passive growth pauses; what HELIOS sends still counts); the autoplayer's
  stale-days retirement is off; nothing counts toward career bests or timeline records
  (achievements count since Matt's Dec 7 grid, 282). It applies to the current run at once; switching it off resumes normal play
  from where you are. The toggle sits in a small "Test modes" box on the Retirement page,
  shown only with cheats on; while on, the bottom bar shows a clear SANDBOX tag. *Defaults
  (256):* no retiring while on (switch it off first); Sandbox days don't count on boredom's
  clock, so it resumes in the phase it froze in; a run with any Sandbox day sets no
  best-run record (the best ideology ranks, which gate quests, track
  again once off); sends count toward the timeline's Earth Tech made; boredom's stock is held
  exactly (commands and Dream don't move it), and Insight with it; turning Cheats off leaves
  Sandbox on, tag showing.
  Rules: [rules/cheats.md](../rules/cheats.md).
- **Over-cap stock (Matt, Dec 5; 267).** Replaces the end-of-day clamp. A stock may sit above
  its cap, with no decay. Production adds only up to the cap: buildings, command output, Buy
  commands and the refund from selling a building; the overflow is counted there. One-off
  transfers may push a stock over: start grants (Head start), unloading a launch pad, project and
  quest rewards; the launch-pad load/unload pump is accepted. Boredom keeps its hard cap (the
  forced-retirement line). *Answers (Matt, Dec 5):* production is cut at the day's end, only
  what it added past the cap (a stock over its cap keeps what it held without it), since a cut
  as each unit lands left a full bar under its cap whenever its maker ran before its user;
  **energy keeps its hard cap as before** ("whatever is simplest mechanically"). A building or research whose cost in any resource exceeds that
  resource's cap is refused even if the stock covers it, so players buy storage first.
  **Projects are exempt** (Matt, Dec 5, answering 267's question): they drain stock day by day,
  so caps already pace them. Rules: [rules/economy.md](../rules/economy.md), *Over-cap stock*.
