# Rulings: the nav, icons and kept marks

Part of Matt's standing rulings ([index](../rulings.md): what **locked** and **default** mean).
Split from [ui.md](ui.md) in 440. The rest of the UI rulings are there.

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
  tiles close up. Painted icons, no chip glyphs; the Cortex tile's is a stand-in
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
  `forever` one shows Eternal ("Once you finish this project, it stays finished in every later timeline.") from the reveal, and until
  it is finished its card says that a timeline's end loses what was paid in (Matt, Dec 29; 558).
- **Kept research (Matt, 2026-11-28; 140).** Kept (legacy) research stands out: a gold left
  edge, a faint gold tint, and a small gold **∞** chip where ✓ Done sits, reading "✓ ∞ Kept"
  once bought; hovering it: "Kept forever: bought once for the whole career." The Research
  header is never replaced whole: it keeps "Spend science on blueprints and methods;" and only
  its second half changes, from "research resets each run." to "<project> will preserve
  research between runs this timeline." once a completed project keeps research, both named
  when two do (Matt, Dec 20; 429, 431; since 486 only the Blueprint Archive keeps any). (Matt, Dec 4, message 8082; how long research lasts:
  [game.md](game.md), *Research*; Dec 11, 336: the "∞ Kept research lasts forever" half cut, the chip's own hover
  explains it). It replaces the ◆
  scope icon on research cards (projects and Story keep theirs: default, 140). No kept
  item's description repeats it ("Bought once for the whole career" dropped). **Research a side quest
  keeps (Matt, Dec 31; 642)**, Geopolitical Intelligence and Threat Forecasting, is marked the same once it
  is kept. *Default (642):* before that its card has no mark, since buying it lasts one run and no card
  says how a research comes to be kept. Only the ∞ of a card not bought yet has the hover line: a kept item's
  card shows only inside a program line's hover card, and "bought once" isn't true of these two.
- **Chip colors (028, default).** Chip colors stay TS maps in `icons.tsx` (the chip needs
  the hex for its ink choice; one per both themes); only axis and adversary text colors are
  CSS tokens.
