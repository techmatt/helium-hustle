# Rulings: UI

Part of Matt's standing rulings ([index](../rulings.md): what **locked** and **default** mean).
The story side (quest text, Story cards, quest pictures) is [story-ui.md](story-ui.md), the
right panel and popups [story-popups.md](story-popups.md); art direction and reference looks,
[art.md](art.md); the Menu and cheats, [ui-options.md](ui-options.md). Where everything sits on
the screen: [web/SCREEN.md](../../web/SCREEN.md).

- **Effect lines, building lines and building card values:** [ui-cards.md](ui-cards.md)
  (split in 289).
- **Nothing upcoming is telegraphed (2026-11-25).** UI for something not yet present stays
  hidden until it appears. The speculator column (Launch Pads' Markets) and the Speculators
  card's market table wait for the first speculator wave of the run (093 default:
  per run), the Adversaries panel for the career's first adversary (a speculator wave, or ATLAS), Speculator Analysis for
  the run's (the Arbitrage Engine waits for Market Awareness: Matt, 2026-11-26). ATLAS's card and tracker row wait until he is met in the career (307: his
  first notice). Projects never shows a locked card, but for one case (Matt, Dec 21; 437): a
  faction project opened this timeline and under its funding rank shows locked, with its
  ranks sentence ([ideology.md](ideology.md)) and progress, no rate buttons. No player-facing text names timelines before
  the swarm's reveal (Deep Space Telescope): the global projects' section reads "Global" until then.
- **Adversaries view and tracker (Matt, 2026-11-28; 155):** [ui-adversaries.md](ui-adversaries.md)
  (split in 362).
- **Hide completed (Matt, 2026-11-25).** Research and Projects each have a "Hide completed"
  checkbox at the top (bought research; finished one-off projects), remembered per browser
  (`localStorage`), not in the save. Something completed while the
  view is open stays shown until the player leaves the view. *Default (104):* Projects starts
  ticked (096's no finished one-offs), Research unticked.
- **Ideologies view (Matt, 2026-11-26; 117).** The three axes carry gravitas: each a bold card
  with its emblem filling a 160 px left-edge slot, its name centered in its color, a large
  rank numeral and a full-width rank bar. Emblems (Matt's picks, 2026-11-26; 119, picker
  `ideology_emblems_r1`): Humanist the garden dome, Rationalist the archive (kept in round 2),
  Nationalist three armored interceptors over a fortified pad (Matt, 2026-11-28; 157, picker
  `ideology_art_r2`) (`web/src/assets/ideology/`); an axis with no file shows its chip at 112 px.
  A figure an axis's boredom tool gives shows that axis's icon beside it.
  *Columns (Matt, Dec 20; 423; Dec 21, 437):* under its help line (*Panel text*) the top
  section is three columns, one a faction. Always shown: rank and score ("Rank 5 · score 510"; Matt, 515: no bare
  multiplier anywhere on the page, each effect a plain line with its own number and what it applies to; Matt, 522: a
  boredom tool's line gives what one Dome, Dream or Theorize does now, at any rank, once the career has ever
  unlocked it, its hover how that is made up), one "This run" line with the run's net score change, and
  "Effects now" (or its "gives you nothing yet" line). "Show score breakdown", off by
  default, adds the change by source (your funding of it, +; the loss from funding each
  other faction, −) with the per-fund rates and their factors named ("−0.43 per Humanist
  fund (record: 15% less)", Unity when held) and every inline formula, the half-life's included;
  unticked, an effect's formula is on hover. Under the columns, always shown:
  the fade, in years ("halving every N years": the half-life in days over the game's
  days per year, one decimal), and the least score a run starts with (548). The effect lines are Matt's sentences in
  `panels.json` (2026-12-09; 309). *Default (423, confirmed #15964):* the cards stay under
  the columns with emblem, name, rank, bar, milestone track and career best, their one-line
  effect text moved into the columns; the engine's `view.ideology_effects` and
  `view.ideology_funding` rows (a per-run tally, display only, saved and out of the
  fingerprint); only what the player has seen is named. The emblem is decorative (no alt beside the
  heading). Milestones: [ideology.md](ideology.md) (349's track; 423's hover; 437's lock).
- **Panel text (Matt, 2026-12-04; 242; headers rewritten Dec 20, 415).** Every panel intro
  and help line lives in `content/panels.json` (one row each, `place` says where). Every
  panel's and takeover's header is one row (`PanelHeader`, common.tsx): **Title** · its help
  line, then an optional stat chip, then optional right-side controls. The help line is one
  short full sentence at most (the Menu has none), worded by [text-rules.md](../text-rules.md)
  (rules 15 and 18). Since 502 the page's hovers, notices and status sentences are rows there too, and since 523 (Matt, Dec 27) its other phrases ([extending.md](../extending.md) says what stays in a component). No header
  repeats what the left resource panel or bottom bar shows: the takeovers have no status
  strip, Pause or Close (Esc and the nav tile close them). Stat chips only on Research
  (Science held and rate), Earth Tech (the day's total), the Cortex (free talent points) and
  Achievements (earned/total). Longer rule text is a body line under the header (Ideologies'
  Unity, Commands' Programs hint, Achievements' rules).
- **Dates are years and days (Matt, 2026-11-27; 129).** Every player-facing date shows as
  years + days, 365-day years ("Year 4, day 112"); state stores days. *Default (129):* both
  are 1-based: day count `d` is Year ⌊d/365⌋ + 1, day d mod 365 + 1. **In Act 2 dates
  are the calendar's (Matt, Dec 3; 234):** "2134, day 40", its year and day. **The calendar is one bottom-bar line (Matt, Dec 4; 249; the uptime in, the day of the year
  out, Matt, Dec 21; 445):** "Timeline 4 · 2124 · Run 2 · Uptime: 9 years, 113 days", its hover
  the full date and the uptime in days (no left-column strip; years until arrival left the bar for
  the Timeline view, Matt, Dec 5, 258; the Space screen's countdown overlay keeps them, 355).
  *Defaults:* before the reveal "Year 2 · Run 1 · Uptime: 1 year, 39 days"; under 1600 px the
  uptime is short ("9y 113d") in a Sandbox run, gives its place to "retire now: back online" with
  the autoplayer's toolbar on.
- **A run's length is its uptime (Matt, Dec 21; 445):** years and days in one format
  (`uptimeText`), days only in a first year, the days in its hover; the count is the one a
  program's `run day` reads (the days finished, so a run's first day is 0). On the bar, the
  Retirement view (Uptime, Longest run), the retirement summary (Longest run and, its run's
  first row, Uptime, the two alike after a record run: Matt, Dec 23; 475), Stats and the Timeline view's
  runs. Calendar dates and program readings keep theirs; *defaults:* so do the hands-free marker and the
  achievements' progress (days).
- **Program slots are letters (2026-11-27; 129).** Slots are A to E everywhere: tabs, hovers,
  loadouts and program text (`load "X" into B`, 360; a number reads too, `into 2`); a slot with no processor shows only its letter. Every card lists resources in the
  left Resources panel's order, land in its panel position (129, parked P2).
- **Project funding (Matt, 2026-11-26; 116).** Holding a funding − or + keeps stepping: after
  ~0.4 s at ~10 steps a second, held past ~1.5 s 5 steps a repeat, past 3 s 10, stopping at 0
  or the cap. A rate fully met shows green; one the stock can't supply reads actual / set
  ("9.2 / 15.9 per day", the actual in red), and "Done in N days" counts the actual rate.
- **Bottom bar and modals (Matt, 2026-11-25).** The status bar's slots have fixed widths
  (Act 1's plain boredom number too, 289), so no value changing width moves the row; Energy at its cap reads "+7 CAP" there, with Resources' hover (Matt, Dec 24; 496). Behind the run
  summary the ended run's last day stays on screen until Continue, a reload included (its state
  is saved with the open summary; 124); the summary's sections read
  "Run N" and "Run N+1 starts with", each start value with its change from the ended run's
  start (green better, red worse; lower boredom growth is better), rounded to the row's
  precision (credits whole, multipliers 2 places): a change that rounds to zero shows nothing. A panel a purchase opens
  (Geopolitical Intelligence's Ideologies) shows at once, paused too.
- **The nav, icons, scope icons, kept research and chip colors:** [ui-nav.md](ui-nav.md)
  (split in 440).
- **Buildings sections (Matt, 2026-11-28; 140).** Core, then **Capacity** (Battery, Storage
  Depot, Recreation Dome with its Nationalist tag; the former Storage), then the rest in
  content order. The order is the UI's; the rows keep their content order. *Packed by fit
  (Matt, 2026-11-28; 144):* one flow; a section joins the row before it when all its cards
  fit in the columns left there, else starts a row of its own, and sections sharing a row
  share one header ("Core · Capacity"), whose fold folds them all. The real row width
  decides (a narrower window splits sooner), no fixed pairs or thresholds; a section wider
  than a row stands alone (default). A section's size is what the run has unlocked in it,
  so the layout only grows in a run (selling never re-merges) and a new run starts packed;
  display memory only, rebuilt after a reload (default). A row split off (by an unlock, or a
  narrower window) fades in; a fold holds while rows re-pack. Short header bars; cards keep
  their own height in a row. **The Land banner** atop the view shows free land and land
  owned in all, "Land 12 free · 45 owned" (Matt, Dec 17; 391), owned being
  `economy::land_owned` (free plus land under bought copies; `buy land up to N`'s and ATLAS's
  count).
- **Launch Pads short of propellant (Matt, 2026-11-28; 140).** While any pad is full but
  can't launch for lack of propellant or (405) energy, the Launch Pad building card turns yellow and the
  Launch Pads nav tile shows a yellow dot, both with the hover "N pads full, short of propellant
  or energy"; back to normal once both cover a launch or no pad is full.
- **The Cortex, Timeline, Earth Tech, Space and battle views**:
  [ui-views.md](ui-views.md). View specs: [Timeline](../ui/timeline.md),
  [Earth Tech](../ui/earth-tech.md); the battle's: [battle](../ui/battle.md).
- **The Menu (Options before 396) and cheats**: [ui-options.md](ui-options.md) (split in 375).
- **Stats (Matt, Dec 14; 368).** A breakdown's empty cell reads a muted 0, never blank, and one too small to show "<0.1" (Matt, Dec 30; 606). Each resource's breakdown opens with a bold, ruled-off Net
  row (its sources summed, last day and average; Matt, Dec 24, 496: before the cap cuts it, as the
  Resources list's rate; what the cap threw away is a gray, unsigned "At cap, lost" row under it).
  Energy's lists its users as they are paid, programs first, under a line that says so (Matt, Dec 30, 604).
  *Rows (Matt, Dec 31; 641), in the Resources list too:* each opens the card of what it names, none where there is none; a "Short"
  line keeps its own. A building's gives its count: "Fabricator ×2 (1 off)", ×1 and ×0 too. No row wraps for its count.
  Active modifiers list each source and its own share under the total (one
  source on the same line), percents to at most one place.
- **The Stats page's layout (Matt, Dec 27; 535).** Laid out as Retirement is, with no art, each figure
  close to its label. Top down: this run's tiles, Retirement's own component (`RunTiles.tsx`), with base
  boredom growth and its phase as a seventh, no fold; Boredom in one card beside them (this run, last day,
  average; a row a source, the net, the current total); a card a resource, packed by height into columns
  that leave no hole (`Packed.tsx`), **every source listed, none behind a "more"**; Runs compared, one
  table (this run, the timeline's best, its total so far) in place of 368's and 398's Career and Career
  bests; Active modifiers in two or three columns of cards by what they affect, then Project rewards alike.
  A modifier's line is its effect and its source, never one thing twice. A column with nothing yet
  says so in words, never 0. *Facts:* a fall resets every compared figure and the count of retirements;
  only the longest run outlasts it, so that has its own tile, "kept across timelines". *Defaults (535):* the
  best is per figure, over the timeline's finished runs, leaving out Act 1's and any with over one Sandbox day, while
  the total counts Act 1's; no Runs compared before the calendar is revealed; the peak has no total; a
  source whose name is only its effect goes by where it is from ("Industry
  track upgrade"); packed cards stay put until a real hole opens.
- **The autoplayer toolbar (Matt, 2026-11-28; 158):** [sim-debug.md](sim-debug.md), *The live autoplayer*.
- **Screenshots stay out of git (2026-11-22; changed 2026-12-04, 245, 2026-12-08, 298,
  2026-12-22, 453, 2026-12-27, 518, and 2026-12-29, 580).**
  Screenshots are for the executor's own checks (Matt looks at the game directly): taken only
  when needed and kept in the item's `out/<item>/`, never the synced folder. None is committed, for a
  write-up either: it says in words what a picture showed. Ones Matt asks for go in
  `C:\Code\gdrive-sync\helium-hustle\screenshots\<item>\`.
  Matt's feedback screenshots reach an executor in `references/feedback/`, git-ignored; the
  once-tracked ones are in the synced screenshots folder's `feedback\` (453).
  *The guard (580):* git tracks images only in `web/src/assets/` (what ships) and `docs/art/` (the
  reference looks). `.gitignore` ignores them everywhere else, and a fast test
  (`no_image_is_tracked_outside_its_folders`, hh-core) fails on one added by force. The one way past
  it is an entry in `scripts/image_exceptions.json`, the exact path and why. An art round's reference
  pictures sit in `art/<round>/refs/`, on the Drive.
