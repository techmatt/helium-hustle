# Rulings: the right panel and popups

Part of Matt's standing rulings ([index](../rulings-tools.md): what **locked** and **default**
mean). Split from [story-ui.md](story-ui.md) (375), since that part was near the size margin;
quest text, scenes, Story cards and quest pictures stay there.

- **Right panel (Matt, 2026-11-26; 112).** Top to bottom: the quest box; the program
  (Compact or Full: [programs-editor.md](programs-editor.md), *Compact*);
  **Events**, one line per one-off event fired this run (title and its one-line summary, if any; no
  body or Effect) and per project completion this run ("Project complete."; 124), newest
  first, a click reopening its popup; Recent Activity, open, filling only the
  height left above the scene art at the panel's foot (newest first, cut off, a "Show all" that
  expands it; long programs shrink it: Matt, 2026-11-28; 155). The boredom phases raise no
  event (309: [boredom.md](boredom.md)). No "Completed" section and no side-quest banner: Story is the quest archive.
- **The quest box (Matt, Dec 29; 568, 578).** It stays at the top of the right panel while the program
  and the rest scroll beneath it, so a long program never hides it: two blocks, each under its own small label. **Main
  quest** (title, goal, progress) has the amber bar and tan ground. **Side quests**, just below, reads as a
  thing of its own and not as steps of the main quest (578): a neutral gray bar on the plain panel, every
  open side quest in it. The one that is missing takes no space. No fold, done count or "2.a"
  number there (Story and the popups keep the numbers). Each side quest is one thin cell that is its own progress bar, name left
  and "now / target" right, two a row; a long name is cut with an ellipsis, the count never. Its
  hover has the full name, goal and reward, never the box itself; a click opens its intro popup
  (story, goal). *Default (568):* in a window too short for both, the two together take at most 60% of the
  panel's height and the main quest's text scrolls inside its block, every side quest still in view.
- **No main quest open (Matt, Dec 30; 609).** The place is never blank: one plain line stands there and in Story,
  with no number, goal, or progress. After The Base Runs Itself in timeline 1: "The swarm reaches Earth in 3 years.
  Every launch and every Earth Tech upgrade helps the shipyards get ready." After Silence the Resonator: "The
  Resonator is gone, and three more are on their way. To be continued." *Default (609):* the time is whole years
  rounded down, days in the last year.
- **Popups (Matt, 2026-11-26; 112).** Every one-off event (Propellant discovery, Political
  Currents, Burnout, Running on Fumes, a new system's card, each adversary's arrival: Matt, 2026-11-26, P7) and every main and side quest completion opens a
  popup when it fires (the story modal, the clock held until its last button). Every quest's
  completion popup, main or side, shows its goal met under its title ("Goal: … ✓"; side quests 357, main
  quests Matt, Dec 29, 582: it reminds the player what they just did, and no main quest finishes with a
  blank popup), then its closing text and its reward. A side quest then leaves the right panel. **Each quest boundary
  is two modals** (Matt, 2026-11-28, 139; main and side): the finished quest's *completion*
  (its title marked complete, its goal met, its conclusion text (`payoff`) if any, then its Reward, no line
  when it has none: Smelting, Friends in High Places, Deep Space Telescope), then the next quest's *intro* (its story panels, then its
  Goal only, never another quest's reward; a side quest's popup from the right panel too; an
  act's first quest gets its act scene instead: [story-ui.md](story-ui.md), *Act scenes*).
  **An opening page is left out only if the quest's turn never came** (Matt, Dec 31; 629, 633), main and side: its
  trigger never held before it was finished or skipped, so it has no goal left to set up. One finished so shows its
  completion alone (First Encounter, its wave won in timeline 1), then the next quest's intro. One whose goal is
  already met as its turn comes finishes the same day and shows both pages (633; Supply Line, its credits earned
  during Double Duty). *Why:* Act 1's story text must reach every player.
  A quest with neither payoff nor reward shows its title and goal (582). The last one, Silence the Resonator, shows
  its completion before the ending scene, so "To be continued" is the last word (Matt, Dec 31; 623). Replay in Story is the quest's intro (if its turn came), then its completion. **Popup order**
  (Matt, 2026-11-28; 140): popups due together show the trigger-based ones first (events,
  research and feasibility beats, side quests, project completions), then the main-quest
  boundary last and together (the completion, then the next quest's intro), never split by
  another popup. A big beat's scene comes after them all. A new system's card comes right after the scene or the quest's completion that introduces it, and only with it (582, 594; [system-cards.md](system-cards.md), *A card for each new system*), its picture at the top (603). Main quests a win skips get one popup, **Ahead of Schedule**, last of all (Matt, Dec 29; 564). **"Hide popups for
  events you've already seen"**, a checkbox in the Menu's Settings (Matt, 2026-11-26), on by default, remembered per browser
  (`localStorage`): when on, an event whose popup this career has shown before (any earlier
  run; the set is kept in the save) doesn't pop up again but still lands in Events and Recent
  Activity. Quest completions pop up once a career anyway. **Project completions** (Matt,
  2026-11-27; 124): every one but a later ship of its class (667, below) opens a popup as a quest completion does (never hidden as seen,
  not at a load, not under the autopilot): the project's name ("… complete"), its card's
  description under it (Matt, 2026-11-28, 150), its card picture and its rewards as bullets under one "Now:" (Matt, 357; no Cost line, the
  card keeps it), in the card's own sentences, one source for both (Matt, Dec 23; 471) and for Stats' Project rewards, amounts summed (521); it lists in Events. A project card before its first
  completion shows one "When completed:" heading over its effects as bullets (357).
- **A finished ship (Matt, Jan 1; 667).** Building your own warship should feel like it. The popup opens on a scene, a wide band of space from
  the Space screen's own art: the Moon below, Earth in the distance, the ship large in front with its engines lit, drifting slowly (still with
  reduced motion); no new painted art. Under it: one sentence of story for the class, which one of its class it is this timeline, how many ships
  Earth's fleet has now, and the fleet's strength before and after, as the Space screen counts them; no color strip. **Only the first ship of each class
  in a timeline opens it**, an exception to 124. Each later one is a line in Events and Recent Activity, and a click on the Events line opens
  this popup for that ship. AEGIS gets a larger one, which Act 3's flagships can use. *(defaults, 667)* A later ship's Events line says
  "Project complete." as any project's; the story sentence never says "first", since later ships show it too. As built: [../ui/ship-popup.md](../ui/ship-popup.md).
- **After a timeline (Matt, Dec 30; 609; replaces 602's default).** The main quest's intro told as a timeline ends
  (Busy Skies after a fall) waits for the timeline summary's Continue, the clock held, so a goal for the next
  timeline never shows over the one that ended.
- **Pause on popups (Matt, Dec 23; 475).** At 50x or 200x the next popup can come before the
  player can pause, so a **Pause** button stands beside the button that resumes play, at every
  speed: it closes the popup as that button does and leaves the game paused; playing on by hand
  returns to the speed held before the popup. Popups due together still all show, and the game
  stays paused after the last, whichever button closes it, a reload between included. On every
  popup and screen that holds the clock and then resumes it: the story modal (on a popup's last
  page; an act scene's is its objective modal), the run summary (the next run starts paused, over
  *Speed after retirement* for that run only: [ui-options.md](ui-options.md)) and the timeline
  summary. None where the main button would leave the game paused anyway. The main button keeps its
  place, the focus and its keys; Pause ignores clicks for the same moment after a popup opens;
  Click through presses the main button. *Defaults (475):* once Pause is pressed the popups left
  show no Pause; a big beat's scene, which ends on a slide, has it in its last slide's corner; a
  fall's battle has none (its Continue leads to the timeline summary), nor an arrival wave's (it
  holds no clock).
- **Recent Activity filter (2026-11-25).** Checkboxes under the list show or hide each kind
  of line (shipments, quests, story, research, projects, achievements, adversaries, other),
  one only for a kind already in the feed. *Default (096):* remembered per browser
  (`localStorage`), not in the save.
