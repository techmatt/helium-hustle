# Rulings: art

Part of Matt's standing rulings ([index](../rulings.md): what **locked** and **default** mean).
Split from [ui.md](ui.md) (219) at its size margin; the UI's own rulings stay there.

- **Art direction (2026-11-15): B "Earthrise".** Warm gray regolith surfaces, an amber accent,
  a lunar horizon with the habitat at the foot of the right panel (the left column's until
  155). The layout is kept.
  Earth lives in the paintings, with no globe over the middle column. Resource colors are
  never hidden. A **light theme** for debugging stays, 1:1 with dark: same layout, markup and art, only color tokens swap. "Flash"/3D (a live
  view of the base growing) comes later; plan a home for it, build later. Act 1's sky
  shows no void or dark patch: at most a small, understated transit motif (story-ui.md,
  *Act 1's faint transits*).
- **The splash screen's picture and motion (Matt, Dec 31; 637).** The painting is `behind` of
  `splash_background_r2` (636) under the sky `faintband` of `splash_sky_r1` (Matt's pick, Dec 31; 639, 641: faint stars and a
  soft Milky Way from the upper right to behind Earth, gone before the menu): the base small at the right, its landing pad between habitat and refinery,
  Earth over it. Quiet motion lies over the still, to be alive at a glance and calm after a minute:
  interesting, never distracting from the title and the menu. **Its current pace is approved** (Matt, Dec 31,
  after watching it; 642). As built: [ui/menu.md](../ui/menu.md).
  - *What moves:* the amber windows, the pad's lamps and the refinery's beacon brighten and dim, each on its own
    rhythm, never all together; nothing blinks hard or goes dark. A small excavator creeps over the open ground
    left of the habitat, stops, digs and moves on. A shuttle, a point of light, crosses the far sky every few
    minutes, well away from Earth and the title; it never lands, and the pad stays empty.
  - *Earth stays still:* no drift, no turning, no moving shadow.
  - *Limits:* the lights aside, at most one thing moves at a time. The excavator is never over the title, the
    menu or a building. Everything is still, and looks finished, under the system's reduced-motion
    setting. It pauses in a hidden tab and ends with the splash. The game loads behind the splash, so
    the motion must not noticeably slow that.
  - *Defaults (Matt let them stand):* the dark layer behind the text is lighter below the menu, where the
    excavator works; the excavator is hidden while a page opened in the splash (Settings, About, the mode view) covers its ground.
    (Executor's own:) it backs up rather than turning round, since the sun is painted on its left side.
- **Project and research art (2026-11-25, project_art_r1, research_glyphs_r1).** Project cards
  carry a picture in the building cards' style and place (96 px, under the title beside the
  text; the funding rows run full width below). Research cards lead their title with a 22 px
  chip in the item's category color. An affordable research shows it as a building card
  does, its name row tinted green, with no outline (Matt, 2026-11-27; 124).
- **The last copied pictures and off-color icons (Matt, Dec 29; 583, picker `placeholders_r1`).**
  The Orbital Drydock's picture is a tower with a hull in each of two bays and a small Earth
  (`slips`); the Science Institute Grant's a modern glass campus with a pool (`campus`). Priority
  Scheduling's glyph is one big arrow trailing speed lines (`streak`), on its research card and the retirement
  page's list; the speed buttons are text only, all alike (Matt, Dec 30; 587). The ship classes'
  code-drawn silhouettes wear their track's hue (`outline`: Industry orange, Aerospace blue,
  Society green), a light ship a dim hull with a bright outline, a heavy one solid. AEGIS's and the
  swarm's silhouettes, and every painted ship sprite, keep their looks.
- **ATLAS's portrait (Matt, Dec 31; 650).** `slide` of `atlas_portrait_r2` (649): his machine as story slide
  `atlas_2` shows it, made square, the lit bowl in the middle and an ore train leaving at the lower right. It is on his
  card in the Adversaries view, his system card and the left column's row. What it is based on:
  [ui-adversaries.md](ui-adversaries.md), *Adversaries view and tracker*.
- **The Deep Space Telescope's look (Matt, 2026-11-30; 177).** `docs/art/deep_space_telescope.png`
  (a vast hexagon mirror in a crater, seen from the rim) is canonical for now: every draw
  that shows the Telescope uses it as its reference image.
- **Dr. Maeve Quinn's look (Matt, 2026-12-02; 211, 213).** `docs/art/maeve_quinn_young.png`
  (`quinn_young_r1` candidate 6) is canonical: every draw that shows Dr. Quinn uses it as
  its reference image. She never has a cane, in any image (Matt, 2026-12-02).
- **First contact's look (Matt, Dec 5; first_contact_art_r1 and _r2, wired by 261).** The
  swarm is faceted crystal: Scout violet, Surveyor cyan, Shard cyan (three blades round a gem
  core), Lancer violet (crescent and needle threaded with three rings); the Resonator keeps its
  dark-glass sprite. AEGIS, humanity's one supership, is the phoenix (swept wings of gold
  radiator vanes), drawn about twice a Dreadnought's size. The first-contact, first-kill,
  scout-wave and Countdown paintings are that round's picks.
- **Building art (2026-11-16).** Cards use painterly cut-outs at each building's natural 3/4
  view (019's `cut34`: no fixed camera, a small irregular regolith patch, transparent
  background), as a 96 px thumbnail cropped tight on the building, under the title beside the
  flows (and a line, when it has one). *Compact cards (Matt, 2026-11-27; 124):* the flows
  and the status row ("Output at cap") sit right of the picture; the cost (chips and amounts,
  in the Resources panel's order, 129) and the sell buttons share one row below, every number still shown; a card with
  a description keeps its text. A later "base grows" view uses the crisp painterly isometric set
  (019's `crisp`: fixed 2:1 camera and patch guide, one sun). The icon styles of icon_style_r1
  were all rejected.
