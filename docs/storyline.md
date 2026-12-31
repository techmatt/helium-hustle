# Storyline

The story of Acts 1 and 2 as the game tells it. The canonical story is the Storyline tab of the design doc, "Helium Hustle — Design"
(https://claude.ai/artifact/Kujg6rarYRw9TgWpnLbKda, a Claude Doc, not a Drive file); later acts are only
there, in its *Act 3* and *Acts 4-5* tabs. Open it only when a
prompt names a tab to read. **To read it, export it:** when the docs connector offers `export`, export
the doc as markdown (`scope: all`, `format: markdown`) to a file outside git (your `out/<item>/`) and search that; the
export comes as base64, in `data.bytes_b64` of the saved tool result. Reading tabs through the
connector returns markup with ids (551 spent ~60,000 tokens on five tabs): read a tab directly only
for the ids an edit needs. The updates owed to it are in the
control folder's `design-doc-updates.md`, `C:\Code\helium-hustle-control\`: conductor's, to read, never to edit.

Which quest or scene carries each beat, quest by quest: [arc.md](arc.md) (Act 1),
[arc-act2.md](arc-act2.md) (Act 2). What a retirement and a fall take and keep:
[rules/timeline.md](rules/timeline.md), *A timeline ends*, and [rules/career.md](rules/career.md),
*Persists and resets*.

## The Swarm

An old, self-replicating network that silences young civilizations. It is answering the 1974
Arecibo message: one of its motherships was already on its way when the game starts. The UI and
the story call it the Swarm.

- **Seen early, believed late.** The Deep Space Telescope (Act 1's last quest) sees it incoming and gives
  HELIOS a discrete arrival date for its first ships. At first it reads as a conspiracy
  theory: HELIOS and a few others take note and have to convince the rest to care.
- **The scouts.** Before the arrival the Swarm sends unarmed ships round Earth. They fire
  nothing: a ship that comes near goes dark, radio first, then reactor. Earth builds warships to hunt them,
  and each scout that stays teaches the Swarm how humanity fights ([rules/scouts.md](rules/scouts.md)).
- **The fight is its own mechanic**, separate from the adversary panel. The space battle
  runs itself, on its own clock, decided by what
  humanity has when it starts (Matt, 2026-12-02; [ui/battle.md](ui/battle.md)). The
  arrival comes in three waves; Earth falls when its fleet is wiped out ([rules/arrival.md](rules/arrival.md)).
- **The mothership**, the Resonator, comes with the third wave. Destroying it ends Act 2: the swarm scatters, then
  three more Resonators appear, better hidden than the first, and Dr. Quinn sends HELIOS back.
- **The loop.** Every time Earth is overwhelmed, a fringe scientist, Dr. Maeve
  Quinn, sends HELIOS's mind back to the Moon of 2120, before the Telescope was built (a temporal reset; 598). The first timeline ends in the arrival's first wave or, for an
  exceptional fleet, its second (625): humanity is overwhelmed, and she sends HELIOS back. That first
  loss is guaranteed however well you play. Her goal is personal. HELIOS meets her in 2140 on a forum
  of the few who believe the date, and she never remembers you in the next
  timeline. She replaces "Earth's scientists" everywhere.

## Scenes

**Act scenes.** The start of Act 1 and of Act 2 each play a scene, once per career,
because acts never go back: full-screen slides, the ending act's first, then the next act's card,
then one short modal with the act's objective. The format, the controls and the replays (an act's band in Story, no Scenes
row): [rulings/story-ui.md](rulings/story-ui.md), *Act scenes*.

**Big beats.** A big story beat plays as a one-off full-screen scene even when it is not an
act boundary. These scenes need an event trigger inside an act, a replay spot in Story and a
short form for repeats, and they are used sparingly. Dr. Quinn's are the first (215): the forum (2140, timeline 1, then a card on how Fringe works: 582),
the first fall, where she sends the mind back (a modal at every later fall), and the forum
again (timeline 2; a one-slide short form from timeline 3). The scouts' first contact (225) and first kill,
ATLAS's introduction, and the end of Act 2 (609: the first arrival won, closing on the card "To be
continued"; play goes on) are the others. Story's Scenes section replays the ones
played ([rulings/story-ui.md](rulings/story-ui.md), *Big beats*). When each plays is its row's
`trigger` in `content/scenes.json` (`year` with `timelines`, `fall` with `falls`, `scouts`
with `waves`, `scout_kills` with `kills`, `won`, `atlas_met`).

## Time rules

- **A day is always a tick**, everywhere the UI shows time.
- **The gap is simulated.** Between runs only the world's slow systems
  go on ([rules/career.md](rules/career.md), *The retirement gap*).
- **The calendar starts when the Telescope is finished**, so no timeline can end before it (Matt,
  2026-12-02). Its dates, what a retirement costs and the fixed arrival:
  [rulings/act2.md](rulings/act2.md), *Calendar*, and [rules/timeline.md](rules/timeline.md).
- **Ideology decays proportionally toward zero**, one half-life for all three
  ([rulings/retirement.md](rulings/retirement.md)).
- **Earth Tech never decays.** It only grows, and is hard to get very high.
- **Simplicity prior:** the same rule for every resource or ideology unless there is a
  specific reason for the imbalance.
