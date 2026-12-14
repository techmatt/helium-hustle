# Rulings: story UI, the right panel and popups

Part of Matt's standing rulings ([index](../rulings.md): what **locked** and **default** mean).
Split from [ui.md](ui.md) (art, cards, nav, bars) at 124.

- **Quest mechanics text (Matt, 2026-11-25; locked).** Mechanics never live in narrative
  text. A quest's `story` and `payoff` (and a one-off event's `summary`, `body` and
  `story`, amendment #3171) are narrative only: no instructions, no numbers. Goals, rewards
  and unlocks are their own content fields (a quest's `goal` and `reward`; a one-off's
  `effect`, where `{rate}` now lives) and always show apart, in the
  mechanics style (`Mechanics` in common.tsx; 108): the normal UI font one size smaller, each
  line led by a small muted label inline ("Goal:", "Reward:", "Effect:"; a career-long
  reward's "Reward (permanent):", never "for good" in text: Matt, 357), on a faint
  warm tan tint with no border. No monospace and no blue strip, anywhere. "Goal: …" reads the
  same done or not (no "Done" label: a ✓ on the card's title says it). A reward is a
  headline, not an inventory: only what the player actually gets (a granted command,
  building, resource or lasting bonus; 1.4: "The Launch Full Pads command."), never research
  merely appearing on the market (players find it by the unread dots; Matt, 2026-11-26);
  secondary effects go unlisted; panels aren't rewards (Matt, 2026-11-28, 136: 1.7 opens the
  Timeline panel and the Experiment Lab with no Reward line; 138: 1.1's line drops the
  Research panel, naming Buy Science and the propellant, though the panel still opens); a quest that grants nothing shows no reward line at all (no
  "None."). No how-to hints (Matt, 2026-11-26): quests carry no `hints` and nothing shows
  a "How:" line, no handholding until playtests say what's needed. A one-off's Effect states
  only the actual change, tersely ("Boredom now also grows by itself, every day: {rate}, on top of what commands add."), never explaining it
  or telegraphing what comes later; the narrative carries the meaning (Matt, 2026-11-26). The
  popups (a quest's Reward on its completion's last page, its Goal on its intro's last page;
  a one-off's Effect) and Story cards use it. The right panel is the exception: the main-quest box (amendment
  #3203: its title, its goal as one plain line in the UI font, and its progress), the
  side-quest lines and the Events lines carry no mechanics text. A content test
  keeps digits, `{rate}` and UI instructions out of narrative; new quests are written so.
- **Story voice and page breaks (Matt, 2026-11-28; 150).** Story text reads like Act 1's
  opening: you are HELIOS-1, and things happen to you. Second person (you, or an actor near
  you, is the subject); pressure comes from someone wanting something, never a general truth;
  each fact causes the next, plain and concrete with a little dry wit; no maxims or closing
  morals; a payoff reports an event and who reacted. A page break (`--`) marks a real
  narrative break only: a jump in time or place, or a reveal that lands on its own (1.7's
  payoff closing "You know this is no random event…"), never a sentence or two put on their
  own page; a short story or payoff is one page. No content text (quests, events, cards,
  names) carries a "DRAFT" marker: later acts' text is a plain, short working draft until
  they are designed. The later-act panels' DRAFT header badge stays (their mechanics are
  still rough; amendment #4496).
- **Act scenes (Matt, 2026-11-29, design doc's Storyline tab; 172).** "The start of Act 1
  and every act boundary play a scene, once per career, because acts never go back. A scene
  is a chain of full-screen slides. Each slide is one image with a few lines of text in a band
  at its foot (a dark fade under the text), advanced by a click, Enter or Space. Esc skips the
  scene, and the clock is paused. A slide may reuse a painting with a different crop or a slow
  pan. At a boundary, the ending act's slides run first (the end of Acts 2 and 3 carry the
  longer ones: the fleet reveal; the false victory and Haven). Then the next act's card plays:
  one slide with the image and the act's title ("Act 3: Convergence"), nothing else. The card
  is followed by that act's intro slides. The scene replaces the act's story modal. It ends in
  one short modal that sums up where things stand and states the act's mechanical objective,
  then the normal UI. Act 1's scene opens a new game. Each scene can be rewatched from a Scenes
  entry. Placeholder lengths: 1-3 intro slides after a card, 3-8 at an act's end." Scenes are
  content (`content/scenes.json`); the seen set is in the save. *Replays (Matt, 2026-11-29;
  173):* an act's band in Story plays its scene: Act 1's the new game's, a later act's the
  boundary into it (Act 2's: the end of Act 1, the Act 2 card, the objective modal). Only
  the acts reached this career play and show: an act's band and panels stay hidden until the
  career reaches it, Cheats on or off, and stay once reached (Matt, Dec 11; 337). No Scenes row. An opaque black backdrop stays behind the slides for
  the whole scene, so fades go through black, never the game UI. A scene plays alone, after any quest pair or one-off due on the same tick (172). At a
  boundary the ending quest's completion modal still plays first; the objective modal takes
  the act's first quest's story as its summary and its goal, replacing that quest's intro
  (Matt, 2026-11-29, 172); an objective's `image` (a scene panel) shows over its text in place
  of the quest's picture (261: Act 2's Countdown). Drafted scene text carries `"draft": true` on its slide, never a
  DRAFT in the text. Act 1 is named "First Light" (Matt, 172); a card shows "Act N: <its
  act's name>" from acts.json, which names the design doc's five acts (174); a row's own
  title only where it differs. A slide with no painting is a
  plain dark slide. The panels shipped are Matt's picks from `scene_panels_r1` (173) and,
  for the end of Act 1 (`a1_end1`-`a1_end4`), from `scene_panels_r2` (176). The Act 2 card
  (`a2_card`) is from `act2_card_r1` (176: the briefing room or the far-side Deep Space
  Telescope at night, never like Act 1's base under Earth, no Swarm): Matt's pick, candidate
  2, the briefing room from overhead (177).
- **Big beats: Dr. Quinn's scenes (Matt, 2026-12-02; 215).** One-off full-screen scenes
  inside an act, not act boundaries, with the act scenes' slide format and controls, no card
  and no objective modal; text word for word from the prompt. Rows in `scenes.json` with a
  `trigger`: *The Forum* (the calendar reaches 2140 in timeline 1), *First Fall* (Earth's
  first fall; its wake reuses `a1_1`), *Earth Falls Again* (every later fall: a normal modal
  with its painting, `modal`), *The Forum Again* (2140 in timeline 2) and its one-slide short
  form (2140 in timeline 3 and on). Each plays once an occasion, after everything else due.
  Triggers fire on their own once Act 2 makes the moment reachable. Defaults (215): the falls
  hook the timeline's end (`fell` in the saga history); the year beats read `calendarYear`,
  the engine's calendar year since 216 (null in Act 1). Each also plays
  from Cheats' *Play scene*, and once played (either way) shows in **Scenes**, Matt's choice:
  default (215), a section at the foot of Story, one painted tile a beat, a click replaying
  it. Act scenes keep their bands, no Scenes line. Panels: Matt's picks from
  `quinn_scenes_r1` (215).
- **Act 1's faint transits (Matt, 2026-11-30; 175; replaces 173's subtle void).** The
  telescope doesn't see a void. It sees a scatter of faint transits: tiny dips in starlight,
  the way exoplanets are found, across a handful of distant stars in one region of the sky.
  They're barely above the noise and don't repeat on a planet's schedule. Plotted by date,
  they drift slowly from star to star. The error bars are wide, and the likeliest
  explanations are noise, starspots or uncataloged planets. HELIOS-1 only notes it and keeps
  watching, and Earth doesn't care. Art and prose never show a dark patch, a starless void or
  anything dramatic (a light-curve or transit motif only small and understated; no visible
  ships). First-timeline framing stays in once-per-career content (scenes); text that repeats
  across timelines stays neutral, since the later timelines matter more. Every art brief for
  Act 1's sky carries this.
- **Story cards (Matt, 2026-11-25; 108).** Every card in Story, main or side, starts
  collapsed: its picture, title (a ✓ once finished) and its story's first line with "…";
  an unfinished one also its progress. A click expands it to its story, one panel at a time
  (a pager under it; Matt, 2026-11-27, 135), and its Goal
  and Reward lines (the active beat's How lines too); a finished main beat's expanded card
  offers *Replay its story* (its modals). The spine is one unbroken line behind every dot,
  the active beat's included, with side quests branching off it.
- **Right panel (Matt, 2026-11-26; 112).** Top to bottom: the main-quest box (pinned); the program;
  **Events**, one line per one-off event fired this run (title and its one-line summary, if any; no
  body or Effect) and per project completion this run ("Project complete."; 124), newest
  first, a click reopening its popup; **Side Quests** (Matt,
  2026-11-26), a fold like Events, "Side Quests (done/started)", folded showing the
  closest-to-done one's progress, the open ones only (title and progress bar; a click opens its
  intro popup: story, goal), hidden when none is open; Recent Activity, open, filling only the
  height left above the scene art at the panel's foot (newest first, cut off, a "Show all" that
  expands it; long programs shrink it: Matt, 2026-11-28; 155). The boredom phases raise no
  event (309: [boredom.md](boredom.md)). No "Completed" section and no side-quest banner: Story is the quest archive.
- **Popups (Matt, 2026-11-26; 112).** Every one-off event (Propellant discovery, Political
  Currents, Burnout, Running on Fumes, each adversary's arrival: Matt, 2026-11-26, P7) and every main and side quest completion opens a
  popup when it fires (the story modal, the clock held until its last button). A side quest's
  completion popup shows its goal met under its title ("Goal: … ✓", 357) and its reward,
  then it leaves the right panel. **Each quest boundary
  is two modals** (Matt, 2026-11-28, 139; main and side): the finished quest's *completion*
  (its title marked complete, its conclusion text (`payoff`) if any, then its Reward, no line
  when it has none: 1.2, 1.6, 1.7), then the next quest's *intro* (its story panels, then its
  Goal only, never another quest's reward; a side quest's popup from the right panel too; an
  act's first quest gets its act scene instead: *Act scenes*).
  A quest with neither payoff nor reward still gets its completion, its title alone
  (default, 139). Replay in Story is the quest's intro, then its completion. **Popup order**
  (Matt, 2026-11-28; 140): popups due together show the trigger-based ones first (events,
  research and feasibility beats, side quests, project completions), then the main-quest
  boundary last and together (the completion, then the next quest's intro), never split by
  another popup. **"Hide popups for
  events you've already seen"**, a checkbox in Options (Matt, 2026-11-26), on by default, remembered per browser
  (`localStorage`): when on, an event whose popup this career has shown before (any earlier
  run; the set is kept in the save) doesn't pop up again but still lands in Events and Recent
  Activity. Quest completions pop up once a career anyway. **Project completions** (Matt,
  2026-11-27; 124): every one opens a popup as a quest completion does (never hidden as seen,
  not at a load, not under the autopilot): the project's name ("… complete"), its card's
  description under it (Matt, 2026-11-28, 150), its card picture and its rewards as bullets under one "Now:" (Matt, 357; no Cost line, the
  card keeps it), in the mechanics style; it lists in Events. A project card before its first
  completion shows one "When completed:" heading over its effects as bullets (357).
- **Recent Activity filter (2026-11-25).** Checkboxes under the list show or hide each kind
  of line (shipments, quests, story, research, projects, achievements, adversaries, other),
  one only for a kind already in the feed. *Default (096):* remembered per browser
  (`localStorage`), not in the save.
- **Story art and title (2026-11-23, story_title_art_r2).** Each act opens with a painted
  side band (3:1, title at the left) showing its act's card image, the one its scene uses,
  so a newly picked card updates the band too (Matt, 2026-11-30; 176). An act without a card
  image falls back to its round's side painting: Act 1 round 2's `side3`, Acts 2-4 round 1's
  `side`. No sky, bleed, tall backdrop, painted spine or full-width takeover:
  Story stays in the middle column on the amber spine. Title: `split-glow` (HELIUM in ink,
  HUSTLE in glowing amber, a glowing rule), CSS on the theme tokens. Later acts' art shows
  only once the act is reached.
- **Quest pictures (2026-11-23).** Every quest may carry a picture (content, display only):
  medium above its story modal's paragraph, at the right panel's foot (Matt, 2026-11-28;
  155: it was the left column's) while it is the active main quest (replacing the lunar-base scene, which stays the fallback for a quest without
  one), and as a thumbnail beside a beat's title in Story. Layouts must look right without
  one. Act 1's are Matt's picks from `quest_pictures_act1_r1` (080), 1.1's `earthrise`; Act
  2's from `act2_pictures_r1`, Earth's Armada's from `act2_pictures_r2` (304); a
  picture's stem is a word, never a quest number (099). A
  side quest shows its picture in its popups (112; the completion banner is gone).
- **The ending (Matt, 2026-11-29; 165).** No Ending modal: the Epilogue's popup tells the
  outcome (the Dyson panel keeps it after). Its last intro page's goal reads "Keep the base
  running." under an OK button.
