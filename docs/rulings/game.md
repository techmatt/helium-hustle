# Rulings: the game

Part of Matt's standing rulings ([index](../rulings.md): what **locked** and **default** mean).
Programs have their own part ([programs.md](programs.md)); boredom and ideology theirs
([boredom.md](boredom.md)); projects, bonuses and retirement theirs
([projects.md](projects.md)); Act 1's quest line, unlocks and pads theirs ([act1.md](act1.md));
Act 2's calendar, falls and timelines theirs ([act2.md](act2.md)); the adversaries theirs
([adversaries.md](adversaries.md)); achievements theirs ([achievements.md](achievements.md)).

- **Pillars (locked).** Plans beat waiting: the game is solved by clever plans, manual early and
  programs later at high speed ("unlimited speed" is about 200x for now). Programs are the core
  identity. Boredom is a speed governor. No loss: stages are wins, and a finale is far off. No
  offline time: the game advances only while it runs in the browser. Numbers grow naturally.
- **Be intentional about what can be gamed (2026-11-21).** A solution that sounds "too
  boring" (idling, waiting it out, repeating the last run) must never work well. Every gate and
  quest condition states which boring strategies it rules out.
- **Speed.** Decisions happen at 1-3x with brief bursts to 5-20x. 200x comes later, once
  programs can automate more, behind a research unlock (Accelerated Scheduling, below). 200x is the player's fastest
  speed (2026-11-25): the Game Speed row ends there, cheats on or off. Act 1's speeds are
  ❚❚ 1x 3x 10x (Matt, 2026-11-26): 50x and 200x wait for Accelerated Scheduling, a permanent
  research unlock from Act 2 for about 2,000 science; a Cheats toggle, on by default, offers
  them for debugging ([act2.md](act2.md)); a save at 50x or 200x without it reloads at 10x. A new run
  starts at Settings' Speed after retirement, paused by default (Matt, Dec 21; 435:
  [ui-options.md](ui-options.md)), and a new
  career at 1x (Matt, Dec 14; 368).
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
- **Name who acts on Earth (Matt, Dec 8; 299), State only conditions that can vary (Matt, Dec 11),
  Terse card text (Matt, Dec 13; 353; Dec 22; 448).** Wording: [text-rules.md](../text-rules.md),
  rules 8, 20, 19 and 13; never "its" for Earth, possessives too (rule 9; Matt, Dec 26; 504, ending
  299's exception for possessives). Helper text (a group note) is for special behavior only, never what every
  member does (rule 18).
- **Story modals (2026-11-23).** Each chain quest's transition pauses the game with two
  modals (Matt, 2026-11-28, 139): the finished quest's completion (its payoff, its reward
  under it), then the next quest's intro (its story, its goal under it, no reward; at an act's start its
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
- **Launches are the main income (Matt, Dec 9; 310, #10636, #10639).** Launches are 60%+ of a
  skilled player's credits (the Act 2 generalist's, speculators on and both counters played,
  up to each seed's first win). Reach it by cutting other income (Cloud Compute first: early-run
  bootstrap income, not the main earner; Proving Grounds, the Power Export Treaty's energy sales, other
  command credits) or raising launch pay, demand, pads or shipments, in any mix; improve the
  generalist's launching before cutting further. **Prices don't differ by act (Matt,
  Dec 24; 489):** launches pay the same base prices in Act 1 and Act 2, with no act factor. Act 1 is just a
  tutorial: where its own numbers lose their meaning at a new price, they move (quest 1.5). *310's mix:* Treaty energy
  cut to 0.1 credits (0.25 since 486, Matt); Rhetoric's credits halved; Proving Grounds unchanged.
  Command credits don't fade with what a run has sold (Matt, Dec 24; 488): Sell Cloud Compute (0.5 boredom) and Run Simulations (none) pay their card's
  number, times the credit factor all credits take, the whole run; both are weak beside normal play
  as they are. No hidden factor holds the share up ([../rulings.md](../rulings.md)).
- **Buying titanium to ship to Earth isn't an efficient trade (Matt, Dec 24; 495),** hence Buy Titanium's
  price; buying propellant to ship may pay for very skilled players, accepted for now.
- **Launch pads return (Matt, Dec 18; 403).** After a launch a pad is returning for
  `launch_cooldown` days: it neither loads nor launches (one timer, both effects), keeps its good,
  and is not idle. Intent: shipping all a good makes takes several pads of it (pads ≈ 1 + rate ×
  timer / pad capacity). A pad holds 100 from the start, in
  every act (Matt, Dec 26; 513), and returns in 20 days (501), 10 with Rapid Cycling (513). The Mass Driver has none; fuel, manual launches and
  new runs (pads start ready) are unchanged.
- **A Mass Driver launch is a launch (Matt, Dec 26; 513).** It counts wherever a rule or text says
  "launch": Big Launch's goal and reward (it can use the first-launch price up), the +20% launch pay
  of Rapid Cycling and Aerospace R5, achievements, launch counts. Only text that says "pad launch"
  or "pads" leaves it out: Momentum Tether, the return time, the Cortex's boredom talent.
- **A pad launch costs energy (Matt, Dec 18; 405).** Each pad launch draws `energy_per_pad`
  (50, Matt's number) besides its propellant, the full amount however little cargo is aboard
  (manual too); a pad can launch only with that much energy on hand, and Launch Pads
  checks pad by pad, so energy can run out partway (the pad keeps its cargo). A full
  pad's card shows an energy shortfall as it does a propellant one. Momentum Tether halves it (513).
- **One Load, one pad (Matt, Dec 26; 513).** A Load Pads run places one Load in all, 3 cargo (5 with
  Shipping Efficiency); what doesn't fit goes on to the next pad. The relation he wants: one
  processor keeps two full-size pads busy (20 Loads of 5, 20 days away).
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
  grows per Recreation Dome. Invented numbers (demand's resting level, its swing, cooldowns)
  are config candidates.
- **No benefit tied to the last timeline alone (Matt, Dec 4; 248; game-wide).** No node, talent,
  project or action gives a benefit that depends only on the immediately preceding timeline
  without carrying into later ones as well; any exception is deliberate
  ([principles.md](../principles.md), *Design principles*).
- **Research is potent but costly (Matt, Dec 25; 497).** A player who hasn't invested in science
  chooses what to buy each timeline. So Buy Science and 16 research prices rose, and goods' base
  prices fell ×0.8 (Dec 26; 513: credits came too easily). The numbers are Matt's ([costs.md](../rules/costs.md)).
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
