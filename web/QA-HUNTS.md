# The hunts' browser scripts

Each bug hunt left the script that drove the page over what was new then. They are kept to run
again when the same area changes. What `npm run qa` itself plays: [QA.md](QA.md).

A script that only checks numbers needs no browser: `web/scripts/engine.mjs` is the built engine in Node
([TESTING.md](TESTING.md)).

Run one from the repo root against a `vite preview` of a static build:
`HH_URL=http://localhost:<port>/ node experiments/results/<item>/<script>`. Unless a row says
otherwise it takes `HH_WIDTH`, `HH_THEME` and `HH_ONLY` (the steps' letters; without it 399's runs
A-E and 381's A-D, so give `HH_ONLY=ABCDEFG` for all of either; 341's A-D, its E and F by name). A script's header says what its
steps check; 399's leaves out F and G. 632 replaced the Menu's named saves, restart points and "Start a new
career…": 399's steps that press them, and 446's A, stop there, and
`632_splash_slots_modes_checkpoints/check.mjs` (its parts in its header) drives what took their place.

| Script (under `experiments/results/`) | Steps, time | What it drives |
|---|---|---|
| `656_bug_hunt/hunt.mjs` | A-F, one a run (its argument; `HH_ONLY` unread), 1-3 min each | 639-655: a broken `load` line through an import, a delete and undo, a Clear and undo, Restart, a reload, a retirement and two tabs on one day (A), the Retirement page against the run that begins (B), Launch Pads with and without Market Awareness (C), the Variables panel and the Adversaries cards at odd sizes (D), an `else` lined up under real keys (E), breaks inside blocks, twice over, renamed for, jumped and retired on (F) |
| `638_bug_hunt/hunt.mjs` | A-G, ~8 min | 618-637: slots, checkpoints and refreshes in random order against a model of what each must hold (A, takes a seed), the page lost during an import, a load and a delete (B), two tabs (C), storage full (D), the splash at seven sizes, mashed and with reduced motion (E), renames at a broken line and under a press (F), 635's talents on both Data Centers (G) |
| `617_bug_hunt/hunt.mjs` | A-H, ~5 min | 585-616: click-to-fix paused and at 10x, its undo, the text warning (A), Blocks' Edit box (B), a save from before 609 set aside (C; its header says how to make the file), the fall battle by battle and reload by reload (D, G), a later timeline's wave paused, reloaded and left (E), every tile of three starts (F), a minute at 3x by hand (H) |
| `584_bug_hunt/hunt.mjs` | A-H, ~5 min | 571-583: Overclock at its limit (A), with the Boost and the talent and short of regolith (G), Meditation Gardens run by a program and short of energy (B), Compact (C), a drag, a breakpoint and real speed in it (H), the main quest line from an old save, on a run's last day and through a win (D), a skipped line's reason (E), Fringe Research after a gap (F) |
| `570_bug_hunt/hunt.mjs` | A-H, ~3 min | 553-569: `set pads`, `prioritize` and a Load Pads ending gone since 663 (its checks fail now) in Text, Blocks and the right panel (A), the quest box through quests, popups and window sizes (B), the teaching quests and why a run counts or not (C), fleets against Busy Skies and Space (D), Act 1's research, speeds and locked lines (E), the hands-free markers (F), `set speed` as its research lands (G), locked rows and ship cards at four widths (H). `engine.mjs` beside it (no browser, ~20 s): the pad lines on random games, text round trips, completion |
| `552_bug_hunt/hunt.mjs` | A-I, ~5 min | 536-551: the Drydock over three copies and a retirement (A), ideology's cutoff (B), the opening's cards (C), fleets of one, two and three colors, a wave lost and one won (D), every tile late in a timeline (E), program tabs through each way a run ends (F, G), the stipend, the starter projects and their popups (H), a new game at real speed (I) |
| `516_bug_hunt/hunt.mjs` | A-H, ~1 min | 494-515: ideology ranks at +12, −4, −15 and 0 on five pages (A), land's price and the Mining Charter (B), Retirement's rows against the run that begins (C), pads and the Mass Driver's states (D), Earth Tech's hovers and names (E), several-tab `assign` and the boxes' hovers in Blocks (F), a short resource's shares (G), a drafted talent's notice, Earth Tech's gains, the Timeline chart's label and Space's clock (H) |
| `493_bug_hunt/hunt.mjs` | A-G, ~2.5 min | 480-492: typed variables and blank lines (A), programs changing each other (B), Act 1's market (C), the shown numbers against what they give (D), Earth Tech's hovers (E), random typing (F), "code…" (G) |
| `478_bug_hunt/hunt.mjs` | A-D, ~3 min | 461-477: ATLAS's card, price, effects and retirement, every panel naming them (A); Pause on a scene, two at once, a summary, a fall, a reload (B); "New game from…" with a startup program (C); every new program line in Text and Blocks, its pickers changed (D) |
| `458_bug_hunt/hunt.mjs` | A-G, ~2.5 min | 447-456: the Cortex's two-way lines, drafts and old setups (A); the three researches, Cheats off (B); `until done` on two tabs, edited and loaded over (C); Earth Tech's grants (D); Boomtown (E); every panel and its cut names (F); edits under the pointer in Text, a respec while paused (G) |
| `446_bug_hunt/hunt.mjs` | A-H, ~4 min | 426-445 against each other: a save from before 444, loaded and restarted (A; the engine refuses it since 464); Clear and its undo against the Library, loads, a reload and a retirement (B); held back and failed loads in `else if` and at 200x (C); several processors (D); Earth Tech's figures against the tracks' day and gap (E); the planner, Ideologies' breakdown, Uptime (F); every panel at both widths (G); keys after a checkbox or a list, a half-typed count, `set speed` (H) |
| `425_bug_hunt/hunt.mjs` | A-F, ~4 min | 401-424 from Act 2's timeline-4 checkpoint: line results (each kind's grip and hover against the view, an edit, no processors, Restart, a reload), breaks (at 10x, under the Menu, alone, in a `while`, two tabs, a jump, a Text draft, a failed load once per line, the notice gone on resume), the tab row with long names, Ctrl+S in the Save-as box and a count box, every All instructions hover card inside the window, Ideologies' tally against the scores, every panel's header row, odd input (− / + and Space mashed, a resize under a card, a break beside a retirement) |
| `399_bug_hunt/hunt.mjs` | A-G, ~3 min | The Menu and storage (381-398): the three tabs with many saves, odd input on loads, reloads at 10x and a second tab against the action count and fingerprint, a `hh.save` whose stored actions are gone, Wipe everything, the Library against a Text draft, the three files' imports twice over (A-E); Text mode's colors and gutter against the text scrolled four ways, Tab, Shift+Tab and Ctrl+Z over selected lines, a keystroke's draw time, every pad form, Blocks and back (F); two tabs opened at once on a playing game (G) |
| `381_bug_hunt/hunt.mjs` | A-G, ~2 min a width | 342-378: the Cortex draft (ranks taken and taken back while paused, a reload, Resume, a retirement and a jump with one open; reads `hhDebug.view()`), the career-wide pickers, Restart (Text and Blocks, dirty, mashed, an empty program), every tile audited, Space's overlay, the page without `?dev`, Text Apply against the Variables panel |
| `341_bug_hunt/hunt.mjs` | A-D, ~2.5 min; `HH_ONLY=E` ~1 min (timeline 2's wave 1 to its end at real speed), `HH_ONLY=F` ~2 min (Space field's scout fights) | 330-340: a fall's wave as flocks (the camera's framing, frames, a resize and a reload mid-wave, Skip mashed), timeline 2's waves 1 and 2 won and the hull carried between them, Programs' rows through their statuses in both lists and the instruction filter, the project cards with the Ships group |
| `329_bug_hunt/hunt.mjs` | | The fall, the Alert card, variables, 322's deferred rows, shots per width and theme |
| `329_bug_hunt/frames.mjs` | `HH_ONLY` alone (`G` times each glyph's first draw) | A slow frame's long-animation-frame breakdown |
| `322_bug_hunt/hunt.mjs` | A-E, ~4 min | 299-321: ATLAS from his notice through a retirement, `while` programs (Text, Blocks and back), the arrival battle's frame times through a resize and a reload, Act 2's panels after 60 days, the Achievements grid in both acts; logs page errors and the heap a step |
| `292_bug_hunt/hunt.mjs` | A-E, ~2 min | 288-290: Act 1's end from the Telescope's checkpoint and the Timeline view's run 2, Earth Tech's popup on a row reached by cheat, the Cortex (talents, a saved setup, respec, load, a retirement, a reload, every tip), Ideologies and Achievements with cheats on and off, the then new program readings in Text mode |
| `280_bug_hunt/drive.mjs` | ~12 min; `HH_WIDTH` | The live autoplayer at 200x through three timelines (`toAct2` its route into Act 2) |
| `280_bug_hunt/odd.mjs` | ~1 min; `HH_WIDTH` | Reloads mid-fight and mid-fall, the summary in the fight's takeover |
| `280_bug_hunt/paths.mjs` | ~1 min a width; no `HH_ONLY` | Earth Tech maxed by a grant |
| `280_bug_hunt/battle.mjs` | ~2 min; no `HH_ONLY` | A lost wave and a near-even one, the summary read, a reload |
| `280_bug_hunt/round2.mjs` | ~1 min | Over-cap cards, every Cortex tip |

252's own copies of 280's scripts no longer reach Act 2.

**Fuzz tests, no browser:** hh-core's `tests/program_fuzz.rs` (random programs edited as they run),
`until_done_fuzz.rs` (blocks against a second reading of the rule), `line_says_fuzz.rs` (what random programs'
lines say of themselves), `cortex_fuzz.rs` (random talent play keeps a legal tree) and `npm run unit`'s block edits.
