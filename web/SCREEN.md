# web: the screen

What the client shows and where each part lives in `web/src/ui/`. Split from
[README.md](README.md) (build, theme, using it, source); the views' own pages are under
`docs/ui/` (as [programs.md](../docs/ui/programs.md), [space.md](../docs/ui/space.md)).

`Root.tsx` draws the splash screen (`Splash.tsx`, the mode view in it, over `SplashBackground.tsx`, the painting and its motion;
[docs/ui/menu.md](../docs/ui/menu.md)) or the game (`App.tsx`), below.

Three columns, a status bar:

- **Left** (`Left.tsx`): the title, the nav grid (`content/nav.json`, by `navSlots.ts`; a dot marks a tile new this run or
  its panel holding something new; Launch Pads' green while a pad is ready, red while one
  has No cargo, yellow while one is full but short of propellant or energy), the speed buttons, Resources (amount / cap and the rate a day; "+9 CAP"
  muted, "−7 SHORT" red; a click opens the last day's sources and sinks), the ideology
  ranks once Ideologies is unlocked, then the Adversaries tracker (`adversaries.tsx`).
- **Middle:** a starry sky, then the active panel, each in the file of its name in `ui/` but Achievements (`Story.tsx`) and Adversaries (`adversaries.tsx`). Buildings (`Buildings.tsx`): the Land bar,
  then the categories' sections packed into rows by fit (`sectionPack.ts`), one fold per
  row. A click on an affordable card (outlined in green) builds one (Shift: up to ten;
  ignored for 0.5 s after a popup closes); any other says why it can't. Lines and prices
  hover their math.
  Research cards work the same way (no outline). Commands: a card per verb, a target
  dropdown. Pad cards tint their head: green Ready, yellow Paused or No cargo, red full but
  short of fuel. Stats: this run's tiles (`RunTiles.tsx`, Retirement's too) beside Boredom by source, every other
  resource's breakdown (`Breakdown.tsx`: a row opens the card of what it names, a building's gives its count) in packed columns (`Packed.tsx`, `columnPack.ts`), Runs compared, Active modifiers. Retirement: [retirement.md](../docs/rulings/retirement.md), *The Retirement page*; its boredom forecast
  is `RetireForecast.tsx` (`forecastText.ts` rounds the distance and holds it from flickering). Story (`Story.tsx`): the quest archive, a spine of main-story beats under
  painted act bands, side quests off it (docs/rulings/story-ui.md, *Story cards*);
  Achievements: the grid (282), rows of six with each entry's progress and each row's reward.
- **Right** (`Right.tsx`): the quest box, the main quest's block over the open side quests' (small progress
  cells), which stays put while the rest (`.col-right`) scrolls; program tabs A to E (each
  the engine's status light, and a ⚙ count with processors: "B ⚙1") with processors −/+,
  Reset, Compact (a long program's lines in a short window, `useCompact`; Full turns it off) and an Editor link to the Programs view (whose Library panel, `Library.tsx`, saves and
  loads programs, 344); a line per
  instruction (`ProgramLines.tsx`, row editors in `ProgramLogic.tsx` and, for typed text, `ProgramText.tsx`, their wording in
  `programWords.ts`), dragged to reorder,
  tinted by today's outcome, the next line framed. Above 10x a redraw covers several days:
  each line shows its outcome over them (`advance_run`'s `lines`). Below the program:
  Events (each one-off and project completion this run, `events.ts` `eventLines`, a click
  reopening its popup) and Recent Activity, each fold with an unread count (docs/rulings/story-popups.md, *Right panel*); at the foot the quest picture (else
  the horizon; small while the program is Compact), Recent Activity filling the height above it (Show all).
- **Bottom:** the calendar line ("Timeline 4 · 2124 · Run 2 · Uptime: 9 years, 113 days", the full
  date and the uptime in days in its hover; before the reveal "Year 2 · Run 1 · Uptime: …"; years until arrival only in Space and the Timeline view, 258), Boredom and Energy with their rates
  (in Act 1 boredom is a plain number with its daily rate; from Act 2 a bar against its cap,
  "retires tomorrow" the day before a retirement); with Cheats on, the autoplayer's
  On/Off and Click through (`ui/Autoplay.tsx`, [README.md](README.md), *The autoplayer*).
- **Takeover views** (`Takeover.tsx`, listed in `ui/App.tsx`): a large view over the middle
  and right columns, under its one-row header (`PanelHeader`: title · help line, a stat
  chip, right-end controls: Programs' hands-free marker, 593; 415); the game runs on behind it. Esc or a nav tile closes one; a component outside App
  opens one through `ui/views.ts` (`openPrograms`, `openSpace`: the swarm card's Space link). Users: the Cortex
  (`Cortex.tsx`, `CortexSocket.tsx`, `CortexTheorems.tsx`, its hover `CortexTip.tsx`; layout, decoration, CSS: `cortex*.ts`; its Talents library of saved setups,
  `TalentsLibrary.tsx`, 360; planner mode, `cortexPlanner.ts`, 432: [docs/ui/cortex.md](../docs/ui/cortex.md); its nav tile, with the green point
  dot, shows once the quest Artificial Cognition is done), Earth Tech (`EarthTechView.tsx`, `EarthTechNode.tsx`, its nav tile), Chorus Tech (`ChorusView.tsx`, its nav tile), the
  Timeline (`TimelineView.tsx`, its nav tile), the Space screen (`SpaceView.tsx`, its nav
  tile; arrival waves in `ArrivalBattle.tsx`, replayed over the page by `WaveBattle.tsx`; both drawn as flocks by `ui/flock/`: `world.ts`
  the picture, `wave.ts` a wave's replay, `space.ts` the field's fleet; the readouts
  `BattleView.tsx`) and
  **Programs** (`Programs.tsx`):
  Text (`TextEditor.tsx`; its drafts `textDraft.ts`, its lines' statuses `textStatus.ts`) and Blocks, the gutter (`Gutter.tsx`) and All instructions
  (`Instructions.tsx`: one entry per shape, the filter in `instructionRows.ts`, the hover
  placed by `helpPlace.ts`; docs/ui/programs-instructions.md).
- **Modals**, each holding the clock: the run summary (`RunSummary.tsx`; the ended run's last state behind
  it, saved with it); the story modal (`story.ts` `tellPages`, unit-checked; an act scene's slides `Scene.tsx`) at a main-quest
  change, a side quest's or project's completion (a ship's with its scene, `ShipScene.tsx`, and only its class's first in a timeline) and each one-off event, the new task last
  (a new game: the first quest's; the autopilot: none; a load: a saved chain's unread pages;
  after a summary, once closed). The fall (its battle, story and timeline summary) holds it
  too; an arrival wave's battle (`store.wave`) holds none (338), only waiting behind a story
  page. `held()` in `store.ts` is the one test (`runTicks`, `act`, `setSpeed`, Click
  through), and `heldBy()` names the screen in a refusal. A new screen that holds the clock ends
  through `playOn` and draws `PopupPause` (`common.tsx`) beside its main button (475).
- **UI text the web builds around figures** (the timeline records in `timelineData.ts`
  `passesDown`, the timeline summary in `Saga.tsx`) is TS, not content: `content/prose.md`
  doesn't carry it.

Rates are per day; dates read "Year 4, day 112" (`format.ts`), in Act 2 "2134, day 40"; a run's
length "9 years, 113 days" (`uptimeText`), other durations in days; resource lists on cards follow the Resources
panel's order (`ui/resourceOrder.ts`); numbers past 10,000 use K/M/B/T. **"New" markers** are the UI's own, not
state: what is visible when a run starts (or the page loads) is the baseline; anything
revealed later in the run gets an accent edge (cards, rows) or dot (nav tiles) until
hovered or opened (`freshKeys.ts`). A research once bought or a project once completed carries
no marker (431): behind "Hide completed" nothing could clear it, and its tab's dot stayed on.
