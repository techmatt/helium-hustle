# 302: help cards

One styled hover card for the whole game (`web/src/ui/HelpCard.tsx`), in place of the
browser's gray tooltip, for resources, nav tiles, terms and most number hovers.

- **Text:** `content/panels.json` rows `resource_help.<id>` (Boredom: `boredom` in Act 1,
  `boredom_capped` once it has a cap), `nav_help.<id>`, `term_help.<id>`, exactly as Matt
  wrote them. `panels.json` sits outside the content hash, so no golden constant moved and no
  rules revision. `scripts/prose.py` exports them (`content/prose.md`, Panels).
- **Icon rows:** the engine's `View::help` (`crates/hh-core/src/view/help.rs`), from content
  data: made by (producing buildings and commands; Buy Land; Launch Pads for credits), used
  for (costs and upkeep of buildings and commands, Buy Land for credits, research for
  science, project costs, the pads for traded goods and propellant, Programs, Earth Tech and
  the Cortex for processors, Earth Tech and Insight), stored in (`store` effects); a
  command counts as it runs now (`programs::flows`, `flat_boredom`: research overrides and
  project rewards in); Boredom's raised by (each day once
  Burnout starts growth, commands adding boredom), eased by (relief commands, Dream relief
  buildings, rate-cutting research), cap from (boredom `store` buildings, the Cortex once a
  talent adds to the cap; only while there is a cap). A row names only shown buildings and
  commands, research and projects only in an open panel, tiles only shown ones; more than
  three fold to kinds; an empty row is left out (amendment #10198).
- **Tiles' "Now" row:** what the tile's dots say (`padState.ts`'s `tileFlags`/`tileNow`, the
  same flags the dots draw from).
- **Checks:** engine tests `tests/help.rs` (every listed text exists; a fresh game's cards and
  a scripted game's, every 25 days to day 1,000, name only met things; Boredom's cap row);
  web unit checks for placement and the Now row; the browser check `cards.mjs`
  ([results.txt](results.txt): 57 ok, fresh game and Act 2's checkpoint, both themes).
- **Nested hovers:** the card opens for the nearest element with one, unless a nearer one
  keeps the browser's tooltip (a `title`, an icon's `<title>`): then only that shows, as
  before. A building card's Sell or "+" opens its own card, not the building's.
- **Buttons:** their hovers are cards too, disabled ones included (current Chromium sends a
  disabled button mouse events; checked). A symbol button ("−", "+", "×", "⇤/⇥", the speed
  buttons) keeps its old title as its `aria-label` (`buttonTip`), since that was its only
  name; a button with words keeps them as its name and gets the card as its description.

## The texts against the rules on main

Every text was checked against `docs/rules/` and content: none states something false.
Close calls, shipped as written: Land's "almost every building" (only the Lava-Tube Vault
takes none); Achievements' "each row you finish" (a row pays with one entry missing,
`row_missing_allowed` 1); Research's "most research lasts until you retire" (Kept research
lasts forever, the rest a run).

## Left as the browser's tooltip

- Ideology axis chips (an icon's `<title>`, its name; not a resource).
- `<option>` hovers (Autoplay's programs, Options' scenarios): a native dropdown; the
  program editor's number fields (`NumberField`'s input).
- The gray "Something new" dot on a tile (it sits inside the tile's card).
- The Cortex grid: its node card is its own (`cx-tip`); a node's sector stud keeps its title.
- Component `title` props that are headings, not hovers (Section, Card, TextCard, Head).
