# Rulings: the game

Part of Matt's standing rulings ([index](../rulings.md): what **locked** and **default** mean).
Programs have their own part ([programs.md](programs.md)); boredom and ideology theirs
([boredom.md](boredom.md), [ideology.md](ideology.md)); projects and bonuses theirs
([projects.md](projects.md)), the retirement gap its own ([retirement.md](retirement.md)); Act 1's quest line, unlocks and pads theirs ([act1.md](act1.md));
Act 2's calendar, falls and timelines theirs ([act2.md](act2.md)); the adversaries theirs
([adversaries.md](adversaries.md)); achievements theirs ([achievements.md](achievements.md));
launches theirs ([launches.md](launches.md)).

- **Pillars (locked).** Plans beat waiting: the game is solved by clever plans, manual early and
  programs later at high speed ("unlimited speed" is about 200x for now). Programs are the core
  identity. Boredom is a speed governor. No loss: stages are wins, and a finale is far off. No
  offline time: the game advances only while it runs in the browser. Numbers grow naturally.
- **Be intentional about what can be gamed (2026-11-21).** A solution that sounds "too
  boring" (idling, waiting it out, repeating the last run) must never work well. Every gate and
  quest condition states which boring strategies it rules out.
- **Speed.** Decisions happen at 1-3x with brief bursts to 5-20x. 200x comes later, once
  programs can automate more, behind a research unlock (below). 200x is the player's fastest
  speed (2026-11-25): the Game Speed row ends there, cheats on or off. A new game's speeds are
  ❚❚ 1x 3x 10x (Matt, 2026-11-26): 50x and 200x each wait for a permanent research, on sale from
  Friends in High Places' start (Matt, Dec 29; 563: [act2.md](act2.md), *Fast speeds*), Cheats on or off; a speed not offered
  now, chosen or saved, plays at the fastest that is. A new run
  starts at Settings' Speed after retirement, paused by default (Matt, Dec 21; 435:
  [ui-options.md](ui-options.md)), and a new
  career at 1x (Matt, Dec 14; 368). **While an arrival wave is on screen the bar is the battle's (Matt, Dec 30; 612):**
  only ❚❚ 1x 3x, by click or key, from 1x at every wave; when the battle is left, the game's speeds are back, at the speed it had
  before. *Why:* the bar did nothing there, and growing reinforcements make longer fights. Display only: no speed changes a
  fight. *(defaults, 612)* Under a beaten wave the battle's Pause stops the calendar too, and 1x and 3x leave it
  alone; after a fall Speed after retirement decides, its Keep previous being the speed before the battle; the bar's label is "Battle Speed".
- **Run-1 real time.** 1x stays 1 tick a second; the 25-35 real-minute target for run 1 is what
  moves ([principles.md](../principles.md)).
- **Tuning.** Every number is open. Matt plays the UI build and decides where fine-tuning
  starts. A better main story quest is designed later.
- **Short names (Matt, Dec 23; 461).** Excavator, Class D to S Theorems, Laser Uplink, Mining
  Charter, Power Export Treaty, Fusion Accord and Cryo Data Center:
  they complete quickly and fit. Ids stay; Lunar Cartography keeps its
  name. *Default (461):* the research group is still "Abstract Theorems".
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
  too, in `content/messages.json`, and the client's sentences are in `content/panels.json` (Matt,
  Dec 12, Dec 26; 502). **Reviewed strings (Matt, Dec 26; 502):** `scripts/text_ledger.json` records each
  text Matt has judged, so a later pass reads only what is new, changed or touched by a new rule
  (`prose.py export --unreviewed`; how a pass runs: [text-pass.md](../text-pass.md)). **One text per purpose (Matt, 2026-11-28, 141;
  text-rules.md, rule 22):** a pair that repeats collapses to one source the UI reads in both
  places (an event with a `story` has no `body`: its popup shows the story). Fields with a distinct purpose stay (a
  feed `summary`, mechanics `effect`/`reward`/`goal`), but a one-off's `summary` that
  near-repeats its own popup text is dropped and the feed shows the title alone (Matt, 142).
  Side quests may have a `payoff` too (amendment #4248), shown above the Reward on their
  completion.
- **The Oxford comma, always (Matt, Dec 30; 609; every project of his).** Every list of three or more has it, in the
  game's text, the docs, and reports: [text-rules.md](../text-rules.md), rule 26. Older docs take it as their lines are edited.
- **Name who acts on Earth (Matt, Dec 8; 299), State only conditions that can vary (Matt, Dec 11),
  Terse card text (Matt, Dec 13; 353; Dec 22; 448).** Wording: [text-rules.md](../text-rules.md),
  rules 8, 20, 19 and 13; never "its" for Earth, possessives too (rule 9; Matt, Dec 26; 504, ending
  299's exception for possessives). Helper text (a group note) is for special behavior only, never what every
  member does (rule 18).
- **Story modals (2026-11-23).** Each chain quest's transition pauses the game with two
  modals (Matt, 2026-11-28, 139): the finished quest's completion (its goal met, its payoff, its reward
  under it), then the next quest's intro (its story, its goal under it, no reward; none for a quest whose turn never came, 629; at an act's start its
  scene instead), in the
  mechanics style (story-ui.md, *Quest mechanics text*; story-popups.md, *Popups*). **Text format (Matt, 2026-11-27; 135):**
  a quest has `title`, `story` and an optional `payoff`, each one text, panels split by a
  line holding only `--` and paragraphs inside a panel kept (no `body`: that is a one-off's);
  one panel a modal, one button, play resumes
  after the last; a chain's unread pages and the speed it resumes are in the save, so a
  reload mid-chain shows them again. No modal at game start but Act 1's scene (story-ui.md, *Act scenes*); side quests and one-off events pop up too (story-popups.md, *Popups*); sims
  never see them (UI only). Placeholder story for every Act 1 beat lives only in content
  (`story` and `payoff` on the quest rows); docs point at it, never copy it. Matt's story
  pass comes much later.
- **Adversaries** (the speculators and demand, adversaries by act, the countdown, Threat Forecasting, ATLAS): [adversaries.md](adversaries.md).
- **Achievements** (real time only to check automation, the achievements grid): [achievements.md](achievements.md).
- **Launches** (beside command credits, prices by act, pads' return and energy, one Load, the Mass Driver): [launches.md](launches.md).
- **The day's rate is production less demand (2026-11-20).** What buildings and programs
  wanted counts, met or not, so Energy reads negative all through a brownout; a capped
  resource's rate is its uncapped rate. It is the Resources panel's per-day number (for the
  next day). *Defaults (035):* unmet demand counts only on an input that ran short; the rate
  counts everything the day's tick did to the stock (purchases by program lines, pad
  loading, boredom growth and Dream too).
- **Selene stipend (Matt, Dec 27; 536).** Every run after Act 1, each later timeline's first
  included, starts with 10% of the best run's credits this timeline, and at least 1,000. *Why:*
  getting off the ground with less is brutal for an inexperienced player. Act 1's one run gets
  nothing, for now: its quests teach earning the first credits. Wave 1's credits and Head Start
  add on top. It is granted, never earned: no credit quest or record counts it. The player reads
  that name wherever the amount shows, with its rule. **And 20 propellant (Matt, Dec 28; 541)**, granted alike: Selene
  sends you off with credits and the fuel for a first launch.
- **Rules port picks (004, defaults).** The stipend's share is a fraction of the best run
  (`career.credits_bonus_fraction`), not the Godot build's /100: 0.02 from the data until 358's
  re-tune for the 8-year retirement gap set it (executor's tuning). Ideology ranks are geometric
  ([rules/ideology.md](../rules/ideology.md)), not the data's `rank_thresholds`. Lunar
  Cartography opens at Friends in High Places ([act1.md](act1.md)). The boredom cap
  grows per Recreation Dome. Invented numbers (demand's resting level, its swing, cooldowns)
  are config candidates.
- **No benefit tied to the last timeline alone (Matt, Dec 4; 248; game-wide).** No node, talent,
  project or action gives a benefit that depends only on the immediately preceding timeline
  without carrying into later ones as well; any exception is deliberate
  ([principles.md](../principles.md), *Design principles*).
- **Research is potent but costly (Matt, Dec 25; 497).** A player who hasn't invested in science
  chooses what to buy each timeline. So Buy Science and 16 research prices rose, and goods' base
  prices fell ×0.8 (Dec 26; 513: credits came too easily), then ×0.75 (Dec 27; 525: they still did). The numbers are Matt's ([costs.md](../rules/costs.md)).
- **Research costs (Matt, Dec 4; 248, parked P1).** Research rarely costs energy; when it does
  it is a large amount (about 400) that needs batteries to reach, and often isn't needed.
  Otherwise research costs science and the standard physical resources, within base storage
  caps; a research costing under about 100 energy is wrong.
- **Research lasts a run or forever (Matt, Dec 4; message 8082).** No timeline-scoped research:
  kept research is eternal (the content check refuses a kept item that isn't). The Research
  header's second half reads "research resets each run." until a completed project keeps
  research, then names that project (Matt, Dec 20; 429: [ui-nav.md](ui-nav.md)).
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
  exactly (commands and Dream don't move it; a quest's one-time relief does), and Insight with it; turning Cheats off leaves
  Sandbox on, tag showing.
  Rules: [rules/cheats.md](../rules/cheats.md).
- **Over-cap stock (Matt, Dec 5; 267).** Replaces the end-of-day clamp. A stock may sit above
  its cap, with no decay. Production adds only up to the cap: buildings, command output, Buy
  commands and the refund from selling a building; the overflow is counted there. One-off
  transfers may push a stock over: start grants (Head Start), unloading a launch pad, project and
  quest rewards; the launch-pad load/unload pump is accepted. Boredom keeps its hard cap (the
  forced-retirement line). *Answers (Matt, Dec 5):* production is cut at the day's end, only
  what it added past the cap (a stock over its cap keeps what it held without it), since a cut
  as each unit lands left a full bar under its cap whenever its maker ran before its user;
  **energy keeps its hard cap as before** ("whatever is simplest mechanically"). A building or research whose cost in any resource exceeds that
  resource's cap is refused even if the stock covers it, so players buy storage first.
  **Projects are exempt** (Matt, Dec 5, answering 267's question): they drain stock day by day,
  so caps already pace them. Rules: [rules/economy.md](../rules/economy.md), *Over-cap stock*.
