# Rulings: UI

Part of Matt's standing rulings ([index](../rulings.md): what **locked** and **default** mean).
The story side (quest text, Story cards, quest pictures) is [story-ui.md](story-ui.md), the
right panel and popups [story-popups.md](story-popups.md); art direction and reference looks,
[art.md](art.md); the Menu and cheats, [ui-options.md](ui-options.md).

- **Effect lines, building lines and building card values:** [ui-cards.md](ui-cards.md)
  (split in 289).
- **Nothing upcoming is telegraphed (2026-11-25).** UI for something not yet present stays
  hidden until it appears. The speculator column (Launch Pads' Markets) and the Speculators
  card's market table wait for speculators' first burst in the run (093 default:
  per run), the Adversaries panel and Speculator Analysis for their first arrival in the
  career (the Arbitrage Engine waits for Market Awareness: Matt, 2026-11-26), and side quest 1.a, which names them, starts then too (once 1.5 is
  reached). ATLAS's card and tracker row wait until he is met in the career (307: his
  first notice). Projects never shows a locked card, but for one case (Matt, Dec 21; 437): a
  faction project opened this timeline and under its funding rank shows locked, with its
  ranks sentence ([boredom.md](boredom.md)) and progress, no rate buttons. No player-facing text names timelines before
  the swarm's reveal (1.7): the global projects' section reads "Global" until then.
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
  Each card shows its axis's modifier ×m (Matt, 2026-11-27; 129;
  [boredom.md](boredom.md)), and an output scaled by an axis shows that axis's icon beside it.
  *Columns (Matt, Dec 20; 423; Dec 21, 437):* under its help line (*Panel text*) the top
  section is three columns, one a faction. Always shown: ×m and score (426: no rank, the
  card's numeral is its one place), one "This run" line with the run's net score change, and
  "Effects now" (or its "gives you nothing yet" line). "Show score breakdown", off by
  default, adds the change by source (your funding of it, +; the loss from funding each
  other faction, −) with the per-fund rates and their factors named ("−0.38 per Humanist
  fund (record ×0.76)", Unity when held) and every inline formula, the half-life's included;
  unticked, an effect's formula is on hover. Under the columns, always shown: Focus's share
  and the fade, in years ("halving every 1.6 years": the half-life in days over the game's
  days per year, one decimal). The effect lines are Matt's sentences in
  `panels.json` (2026-12-09; 309). *Default (423, confirmed #15964):* the cards stay under
  the columns with emblem, name, rank, bar, milestone track and career best, their one-line
  effect text moved into the columns; the engine's `view.ideology_effects` and
  `view.ideology_funding` rows (a per-run tally, display only, saved and out of the
  fingerprint); only what the player has seen is named; a change the tally doesn't hold (a
  save from before it) shows as its own row. The emblem is decorative (no alt beside the
  heading). Milestones: [boredom.md](boredom.md) (349's track; 423's hover; 437's lock).
- **Panel text (Matt, 2026-12-04; 242; headers rewritten Dec 20, 415).** Every panel intro
  and help line lives in `content/panels.json` (one row each, `place` says where). Every
  panel's and takeover's header is one row (`PanelHeader`, common.tsx): **Title** · its help
  line, then an optional stat chip, then optional right-side controls. The help line is one
  short full sentence at most (the Menu has none): what the panel is for; nothing the player
  can see for themselves; no formulas or rule jargon (×m, axis, boredom tool). No header
  repeats what the left resource panel or bottom bar shows: the takeovers have no status
  strip, Pause or Close (Esc and the nav tile close them). Stat chips only on Research
  (Science held and rate), Earth Tech (the day's total), the Cortex (free talent points) and
  Achievements (earned/total). Longer rule text is a body line under the header (Ideologies'
  Unity, Commands' Programs hint, Achievements' rules).
- **Dates are years and days (Matt, 2026-11-27; 129).** Every player-facing date shows as
  years + days, 365-day years ("Year 4, day 112"); state stores days. *Default (129):* both
  are 1-based: day count `d` is Year ⌊d/365⌋ + 1, day d mod 365 + 1. **In Act 2 the status
  bar shows the calendar year (Matt, Dec 3; 234):** "2134, day 40", the calendar's year and
  day. **The calendar is one bottom-bar line (Matt, Dec 4; 249):** "Timeline 1 · 2125, day
  354 · Run 5" (no left-column strip; years until arrival left the bar for the Timeline view, Matt,
  Dec 5, 258; the Space screen's countdown overlay keeps them, 355);
  *default:* before the reveal, date and run only.
- **Program slots are letters (2026-11-27; 129).** Slots are A to E everywhere: tabs, hovers,
  loadouts and program text (`load "X" into B`, 360; the parser still takes `into program B`
  and the old number); a slot with no processor shows only its letter. Every card lists resources in the
  left Resources panel's order, land in its panel position (129, parked P2).
- **Project funding (Matt, 2026-11-26; 116).** Holding a funding − or + keeps stepping: after
  ~0.4 s at ~10 steps a second, held past ~1.5 s 5 steps a repeat, past 3 s 10, stopping at 0
  or the cap. A rate fully met shows green; one the stock can't supply reads actual / set
  ("9.2 / 15.9 per day", the actual in red), and "Done in N days" counts the actual rate.
- **Bottom bar and modals (Matt, 2026-11-25).** The status bar's slots have fixed widths
  (Act 1's plain boredom number too, 289), so no value changing width moves the row, and Energy never reads "capped" there. Behind the run
  summary the ended run's last day stays on screen until Continue, a reload included (its state
  is saved with the open summary; 124); the summary's sections read
  "Run N" and "Run N+1 starts with", each start value with its change from the ended run's
  start (green better, red worse; lower boredom growth is better), rounded to the row's
  precision (credits whole, multipliers 2 places): a change that rounds to zero shows nothing. A panel a purchase opens
  (Geopolitical Intelligence's Ideologies) shows at once, paused too.
- **Nav: one layout (Matt, 2026-11-25; 109).** The top-left nav never switches layout: two
  columns of tiles, each a medium icon (24 px) beside its label, in fixed-height rows; Act 1's
  full set fits about the old 3×3 large grid's height. No reserved blank cells (Matt,
  2026-11-26, over 109's default): the open tiles pack from the top in `content/nav.json`'s
  order with no gaps, a panel that opens appears with a short fade and the unread dot; every nav
  dot (unread, pad ready, No cargo) sits inside its tile, right edge, centered on the label,
  side by side when a tile shows more than one. A name the column cuts (1280) has a plain
  title while cut, never when whole (Matt via 398, over 349's no-hover rule in
  [ui-cards.md](ui-cards.md) for that case only). The left column's boredom row reads compact
  ("1.2K / 2K", K from 1,000; a four-digit cap cut its names at 1280), there only: the status
  bar keeps full figures (Matt via 398). The order (Matt, Dec 7; 290, over 124's):
  Buildings, Research, Commands, Programs, Launch Pads, Projects, Adversaries, Ideologies,
  Timeline, Earth Tech, Space, Cortex, Retirement, Achievements, Story, Stats, Menu; hidden
  tiles close up. *(default, 290)* Vault and Dyson go after Cortex and before
  Retirement, still hidden (Meta's tile deleted in 293). Painted icons, no chip glyphs; the Cortex tile's is a stand-in
  (Artificial Cognition's project art) and shows a green dot while a talent point can be spent.
- **Icons (025-027).** One icon module, `web/src/ui/icons.tsx`, over
  `web/src/assets/{chips,nav,horizon}/`, so a new style swaps files only. Painterly nav icons
  (24 px beside the label, one nav layout above); the earthlight horizon; chip icons (color
  square, knocked-out glyph, name as tooltip) for every resource and ideology axis,
  everywhere they appear.
- **Scope icons (2026-11-25).** A small corner icon on any card whose effect survives a
  retirement (projects and side-quest rewards; research has its own kept chip, below): **Legacy** survives a
  retirement, **Eternal** survives everything. Run-only things have none. Before the swarm's
  reveal every durable thing shows Legacy; Eternal appears only after it (the difference needs
  timelines to explain). Hovering gives one line ("Kept when you retire."). The engine's view
  says which (`keep`); `ScopeIcon` in `icons.tsx`. *Default (099):* placeholder glyphs ◆ and ∞
  on the amber accent; the icon shows done or not; a side quest with no reward of its own would have none (none does today).
  *Projects (Matt, 352):* no Legacy icon (every project outlasts a retirement); a
  `forever` one shows Eternal ("Kept across timelines.") from the reveal.
- **Kept research (Matt, 2026-11-28; 140).** Kept (legacy) research stands out: a gold left
  edge, a faint gold tint, and a small gold **∞** chip where ✓ Done sits, reading "✓ ∞ Kept"
  once bought; hovering it: "Kept forever: bought once for the whole career." The Research
  header is never replaced whole: it keeps "Spend science on blueprints and methods;" and only
  its second half changes, from "research resets each run." to "<project> will preserve
  research between runs this timeline." once a completed project keeps research, both named
  when two do (Matt, Dec 20; 429, 431). (Matt, Dec 4; message 8082: research lasts a run
  or forever; Dec 11, 336: the "∞ Kept research lasts forever" half cut, the chip's own hover
  explains it). It replaces the ◆
  scope icon on research cards (projects and Story keep theirs: default, 140). No kept
  item's description repeats it ("Bought once for the whole career" dropped).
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
  can't launch for lack of propellant, the Launch Pad building card turns yellow and the
  Launch Pads nav tile shows a yellow dot, both with the hover "N pads full, need propellant
  to launch"; back to normal once propellant covers a launch or no pad is full.
- **Chip colors (028, default).** Chip colors stay TS maps in `icons.tsx` (the chip needs
  the hex for its ink choice; one per both themes); only axis and adversary text colors are
  CSS tokens.
- **Mock views** (the Cortex mock, real since 223; Earth Tech, real since 224; the Timeline, real since 243; the space battle's mock, deleted in 372):
  [ui-views.md](ui-views.md). View specs: [Timeline](../ui/timeline.md),
  [Earth Tech](../ui/earth-tech.md); the battle's: [battle](../ui/battle.md).
- **The Menu (Options before 396) and cheats**: [ui-options.md](ui-options.md) (split in 375).
- **Stats (Matt, Dec 14; 368).** Each resource's breakdown opens with a bold, ruled-off Net
  row (its sources summed, last day and average); Career labels carry no qualifiers, "Years
  played" in years; the four bests sit in their own section, "Career bests (Act 2 runs)",
  the qualifier in the heading only (Matt via 398's prompt: Act 1's run sets no record); Active modifiers list each source and its own share under the total (one
  source on the same line), percents to at most one place.
- **The autoplayer toolbar (Matt, 2026-11-28; 158):** [sim-debug.md](sim-debug.md), *The live autoplayer*.
- **Screenshots stay out of git (2026-11-22; changed 2026-12-04, 245, and 2026-12-08, 298).**
  Screenshots are for the executor's own checks (Matt looks at the game directly): taken only
  when needed and kept in `C:\Code\gdrive-sync\helium-hustle\screenshots\<item>\`, one
  subfolder per item; only those a write-up needs are committed to the item's results folder.
  Files already tracked stay (CLAUDE.md).
