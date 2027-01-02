# Events: story modals and the activity feed

Display only: no rule reads them, sims never see them. Split from
[events.md](events.md) (the quest chain, side quests and one-off events).

**Story modals** (UI only: no rule reads them, sims never see them). Every quest, chain or
side, has a `story` (no `body`: that is a one-off's) and may have a `payoff`. Each
is one text: panels split by a line holding only `--`, paragraphs inside a panel by a blank
line; the view carries the panels (`content::panels`), one modal page each, and Story's
cards show one at a time; a one-off's popup is its `story` pages (Burnout's) or its `body`.
What each popup shows and when: rulings/story-popups.md, *Popups*. **A quest whose turn never came** (629: one in the
career's `unopened_quests`, [events.md](events.md)) has an empty `story` in the view, so no popup, Story card or replay
tells it; one also skipped has an empty `payoff` too. One done the day its turn comes keeps both (633). The complete-quest cheat records it of a quest still waiting on
its trigger; a scenario's starting quests and the side-quest cheat's count as opened. A
quest (chain or side) may name a `picture`, the stem of a web asset (`[a-z0-9_]`; the view
carries it on `quest`, `story` and `side_quests`; where it shows: rulings/story-ui.md,
*Quest pictures*). **Act scenes** (`content/scenes.json`, UI only): slides with an image
stem and their own text or a quest story's paragraph, then an objective from a chain quest.
A big beat in the same file has a `trigger` (a calendar year, or a wave of scouts
([scouts.md](scouts.md)), within a span of timelines, Earth's falls within a span, a scout
kill, an arrival won, `won` (609: once a career, at the first), or ATLAS met, `atlas_met` (his first
notice of the land owned), once a career: his story card, `atlas_first`, two painted slides;
[atlas.md](atlas.md)) instead of an act and an objective, and may be one normal
modal (`modal`). An act's card slide takes its act's name; a beat's card has its own `title`. When they
play: rulings/story-ui.md.

**The end of Act 2** (`act2_end`, on `won`; 609): `a2_end1` and `a2_end2`, then the closing card "To be
continued" (`a2_close`), after Silence the Resonator's completion popup. It opens nothing, and play goes on in the next timeline.

**No main quest** (609; `events::no_quest`, the view's `no_quest`). While no chain quest is open, one line
stands in its place in the quest box and in Story, with no number, goal, or progress: `story_over`, once
Silence the Resonator is done, that the story is to be continued; `swarm_coming`, on the calendar before
the arrival (The Base Runs Itself done, timeline 1 not yet fallen), how long until the swarm reaches
Earth, in whole years rounded down, in days in the last year, and what helps. The lines: `quests.*` in
`content/panels.json`. Any other gap shows nothing.

**Cards** (582, 594). A new system's card is a one-off, `once` a career, that
waits on a scene (`scene_come`, in the view as `after_scene`) or names a chain quest (`after_quest`):
Fringe Research (`quinn_forum`), Earth Tech (`act2`), The Cortex (Artificial Cognition), The Space
Page (`scouts_first`), ATLAS (`atlas_first`). CIPHER's (`cipher_card`, 666) has no scene and shows the day he is met. The page shows its popup right after that scene (an
act's: after its objective) or that quest's completion popup (a quest a win skipped: after Ahead of
Schedule), and only when both are due together. One fired on a run's last day fires again on the new run (`events::recall_cards`), as its scene shows there.
A career already past the moment gets the event the next day, listed in Events with no popup.
After First Contact's card the Space screen still opens, as after the scene.
Three cards wait on the game's state instead, and pop up the day it comes: Your Own Warships (`ships_open`, 625; it
sets `ships_opened`), The Chorus (`battle_won`, 664; it sets `chorus_open`) and Retirement (`retirement_near`, 635). Retirement's `quiet`, in the view, says the
player had retired before it fired: no popup, a line in Events. So too when a program retires on the very day
boredom reaches half. A save already past half, never retired in Act 2, still gets its popup the next day.

A card that introduces a page has `shows` (603; Speculators' and Political Currents' too; the check
requires it of every card), what its popup's picture points at: `panel`, a nav tile; on `adversaries` an
`adversary`, by its id; on `earth_lab` the `tracks` named; on `projects`, `ships` (635): the Ships heading and the first
class opened this timeline, which the view names as `ship`; on `retirement`, What carries over. The tracks are a fixed list, so the card
opened again names none that opened later in the run; the view adds around them the tracks no scene
opens, blurred. The page draws it (`web/src/ui/CardPicture.tsx`), at the first showing and from Events alike.

Act 2's scene (`act2`, 288): `a1_end1` to `a1_end4`, `a1_retire` (its own image, 304),
the Act 2 card, `a2_wake` (image `a1_3`, kept by Matt's pick in 304), then the Countdown objective; the web
skips the run summary for an `act1_end` retirement, which the scene tells. The
objective's path from content to the modal: [architecture-view.md](../architecture-view.md).

**Activity feed** (display: no rule reads it). The run keeps a feed of what happened, by
day: every line the career log takes but a retirement's (`GameState::note`: quests,
achievements, their rows and the wave achievements, projects, research, Earth Tech rows, scouts,
warships launched, the arrival's battle, a timeline's start and end), each fired non-silent one-off event, each shipment (good, cargo,
credits, and the label of the demand it sold at, its credits' color: [demand.md](demand.md), *Display*), speculator wave (`speculator_wave`: the good hit most, the wave's size, how many went to
that good; [speculators.md](speculators.md)), ATLAS's
meeting (`atlas_met`) and actions (`atlas_land_tax`, `atlas_grid_disruption`,
`atlas_lunar_fracking`) ([atlas.md](atlas.md)), CIPHER's notice, the processors he takes and gives back, and a ransom
(`cipher_met`, `cipher_takes`, `cipher_gives`, `cipher_paid`; [cipher.md](cipher.md)). At the end of each day
and after each action the oldest lines beyond `activity_kept` are dropped; a new run starts
it empty. The view also gives each quest's countable progress beside its condition.
