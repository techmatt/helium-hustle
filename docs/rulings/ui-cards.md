# Rulings: cards, effect lines and help cards

Part of Matt's standing rulings ([index](../rulings.md): what **locked** and **default** mean).
Split from [ui.md](ui.md) in 289. The rest of the UI rulings are there.

- **Effect lines (Matt, 2026-12-07; 289).** Any card whose effect changes a command, a building
  or a system (a building, research, a project, an Earth Tech row or pick, a Cortex talent)
  shows it as lines: a target ("Dream upgrade (per garden)", "Fabricator upgrade", "New power
  plants", "Opens command"; a research card also lists the projects and research it opens,
  429) and then items of an icon and a number ("−0.4 Boredom", "+50%
  Circuit Boards", "+2,000 Credits each", "Buy Power"). The lines are generated from the
  content's effect data by one shared renderer (the engine's `view/effects.rs` builds them,
  `web/src/ui/effectLines.tsx` draws them), never typed into a description; an effect kind
  the renderer can't draw fails a check (the test `every_effect_in_content_renders`). A
  description the lines make redundant goes. Prose stays only for what lines can't say: conditions and story (the cards still carrying
  it are listed in 289's report). A building's per-copy item is its current value, bonuses
  in, with the math on hover; the target's own card shows its total with every upgrade in,
  each source on hover (Dream's relief counts the Gardens built).
- **No duplicate effect sentences (Matt, Dec 20; 421).** Wording:
  [text-rules.md](../text-rules.md), rules 12 (descriptions only: Matt, Dec 26; 504) and 13. *Default (421):* where part of a sentence is
  unprinted, that part stays, unless every such card could say it (the Axiom upgrades' "lasts until the timeline ends" went: Matt, Dec 26; 510).
- **Building lines (2026-11-25; 289).** No building description by default: the stat and
  effect lines say it. *Since 289* prose stays only for flavor no line carries (the Mass
  Driver's "no pads"; 291 cut the Meditation Garden's, Matt's ask); the Arbitrage Engine's
  mechanics are effect lines. An empty `description` shows no line.
- **Project cards (Matt, Dec 11; 334).** A project card uses the building card's layout (the
  Data Center card is right): picture and effect lines on top, the description full width
  below, then the funding rows full width, every button inside the card. Its effect lines
  read as full sentences ("Blueprints research you bought earlier this timeline costs 20% less.", not
  "−20% Cost of Blueprints research bought earlier this timeline"), still generated from content's effect
  data (`EffectGroup.sentence`; the test `every_project_effect_but_production_reads_as_a_sentence`);
  what a project makes a day (`produce_per_day`) reads instead as a building's production line, icon and
  "+2 Science/day" (Matt, Dec 24; 495). Hover
  cards stay within the viewport (flip or shift). *Default (334, staging question
  unanswered):* sentences on every project card (panel, Saga, hover: one component); other
  cards keep the lines above; the Ships group's compact cards keep no effect lines.
- **Ship cards have pictures (Matt, Dec 23; 480).** Every Ships-group card (the six ship types
  and AEGIS) shows its ship in the usual place and size (96 px, whole, never cropped), from
  the Space screen's own art (`web/src/assets/space/<class>.webp`, one file a ship, never
  copied), so a ship looks the same on both screens. AEGIS's own card cut-out (the same
  phoenix, smaller in its frame, its flames faint on light) went for the Space one. *Defaults (480, staging questions unanswered):* the card
  is compact wherever it is drawn, the program instruction list's hover included; long, thin
  ships (Cutter, Ranger) stay level, as on the Space screen.
- **Building card values (Matt, 2026-11-28; 145).** Effect lines show what one copy gives
  this run, every lasting modifier in (research, achievements, projects, quests, Earth Tech,
  its axis's rank): an Excavator's regolith line includes Regolith Processing's bonus once
  bought. A modified line carries a small ▲, raised or lowered (no ▼; Matt, 165), and its
  hover gives the base, one line per modifier naming its source, then the result. Transient
  states stay out of the number: stalls and shortages keep their chips, and an overclock (a
  few days) is left out (*default*, 145). A price's hover breaks it down too: base, × per
  copy counted, × a talent's cut (Lean grid's), + a research surcharge (Grid Recalibration's, 289). The engine's
  view computes it all (`BuildingView::lines`, `cost_math`, `effects`).

- **Cards show what is really paid (Matt, Dec 24; 489).** A command's credits, the Power Export
  Treaty's and a building's show every credit bonus and the credits record in, the factors on
  hover; Fund's card its real gain and losses; Promote's the points of demand one run adds today
  (its breakdown once Market Awareness is researched); land's price has a building price's hover.
- **Launch Pads' layout (Matt, Dec 26; 503).** Pads first (the Mass Driver right after them),
  then Markets, then Loading priority, the goods in order on one row with a button each way. A
  pad's card says what a launch uses in one gray line; once the pad is full, what is short turns
  red, on hand against needed. A part-loaded pad also says what it would pay full at today's
  price. What one Load places in all is in the cargo bar's hover, and a launch's propellant,
  energy and return days each have their math in theirs (513). Every status label starts with a
  capital. *Default (503):* its cards give up a few pixels of the shared width (290, down to 275)
  only where that keeps two side by side, as at 1280 wide with a scrollbar.
- **Launch Pads' Markets table (Matt, Dec 24; 489)** has a row a good and multiplies out what one
  unit pays: base price × demand (its tier until Market Awareness) × what the speculators leave ×
  bonuses, each factor's parts on hover. Few digits (Matt, Dec 24; 495): demand and what one unit pays to
  one decimal, the two factors to two places; the hovers keep theirs. *Default:* what one unit pays shows from the start, as a
  pad's "Would pay" does.
- **The Retirement panel lists what the next base starts with (Matt, Dec 24; 489),** "Your next base
  will start with…": every resource, building, research, score and program, each part by its source.
  Each building, research and the startup program hovers to its own card (Matt, Dec 27; 535).
- **The Retirement page's layout (Matt, Dec 26; 514).** Everything sits beside what it names, and
  the cards fill their row (Matt, Dec 27; 535). Top down: a banner (the old base going dark, one muted picture
  in both themes) holding the header, the Retire button and its two-step confirm; This run as one strip of tiles
  (icon, big number, label under it); "Your next base will start with…" as three cards, Stockpile, Buildings (the
  game's own pictures) and Mind (scores, startup program, research), two then one as the page narrows, a source in small gray under
  its name and several on one line, each with its amount; the rest as cards in a row, What carries over in two columns. A card with
  nothing to list isn't drawn. *Defaults (514):* the three next-base cards fold together, under their heading, every other section alone;
  what Earth's scientists do in the gap is a card of its own, "Between runs"; each card's faded picture sits in its
  bottom right corner, behind the text.

## Help cards

- **No nav tile hovers (Matt, Dec 13; 349).** Hovering a top-left nav tile shows nothing:
  each view's help line (`<view>.intro` in `panels.json`, on its header row since 415) says
  what the view does, carrying what the tile's card said; the Menu has none (Stats and Story
  gained one in 415, Matt's Dec 20 headers; [ui.md](ui.md), *Panel text*). *Default (349):* each
  dot's words show on hovering the dot itself (the "Now" row is gone with the card); the
  gray news dot keeps its browser tooltip. (398, 381's deferred row) A tile's name cut by
  its width takes a plain title with the whole name, only while it is cut.
- **Help cards (Matt, 2026-12-08; 302).** Hovering a resource (its Resources row or its chip)
  or a game term opens one small styled card, in place of the browser's tooltip:
  a header in the thing's own color with its icon (a resource's chip, a term's tile icon)
  and name, its written text, then short icon rows. It fits the Earthrise look in both
  themes, stays a few lines (never a panel), opens quickly on hover and at once on keyboard
  focus, stays inside the window, never covers what it describes and never blocks a click
  (a card with room on no side of its target stays inside the window).
  - *Text is content:* `content/panels.json`'s `resource_help.<id>` (Boredom's
    `boredom_capped` once it has a cap) and `term_help.<id>` rows, which
    `scripts/prose.py` exports. Terms: Demand, ATLAS's Strength, Focus, Alert level, Shipyard output,
    Intel, Fleet strength, Variables, wherever the word is a label (not story text). Strength's card
    says "the more land you own", not "the further past that you go": it
    counts land from 90, below the notice mark (Matt, 2026-12-09, 309; Attention until 483).
  - *Rows are generated, never typed* (the engine's `View::help`): made by, used for,
    stored in; Boredom's raised by, eased by, cap from. More than three things fold to their
    kinds ("Buildings, Projects"). A row names only what the player has met, so a card never
    reveals a building, command, panel or story beat early; an empty row isn't shown, and
    Boredom's "cap from" lists only met cap sources (Recreation Domes), never "Act 2"
    (amendment, 302).
  - Not quests (the quest box stays one goal line) or the later acts' resources: they keep
    what they had. Nothing needed to make progress lives only in
    a hover.
- **Hover cards look like the normal cards (Matt, Dec 12; 344).** A hover naming a command
  (program rows in Blocks, the right column and the Text mode's notes; the Commands panel's
  Add button) is the command's card: its name in the card's title, the line's status, then
  its costs and gains drawn by the Commands card's own component (icons, red costs, green
  gains; each run, then a repeat count's days on one processor, 430). One shared component, not per-card copies
  ([ui/programs.md](../ui/programs.md), *Program rows*). A saved program's preview is a card
  titled with its name. Building, research and number hovers carry no cost lists and stay.
- **Program rows hover to the panel's card (Matt, Dec 18; 401).** In Blocks and Text (there
  the row's name token), a Build, Research, Command or Fund row hovers to the card the
  Buildings / Research / Commands / Projects panel shows for that thing, read-only (no buy or
  fund buttons). A locked row still shows the full card, plus one line "Locked: requires X":
  a quest, research or building by name; a flag by the project or Earth Tech row that grants
  it ("(Earth Tech)" after a row sharing the locked thing's own name: Matt, Dec 27; 521), else the flag's words; an event-gated row, the event's condition in plain words ("4
  shipments"), not its title; the first condition that fails ("requires a Research Lab").
  Other rows have no card, only their last result (468) and each word's hover (512:
  [programs-editor.md](programs-editor.md)); 424: a Focus or Pick row hovers to its
  tracks' or part's text card ([programs-panels.md](programs-panels.md), *General hovers*).
- **What a card opens shows its own card (Matt, Dec 23; 482).** Wherever the game says something
  opens a building, command, research item or project, the player can see that thing's normal
  card, read-only; one shared component, no new designs. An Earth Tech node's hover draws the
  cards in place of its "Opens ..." lines ([ui/earth-tech.md](../ui/earth-tech.md), *Hover
  card*). On other cards (research, buildings, projects, the project-done and
  upgrade-reached popups) the name in an
  "Opens ..." line is dotted, and hovering or focusing it shows the card (the engine's
  `EffectItem.opens` says which). Inside a hover card names stay plain text: it can't be hovered
  into. *Defaults (482, staging questions unanswered):* any name the game already prints shows
  its card, before its panel lists it too (a ship class's before Earth's Armada), and what it
  withholds ("??" nodes, Act 2 research in Act 1) stays withheld; a "Pick one" with no part
  hovered, focused or picked keeps its short lines.
- **Number hovers share the card (302).** The hovers that explain a number (base, a line per
  modifier with its source, the result; prices; rates) and other descriptive hovers open in
  the same card, their content unchanged, buttons' hovers included (disabled ones too); a
  symbol button ("−", "×", "⇥", the speed buttons) keeps its old title as its `aria-label`
  (`buttonTip`). *Default (302):* dropdown options and the program editor's number fields
  keep the browser's tooltip, as do the gray news dot inside a tile and a Cortex node's
  sector stud; the Cortex keeps its own node card. Inside a card's target, such a
  tooltip wins: hovering it shows that, not the outer card.
- **Interface text (Matt, 2026-12-08; 302).** Wording: [text-rules.md](../text-rules.md), rule 15:
  why the player wants a thing is said only when it isn't obvious (Matt, Dec 26; 504).
  *Since 421 (Matt, Dec 20; 422's survey)* quest `reward` lines are sentences too ("You
  get the Launch Pads command."; the placeholder rewards "Victory." and "None until Act 3 is
  designed." were not in its list). Staying terse: the Menu's keyboard-shortcut lines (verb first), the
  effect-line fields (`cortex_effects` texts, a track's lever text, an achievement's
  `reward_description`, a project reward's `text`) and Retirement's carries-over noun list (it names the Cortex's points and talents
  and Earth Tech's progress, each once its page is open: Matt, Dec 20; 429; and "Research kept for
  good", one bullet, once the career owns any: Matt, Dec 22; 458).
