# Storyline

The canonical story is the Storyline tab of the design doc, "Helium Hustle — Design"
(https://claude.ai/artifact/Kujg6rarYRw9TgWpnLbKda, a Claude Doc, not a Drive file). Open it only when a
prompt names a tab to read. **To read it, export it:** when the docs connector offers `export`, export
the doc as markdown to a file outside git (your `out/<item>/`) and search that. Reading tabs through the
connector returns markup with ids (551 spent ~60,000 tokens on five tabs): read a tab directly only
for the ids an edit needs. The updates owed to it are in the
control folder's `design-doc-updates.md`, `C:\Code\helium-hustle-control\`: conductor's, to read, never to edit. This page copies the parts that bear on
Acts 1 and 2. Acts 3-5 are in the design doc only. Anything marked placeholder is one. The
acts' beats, quest by quest: [storyline-beats.md](storyline-beats.md).

## The Swarm

An old, self-replicating network that silences young civilizations. It is answering the 1974
Arecibo message: one of its motherships was already on its way when the game starts. HELIOS
and its believers call it the Reply until it is clearly a swarm; from then on, and in the UI,
it is the Swarm. Humanity may give it a more official name later.

- **Seen early, believed late.** The Deep Space Telescope (1.7) sees it incoming and gives
  HELIOS a discrete arrival date for its first ships. At first it reads as a conspiracy
  theory: HELIOS and a few others take note and have to convince the rest to care.
- **The fight is its own mechanic**, separate from the adversary panel. Most of what the
  player fights are drones, which come at the arrival date (about 2200). The space battle
  runs itself: a forced takeover on its own clock with the base frozen, decided by what
  humanity has when it starts (Matt, 2026-12-02; [ui/battle.md](ui/battle.md)). The
  battle at the arrival comes in three waves; Earth falls when its fleet is wiped out, and the
  mothership destroyed in the third ends Act 2 (232, [rules/arrival.md](rules/arrival.md)).
  Before it the swarm sends
  scouts (225): unarmed ships round Earth that Earth's new warships hunt, and that teach the
  swarm how humanity fights.
- **The loop.** Every time Earth is overwhelmed, a fringe scientist (Dr. Maeve
  Quinn) sends HELIOS's mind back to its first moment of consciousness (a temporal reset),
  until the final victory. The first timeline ends with the arrival and the battle: humanity
  is overwhelmed, people realize they cannot win, and then she sends HELIOS back. That first
  loss is guaranteed however well you play. Her goal is personal. She is seeded at the
  Telescope as one of the few who believed early, and she never remembers you in the next
  timeline. She replaces "Earth's scientists" everywhere.
- **Motherships.** Destroying enough drones makes the first mothership reveal itself;
  destroying it ends Act 2. Its swarm node gives fleet tracking and the first Chorus tech
  HELIOS can turn against it, and reveals the real fleet: well-hidden superships, of which the
  mothership was one, converging on Earth.
- **Entanglement.** When the last supership falls (the false victory, end of Act 3), the dying
  Swarm reads the trace HELIOS's resets left and sends everything it has through a rift in
  space-time: it is now entangled. From Act 4 it arrives earlier and stronger at discrete
  player-progress thresholds, up to a limit; it does not need to be more adaptive than that.
- **Haven.** The false-victory timeline stays behind, safe from its own point of view: the
  Swarm is gone. It debates what to do; HELIOS goes back anyway. Haven is where the Temporal
  Vault is built and where its contents wait.
- **The ending.** HELIOS reaches a major Swarm node, holds it against the Swarm with a large
  force, and feeds it a Dyson sphere's worth of energy: a surge back along the Swarm's
  entanglement to the moment it gained it. The Swarm never becomes entangled, and the fleet is
  already beaten.

## Scenes

**Act scenes.** The start of Act 1 and every act boundary play a scene, once per career,
because acts never go back. A scene is a chain of full-screen slides. Each slide is one image
with a few lines of text in a band at its foot (a dark fade under the text), advanced by a
click, Enter or Space. Esc skips the scene, and the clock is paused. A slide may reuse a
painting with a different crop or a slow pan. At a boundary, the ending act's slides run first
(the end of Acts 2 and 3 carry the longer ones: the fleet reveal; the false victory and
Haven). Then the next act's card plays: one slide with the image and the act's title ("Act 3:
Convergence"), nothing else. The card is followed by that act's intro slides. The scene
replaces the act's story modal. It ends in one short modal that sums up where things stand and
states the act's mechanical objective, then the normal UI. Act 1's scene opens a new game.
Each scene can be rewatched from a Scenes entry. Placeholder lengths: 1-3 intro slides after a
card, 3-8 at an act's end.

**Big beats.** A big story beat plays as a one-off full-screen scene even when it is not an
act boundary. These scenes need an event trigger inside an act, a replay spot in Story and a
short form for repeats, and they are used sparingly. The scouts' first contact is one (225).
Dr. Maeve Quinn's are the first (215): the forum where HELIOS-1 meets her (2140, timeline 1),
the first fall, where she sends the mind back (a modal at every later fall), and the forum
again (timeline 2; a one-slide short form from timeline 3). Story's Scenes replays the ones
played ([rulings/story-ui.md](rulings/story-ui.md), *Big beats*). When each plays is its row's
`trigger` in `content/scenes.json` (`year` with `timelines`, `fall` with `falls`, `scouts`
with `waves`, `scout_kills` with `kills`, `atlas_met`): the forum comes in 2140, not at the reveal.

## Persistence

| Reset | Arrives | Takes | Wipes | Survives |
|---|---|---|---|---|
| Retirement (factory reset) | Act 2 (Act 1 is one run, retired at once when the Telescope completes; Matt, 288) | 8 years (Matt, 358), simulated day by day; talents shorten it | buildings, resources (but Insight), research, the markets and their speculators | loadouts, the program tabs (Matt, 549), the Cortex and all Insight, bests and firsts, achievements, storyline progress, persistent projects, ideology (decaying through the gap) and ATLAS; from Act 2 the calendar date and Earth Tech |
| Temporal reset (Earth falls, mind sent back) | Act 2, every time Earth is overwhelmed until the final victory | none: back to first consciousness | everything a retirement wipes, plus the calendar, ideology, ATLAS's cycle, Earth Tech, persistent projects, the Cortex and Insight | the above, plus what is sent back (the timeline records, a share of the most Insight made in one timeline among them; open: Earth's head start, compressed resources, scaled by the faction that sends you); from Act 4 the vault in Haven; from Act 5 Dyson segments |

Achievements and storyline progress survive everything. Creativity is the one quantity a
retirement refills rather than wipes.

**What passes back, phase 1** (Matt, 2026-12-02): achievements, programs and loadouts, and
**timeline records**, automatic permanent pass-downs with diminishing returns, named apart from run
bests and shown as their own strip on the Timeline view: the best timeline's total credits
give a credit multiplier, and each axis's summed positive investment gives a rank that lowers
the loss that axis takes when another is funded (fund Rationalists, and in the next timeline
their downranking hurts less); the rest of the records: [rules/timeline.md](rules/timeline.md). Funding never survives. After each fall a timeline summary
shows what improved against the prior timeline and what that does, after the first-fall
scene or the later-falls modal; then the next timeline starts at 2100.

## Time rules

- **A day is always a tick**, everywhere the UI shows time.
- **The gap is simulated.** During a retirement's reset period only the world's slow systems
  run: ideology decays, the Swarm advances, Earth's own research goes on (nothing is sent). Act 1's one gap, at its end, is
  simulated but never shown: no year counter, no calendar.
- **The calendar starts at the Telescope (1.7)**, so no timeline can end before it (Matt,
  2026-12-02, [rulings/act2.md](rulings/act2.md)). A year is 365 days and a retirement costs 8
  years (Matt, 358; talents shorten it). Act 1 always spans 2100 to 2120 in one run,
  with the calendar hidden, and its end's retirement moves no calendar; Act 2's start sets
  the date to 2120 on its first run's first day in timeline 1,
  which runs to the arrival, and every later timeline runs from 2100. The arrival is a fixed
  date, about 2200, shown clearly from Act 2's start in timeline 1 and from day 1 in every
  later timeline, Telescope or not; nothing pushes it, and it does not move between timelines
  in Act 2. From Act 4 it comes earlier at progress thresholds, up to a limit.
- **Ideology decays proportionally toward zero**, one half-life for all three (a
  placeholder, `ideology.half_life_days`); a small leftover starts the next run at 0 (548). Adversaries can push an ideology down, below zero included.
- **Earth Tech never decays.** It only grows, and is hard to get very high.
- **Simplicity prior:** the same rule for every resource or ideology unless there is a
  specific reason for the imbalance.

## Act 1: beats

From clicking commands to programs that run whole runs (1.1 Online to 1.7 Deep Space
Telescope, and side beats 1.a-1.c): [storyline-beats.md](storyline-beats.md#act-1-beats).

## Act 2: beats

A fixed calendar spent across many runs, from The countdown to Silenced:
[storyline-beats.md](storyline-beats.md#act-2-beats).
