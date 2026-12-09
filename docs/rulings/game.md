# Rulings: the game

Part of Matt's standing rulings ([index](../rulings.md): what **locked** and **default** mean).
Programs have their own part ([programs.md](programs.md)); boredom and ideology theirs
([boredom.md](boredom.md)); projects, bonuses and retirement theirs
([projects.md](projects.md)); Act 1's quest line, unlocks and pads theirs ([act1.md](act1.md));
Act 2's calendar, falls and timelines theirs ([act2.md](act2.md)).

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
  starts at 1x after a retirement, whatever speed was set (Matt, 2026-11-26; 117).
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
  prose the engine's view carries (the run summary's line on why the run ended, the boredom
  phases' effect line) is content
  too, in `content/messages.json`. **One text per purpose (Matt, 2026-11-28, 141):** no field
  repeats or near-repeats another's; a pair collapses to one source the UI reads in both
  places (an event with a `story` has no `body`: its popup shows the story; the boredom
  phases share one `boredom_growth` effect line). Fields with a distinct purpose stay (a
  feed `summary`, mechanics `effect`/`reward`/`goal`), but a one-off's `summary` that
  near-repeats its own popup text is dropped and the feed shows the title alone (Matt, 142).
  Side quests may have a `payoff` too (amendment #4248), shown above the Reward on their
  completion.
- **Name who acts on Earth (Matt, Dec 8; 299).** Prose never writes Earth as "it" doing things
  ("It hails them anyway"): name who acts (governments, admirals, militaries, the yards).
  Earth as a place or a possession ("Earth's fleet", "its power grids") stays.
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
- **Adversaries are counts of entities (Matt, 2026-11-28; 155; candidate, design doc's
  Adversaries tab, *Entities*).** An adversary is a count of concrete entities (speculators,
  rival crews); zero is the goal. **The adversary value is called Attention everywhere
  (Matt, 2026-12-05; 264)**: code, state, view, params, content, UI and docs, never
  "pressure". It is the notice your success draws (credits draw speculators, land claims
  draw rival crews), hidden from the tracker: it sets the odds of a new entity arriving (the formula
  sets the odds, not the outcome). Entities act and stack (effects add; tiers are count
  thresholds). Counters remove entities (Disrupt Speculators drives out one speculator), and
  entities drift away on their own as Attention falls, in place of a decay number. A named
  rival is the character who talks to you; its count is its agents ("Halcyon · 2 crews").
  Open: arrival odds and drift as functions of Attention, per-entity effect sizes, count tiers.
  *Defaults (155):* Attention decays proportionally; the n-th entity's mark is first ×
  step^(n−1); a burst scales linearly with the count; the rival AIs share one count (crews)
  and keep their one tier (dumps and the land price while any crew is here). All
  placeholders ([rules/attention.md](../rules/attention.md)).
- **Speculators scale with the economy and splash (Matt, 2026-11-28; 162).** Manageable at
  typical early year-counts, critical late in a long run if ignored. Attention rises with
  credits earned, not cargo. A plain count, "Speculators: N" everywhere (no "funds"), a pool
  per market; "Speculators" is the noun for the count and the pool's units alike (Matt, 165). A burst adds its full size to its target and `size × splash_scale(count) × u`
  to each other good (`u` per good), so the chart moves unpredictably; the scale is minor at
  1, major when many pile up. Engines drain a flat amount from every pool a day; the counters
  work on splashed pools unchanged. No Nationalist burst cancellation (never approved).
- **Adversaries by act (Matt, Dec 6; 273).** Adversaries stay light in Act 2 and are a real
  threat from Act 3.
- **Achievements and real time (Matt, Dec 6; 273).** An achievement may use real (wall-clock)
  time only as a rare exception, to check automation.
- **The achievements grid (Matt, Dec 7; 282).** Rows of 6; a row pays its reward with at most
  one entry missing, a single entry gives nothing. Entries count whenever earned, whatever
  the act (rows are a calibration order, not a gate), kept across every reset, never gating
  the main quest; cheats and the Sandbox run count. A row appears at its stage, once any
  entry of it is earned, or once about 4 of the row before are. Every entry: never what the
  main quest delivers on its own, attemptable almost any time (day, run or timeline scope),
  no luck, counting what is gained in the scope. Each row's first is a fixed program
  challenge (no program edits, loadout loads or processor changes after the run's first day,
  no hand purchases of buildings, research or land). No ideology rank cap. *Defaults (282):*
  row 4's +1 talent point is a flat point in every timeline; row 2's gap cut 10%;
  auto-research flags kept in the career; "fleet cost" in ship points; "final research in a
  track" its last row. Rules: [rules/achievements.md](../rules/achievements.md).
- **The day's rate is production less demand (2026-11-20).** What buildings and programs
  wanted counts, met or not, so Energy reads negative all through a brownout; a capped
  resource's rate is its uncapped rate. It is the Resources panel's per-day number (for the
  next day). *Defaults (035):* unmet demand counts only on an input that ran short; the rate
  counts everything the day's tick did to the stock (purchases by program lines, pad
  loading, boredom growth and Dream too).
- **Rules port picks (004, defaults).** The starting-credits bonus is 0.02 of the best run
  (`career.credits_bonus_fraction`), not the Godot build's /100. Ideology ranks are geometric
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
  header reads "Research resets each run; ∞ Kept research lasts forever." ([ui.md](ui.md)).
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
