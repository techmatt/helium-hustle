# Rulings: story UI

Part of Matt's standing rulings ([index](../rulings.md): what **locked** and **default** mean).
Split from [ui.md](ui.md) (views, panels, bars) at 124; the nav: [ui-nav.md](ui-nav.md). The
right panel and popups: [story-popups.md](story-popups.md) (split in 375).

- **Quest mechanics text (Matt, 2026-11-25; locked).** Mechanics never live in narrative
  text (text-rules.md, rule 17). A quest's `story` and `payoff` (and a one-off event's `summary`, `body` and
  `story`, amendment #3171; but a new system's card's, *A card for each new system* below) are narrative only: no instructions, no numbers. Goals, rewards
  and unlocks are their own content fields (a quest's `goal` and `reward`; a one-off's
  `effect`) and always show apart, in the
  mechanics style (`Mechanics` in common.tsx; 108): the normal UI font one size smaller, each
  line led by its label inline, on a faint warm tan tint with no border. **"Goal:" is bold in the quest
  amber and "Reward:" bold in the green of gains** (Matt, Dec 29; 578), so both are found at a glance; the text after them is plain, each
  starts its own line, a small gap between. So everywhere the two show (popups and Story cards; a side quest's hover and the
  achievement rows, on their own ground); "Effect:" stays small and muted. No label says that a reward lasts (578):
  where its words leave that unclear, they say it ("in every run", "From now on, …"), never "for good". No monospace and no blue strip, anywhere. "Goal: …" reads the
  same done or not (no "Done" label: a ✓ on the card's title says it). A reward is a
  headline, not an inventory: only what the player actually gets (a granted command,
  building, resource or lasting bonus; Full Load: "You get the Launch Pads command.", a sentence since 421), never research
  merely appearing on the market (players find it by the unread dots; Matt, 2026-11-26);
  secondary effects go unlisted; panels aren't rewards (Matt, 2026-11-28, 136: Deep Space Telescope opens the
  Timeline and Earth Tech views with no Reward line; 138: First Light's line drops the
  Research panel, naming Buy Science and the propellant, though the panel still opens); a quest that grants nothing shows no reward line at all (no
  "None."). No how-to hints (Matt, 2026-11-26; a new system's card aside): quests carry no `hints` and nothing shows
  a "How:" line, no handholding until playtests say what's needed. A one-off's Effect states
  only the actual change, tersely ("Boredom now also grows by itself, every day, on top of what commands add."), never explaining it
  or telegraphing what comes later; the narrative carries the meaning (Matt, 2026-11-26). The
  popups (a quest's Reward on its completion's last page, its Goal on its intro's last page;
  a one-off's Effect) and Story cards use it. The right panel is the exception: the main quest in the quest box (amendment
  #3203: its title, its goal as one plain line in the UI font, and its progress), the
  side quests' cells (their goal and reward are in the hover: story-popups.md, *The quest box*) and the
  Events lines carry no mechanics text. A content test
  keeps digits, `{rate}` and UI instructions out of narrative; new quests are written so.
- **Story voice and page breaks (Matt, 2026-11-28; 150).** Wording and page breaks:
  [text-rules.md](../text-rules.md) (rules 1-11, 14, 16, 17, 24, 25). *Matt, Dec 26 (504):* the
  company may act in a sentence HELIOS tells (rule 7), and a quest's story never states an effect: its
  reward line does (rule 12). No content text (quests,
  events, cards, names) carries a "DRAFT" marker.
- **Act scenes (Matt, 2026-11-29, design doc's Storyline tab; 172).** "The start of Act 1
  and every act boundary play a scene, once per career, because acts never go back. A scene
  is a chain of full-screen slides. Each slide is one image with a few lines of text in a band
  at its foot (a dark fade under the text), advanced by a click, Enter or Space. Esc skips the
  scene, and the clock is paused. A slide may reuse a painting with a different crop or a slow
  pan. At a boundary, the ending act's slides run first [...]. Then the next act's card plays:
  one slide with the image and the act's title [...], nothing else. The card
  is followed by that act's intro slides. The scene replaces the act's story modal. It ends in
  one short modal that sums up where things stand and states the act's mechanical objective,
  then the normal UI. Act 1's scene opens a new game. Each scene can be rewatched from a Scenes
  entry [replaced below, *Replays*]. Placeholder lengths: 1-3 intro slides after a card, 3-8 at an act's end." Scenes are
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
  act's name>" from acts.json; a row's own
  title only where it differs. A slide with no painting is a
  plain dark slide. The panels shipped are Matt's picks from `scene_panels_r1` (173) and,
  for the end of Act 1 (`a1_end1`-`a1_end4`), from `scene_panels_r2` (176). The Act 2 card
  (`a2_card`) is from `act2_card_r1` (never like Act 1's base under Earth, no Swarm): Matt's pick, the briefing
  room from overhead (177).
- **Big beats: Dr. Quinn's scenes (Matt, 2026-12-02; 215).** One-off full-screen scenes
  inside an act, not act boundaries, with the act scenes' slide format and controls, no card
  and no objective modal; text word for word from the prompt. Rows in `scenes.json` with a
  `trigger`: *The Forum* (the calendar reaches 2140 in timeline 1; three slides since 582), *Earth Falls* (named so by Matt, Dec 27; 523; Earth's
  first fall; its wake reuses `a1_1`), *Earth Falls Again* (every later fall: a normal modal
  with its painting, `modal`), *The Forum Again* (2140 in timeline 2) and its one-slide short
  form (2140 in timeline 3 and on). Each plays once an occasion, after everything else due (a quest's intro told as a timeline ends comes later still: [story-popups.md](story-popups.md), *After a timeline*).
  Triggers fire on their own once Act 2 makes the moment reachable. Defaults (215): the falls
  hook the timeline's end (`fell` in the saga history); the year beats read `calendarYear`,
  the engine's calendar year since 216 (null in Act 1). Each also plays
  from Cheats' *Play scene*, and once played (either way) shows in **Scenes**, Matt's choice:
  default (215), a section at the foot of Story, one painted tile a beat, a click replaying
  it. Act scenes keep their bands, no Scenes line. Panels: Matt's picks from
  `quinn_scenes_r1` (215); The Forum's third shows three or four people at work
  together, Dr. Quinn one of them (Matt, Dec 30; 591): his pick, `table` from `quinn_forum_r2`.
  **The Forum says why she needs you, a card says how Fringe works (Matt, Dec 29; 582).** Slide 3:
  nobody on Earth will pay for her group's work, so HELIOS backs it. The card, *Fringe Research*, tells how
  the Fringe track differs from the other three. It never says "fund": Fringe takes no credits, and Fund is
  a command.
- **A card for each new system (Matt, Dec 30; 594).** When a scene or quest introduces a new system,
  one card (a one-off popup) follows it, once a career. In
  three to five plain sentences it says how the system works; its picture (below) says where it is. Story text
  stays free of mechanics. For these cards only, this overrides *no how-to hints* and *an Effect states only the
  actual change* (above). The cards: Fringe Research (after The Forum), Earth
  Tech (Act 2's start, after The Countdown), The Cortex (after Artificial Cognition's completion
  popup), The Space Page (after First Contact), ATLAS (after his scene); Your Own Warships (the first
  class opened, 625); Retirement (635: boredom first at half its cap from Act 2 on; a player who retires sooner gets no popup); Speculators and Political Currents, which
  open their own panels, say it in a second paragraph. A card never shows before or over its scene or
  popup, never with a replay, and never keeps a page from opening that the scene ends on (First
  Contact ends on the Space page). Each is listed in Events. A career already past the moment gets no popup: the card is
  just in its Events list.
- **A system card's picture (Matt, Dec 30; 603; replaces 594's "no picture").** Every card that
  introduces a page, a future one too, opens with a picture of the game itself: the page's nav button and
  the one thing to look at there sharp, everything around them blurred and slightly faded, so the
  player sees at a glance where to go. Drawn from the game's real pieces, never a screenshot; fixed
  filler, so nothing in it ticks; nothing in it can be clicked; the neighboring buttons are ones the
  player already has, in their real order. Sharp beside the button: an adversary's portrait and name in its color
  (from those alone, for any adversary); the factions' names; the names of the Earth Tech tracks
  open at the card; Fringe's track alone; the middle of the talent tree; the Ships heading and the first ship
  opened; the What carries over heading, its list blurred (635); for the Space page nothing, as
  the page itself opens when its card closes. Propellant Production Feasibility, Burnout, and Running on Fumes stay
  without pictures (Matt, Dec 31; 635).
  *Default (603):* the factions' and the three tracks' icons are blurred, only their names sharp. How a card
  names its picture: [../rules/events-display.md](../rules/events-display.md), *Cards*.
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
  offers *Replay its story* (its modals). A quest whose turn never came (Matt, Dec 31; 629, 633: [story-popups.md](story-popups.md)) shows no story there or in a
  replay: its title, goal and reward, and its closing text only if it completed. One skipped while open keeps its
  story (*default:* and its closing text); a skipped one's card has the same ✓, and no replay when it has no text. The spine is one unbroken line behind every dot,
  the active beat's included, with side quests branching off it.
- **The right panel, popups and the Recent Activity filter**: [story-popups.md](story-popups.md) (split in 375).
- **Story art and title (2026-11-23, story_title_art_r2).** Each act opens with a painted
  side band (3:1, title at the left) showing its act's card image, the one its scene uses,
  so a newly picked card updates the band too (Matt, 2026-11-30; 176). No sky, bleed, tall backdrop, painted spine or full-width takeover:
  Story stays in the middle column on the amber spine. Title: `split-glow` (HELIUM in ink,
  HUSTLE in glowing amber, a glowing rule), CSS on the theme tokens.
- **Quest pictures (2026-11-23).** Every quest may carry a picture (content, display only):
  medium above its story modal's paragraph, at the right panel's foot (Matt, 2026-11-28;
  155: it was the left column's) while it is the active main quest (replacing the lunar-base scene, which stays the fallback for a quest without
  one), and as a thumbnail beside a beat's title in Story. Layouts must look right without
  one. Act 1's are Matt's picks from `quest_pictures_act1_r1` (080), First Light's `earthrise` (Double Duty has The Base Runs Itself's, 630); Act
  2's from `act2_pictures_r1`, Busy Skies' from `act2_pictures_r2` (304), its four teaching
  quests' ([act2-quests.md](act2-quests.md)) from `act2_pictures_r3` (566); a
  picture's stem is a word, never a quest number (099). A
  side quest shows its picture in its popups (112; the completion banner is gone).
- **The end of Act 2 (Matt, Dec 30; 609).** The first arrival won plays a scene once a
  career: two slides, then a closing card, "To be continued". Play goes on in the
  next timeline. The main quest's place then says the same in one line ([story-popups.md](story-popups.md)).
