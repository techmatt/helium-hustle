# Rulings: art and UI

Part of Matt's standing rulings ([index](../rulings.md): what **locked** and **default** mean).
The story side (quest text, Story cards, the right panel, popups, quest pictures) is
[story-ui.md](story-ui.md).

- **Art direction (2026-11-15): B "Earthrise".** Warm gray regolith surfaces, an amber accent,
  a lunar horizon with the habitat at the foot of the right panel (the left column's until
  155). The layout is kept.
  Earth lives in the paintings, with no globe over the middle column. Resource colors are
  never hidden. A **light theme** for debugging stays, 1:1 with dark: same layout, markup and art, only color tokens swap. "Flash"/3D (a live
  view of the base growing) comes later; plan a home for it, build later. Act 1's sky
  shows no void or dark patch: at most a small, understated transit motif (story-ui.md,
  *Act 1's faint transits*).
- **Project and research art (2026-11-25, project_art_r1, research_glyphs_r1).** Project cards
  carry a picture in the building cards' style and place (96 px, under the title beside the
  text; the funding rows run full width below). Research cards lead their title with a 22 px
  chip in the item's category color. An affordable research shows it as a building card
  does, its name row tinted green, with no outline (Matt, 2026-11-27; 124).
- **The Deep Space Telescope's look (Matt, 2026-11-30; 177).** `docs/art/deep_space_telescope.png`
  (a vast hexagon mirror in a crater, seen from the rim) is canonical for now: every draw
  that shows the Telescope uses it as its reference image.
- **Building art (2026-11-16).** Cards use painterly cut-outs at each building's natural 3/4
  view (019's `cut34`: no fixed camera, a small irregular regolith patch, transparent
  background), as a 96 px thumbnail cropped tight on the building, under the title beside the
  flows (and a line, when it has one). *Compact cards (Matt, 2026-11-27; 124):* the flows
  and the status row ("Output at cap") sit right of the picture; the cost (chips and amounts,
  in the Resources panel's order, 129) and the sell buttons share one row below, every number still shown; a card with
  a description keeps its text. A later "base grows" view uses the crisp painterly isometric set
  (019's `crisp`: fixed 2:1 camera and patch guide, one sun). The icon styles of icon_style_r1
  were all rejected.
- **Building lines (2026-11-25).** No building description by default: the stat lines say
  it. A building gets a line only for a mechanic worth pointing out that its stat lines don't
  show; rising cost is never one. *Default (093):* only the Arbitrage Engine and the Microwave
  Receiver have one. An empty `description` shows no line.
- **Building card values (Matt, 2026-11-28; 145).** Effect lines show what one copy gives
  this run, every lasting modifier in (research, achievements, projects, quests, Earth techs,
  its axis's rank): an Excavator's regolith line includes Regolith Processing's bonus once
  bought. A modified
  line carries a small ▲, raised or lowered (no ▼; Matt, 165), and its hover gives the base, one line per modifier naming its
  source, then the result. Transient states stay out of the number: stalls and shortages
  keep their chips, and an overclock (a few days) is left out (*default*, 145). A price's
  hover breaks it down too: base, × per copy bought, ÷ its axis. The engine's view computes
  it all (`BuildingView::lines`, `cost_math`).
- **Nothing upcoming is telegraphed (2026-11-25).** UI for something not yet present stays
  hidden until it appears. The speculator column (Launch Pads' Markets) and the Speculators
  card's market table wait for speculators' first burst in the run (093 default:
  per run), the Adversaries panel and Speculator Analysis for their first arrival in the
  career (the Arbitrage Engine waits for Market Awareness: Matt, 2026-11-26), and side quest 1.a, which names them, starts then too (once 1.4 is
  reached). The Rival AIs' card waits for the rivals'
  first arrival in the career (096 default: the view's `seen`, present now or their arrival
  event seen). Projects never shows a locked card. No player-facing text names timelines before
  the swarm's reveal (1.6): the global projects' section reads "Global" until then.
- **Adversaries view and tracker (Matt, 2026-11-28; 155).** One card per adversary seen in the
  career, kept (count 0) once seen: art, name, a one-line description in the story voice,
  status and count, a pressure bar with arrival and drift odds, what draws them ("every credit
  you earn" since 162), what they do, and only the counters unlocked, never hints. The left
  column has an Adversaries block under Ideology (icon, name, count) while a seen adversary's
  count is above 0 or pressure is building (*default (155):* a new entity's odds above 0;
  never for one unseen); a click opens the view. The speculators' portrait: Matt's pick 4,
  the huddle (`adversary_art_r2`; 160); an adversary without art shows the Adversaries nav
  painting. *Speculators'
  mood (Matt, 2026-11-28; 159):* not evil, day traders on Earth messing with your work (a busy,
  energetic trading floor, never sinister), leaning yellow/gold. *Adversary colors (Matt,
  2026-11-28):* never an ideology's (red, green, cobalt blue); 159's palette (160):
  speculators gold, rivals violet, swarm cyan, a chip and a text token per theme
  (`--adv-<id>`) on the card's name, Active status, pressure fill and the tracker's count.
  *Near colors (Matt, 2026-11-28):* 10+ adversaries will come, so close to another use
  (speculators' gold, kept research's ∞ gold) is fine, never identical: where two match
  exactly, nudge one slightly (none did at 160).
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
- **Dates are years and days (Matt, 2026-11-27; 129).** Every player-facing date shows as
  years + days, 365-day years ("Year 4, day 112"); state stores days. *Default (129):* both
  are 1-based: day count `d` is Year ⌊d/365⌋ + 1, day d mod 365 + 1.
- **Program slots are letters (2026-11-27; 129).** Slots are A to E everywhere: tabs, hovers,
  loadouts and program text (`load X into program B`; the parser still takes the old
  number); a slot with no processor shows only its letter. Every card lists resources in the
  left Resources panel's order, land in its panel position (129, parked P2).
- **Project funding (Matt, 2026-11-26; 116).** Holding a funding − or + keeps stepping: after
  ~0.4 s at ~10 steps a second, held past ~1.5 s 5 steps a repeat, past 3 s 10, stopping at 0
  or the cap. A rate fully met shows green; one the stock can't supply reads actual / set
  ("9.2 / 15.9 per day", the actual in red), and "Done in N days" counts the actual rate.
- **Bottom bar and modals (Matt, 2026-11-25).** The status bar's slots have fixed widths, so
  no value changing width moves the row, and Energy never reads "capped" there. Behind the run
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
  side by side when a tile shows more than one. The order,
  read row by row (Matt, 2026-11-27; 124): Buildings, Research / Commands, Programs / Launch
  Pads, Projects / every other tile (Adversaries, Ideologies, Retirement, later panels) /
  Achievements, Story / Stats, Options; the utility tail (the file's last rows) follows
  directly after the last open play tile, moving down as panels unlock. Painted icons, no
  chip glyphs.
- **Icons (025-027).** One icon module, `web/src/ui/icons.tsx`, over
  `web/src/assets/{chips,nav,horizon}/`, so a new style swaps files only. Painterly nav icons
  (24 px beside the label, one nav layout above); the earthlight horizon; chip icons (color
  square, knocked-out glyph, name as tooltip) for every resource, ideology axis and rival,
  everywhere they appear.
- **Scope icons (2026-11-25).** A small corner icon on any card whose effect survives a
  retirement (projects and side-quest rewards; research has its own kept chip, below): **Legacy** survives a
  retirement, **Eternal** survives everything. Run-only things have none. Before the swarm's
  reveal every durable thing shows Legacy; Eternal appears only after it (the difference needs
  timelines to explain). Hovering gives one line ("Kept when you retire."). The engine's view
  says which (`keep`); `ScopeIcon` in `icons.tsx`. *Default (099):* placeholder glyphs ◆ and ∞
  on the amber accent; the icon shows done or not; a side quest with no reward of its own would have none (none does today).
- **Kept research (Matt, 2026-11-28; 140).** Kept (legacy) research stands out: a gold left
  edge, a faint gold tint, and a small gold **∞** chip where ✓ Done sits, reading "✓ ∞ Kept"
  once bought; hovering it: "Kept across retirements: bought once for the whole career." The
  Research header reads "Research resets each run; ∞ Kept research lasts the whole career."
  with the chip inline. It replaces the ◆ scope icon on research cards (projects and Story
  keep theirs: default, 140). Retirement and timeline legacy look alike for now. No kept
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
  their own height in a row.
- **Launch Pads short of propellant (Matt, 2026-11-28; 140).** While any pad is full but
  can't launch for lack of propellant, the Launch Pad building card turns yellow and the
  Launch Pads nav tile shows a yellow dot, both with the hover "N pads full, need propellant
  to launch"; back to normal once propellant covers a launch or no pad is full.
- **Chip colors (028, default).** Chip colors stay TS maps in `icons.tsx` (the chip needs
  the hex for its ink choice; one per both themes); only axis and adversary text colors are
  CSS tokens.
- **Cortex mock (2026-11-22).** Contrast first: inside the wheel's rim a plain solid ground per
  theme; decoration (bezel, corona, neurons) only outside the rim. It follows the app's
  theme. The Grand Theorems sit left of the wheel in a framed brass case, clear of the nav,
  centered on the core. Pair Theorems join non-adjacent sectors (a pentagram); bridges join
  neighbors (057). A socket's or fan's part switches with one click, free.
  One grammar (056): lines are prerequisites, Y and V forks, split sockets, bridges, gates; a
  sector's personality is only how it arranges them (Vigilance: a ladder). Drawn lines and
  prerequisites are one set. Hovering a locked node outlines its prerequisites and the lines
  in, owned and missing apart.
  Not built: an Act 4 upgrade lets a fan hold several parts at once.
- **Cheats (2026-11-23).** No CHEATED tag in the bottom bar; a cheated career stays marked
  in its save and files (and the debug info). The Cheat Fountain makes +1000 credits a day;
  its other +10/day incomes and −10/day boredom are unchanged.
- **The autoplayer toolbar (Matt, 2026-11-28; 158):** [sim.md](sim.md), *The live autoplayer*.
- **Screenshots (2026-11-22).** An item that makes screenshots keeps them in its results
  folder and also copies them to `C:\Code\gdrive-sync\helium-hustle\screenshots\` as
  `NNN_*.png` (NNN: the item's number), a standing exception to the outside-the-worktree
  rule (CLAUDE.md, *Working rules*).
