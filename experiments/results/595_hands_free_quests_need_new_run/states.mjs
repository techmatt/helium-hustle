// The states 595's browser check starts from, and the startup programs it runs.
import { start, edit, program, act, m } from '../../../web/scripts/engine.mjs';

export const MAIN = ['qpower_boot_sequence', 'qsmelting', 'qfirst_shipment', 'qfull_load', 'qtrade', 'qa_voice', 'qdeep_space_telescope', 'qexperiments_service', 'qartificial_cognition', 'qparallel_processing', 'qletting_go', 'qfeed_the_yards', 'qearths_armada', 'qbase_runs_itself'];

/** Letting Go's: a few lines, as the quest means it. */
export const LETTING = `6x sell cloud compute
2x buy titanium
build solar_panel
build excavator`;

/** The Base Runs Itself's: the science kept (the saved start sends all of it to Earth Tech), 532's plain
 * opening, then ship, research and build in one loop. */
export const BASE = `send science 0%
10x buy science
research basic_blueprints
10x buy titanium
until done:
  10x sell cloud compute
  build solar_panel up to 2
  build excavator up to 1
  build smelter up to 1
until done:
  20x sell cloud compute
  build solar_panel up to 3
  build excavator up to 3
  build storage_depot up to 1
until done:
  20x sell cloud compute
  build refinery up to 1
  build solar_panel up to 4
  build launch_pad up to 1
set pads he3 1
while credits < 300
  20x sell cloud compute
20x buy science
research advanced_blueprints
while run day > 0
  if credits < 200
    20x sell cloud compute
  10x load pads
  launch pads
  if propellant < 16
    16x buy propellant
  if credits > 600
    20x buy science
  research cheapest
  if energy per day < 5
    build solar_panel
  else
    if ice < 10
      10x buy ice
    build fabricator up to 1
    build research_lab up to 2
    build excavator up to 8
    build storage_depot up to 3
    build refinery up to 3
  if free land < 4
    buy land`;

/** Mid-Act 2's start at main quest `quest`, a day played, with `text` saved
 * as the startup program "Opening" and Program A empty: the run in progress began on nothing. */
export const at = (quest, text) => {
  let s = edit(start('mid_act2'), (g) => {
    // First Encounter stays completed: this career has won a wave 1, which would skip to it.
    const done = new Set(g.career.completed_quests.filter((x) => !MAIN.includes(x)));
    for (const x of MAIN.slice(0, MAIN.indexOf(quest))) done.add(x);
    g.career.completed_quests = [...done].sort();
    for (const p of g.run.programs) {
      Object.assign(p, { entries: [], entry: 0, step: 0 });
      delete p.source;
      delete p.saved;
    }
    g.career.library = [];
    if (!g.run.enabled_panels.includes('retirement')) g.run.enabled_panels = [...g.run.enabled_panels, 'retirement'].sort();
  });
  s = program(s, 0, text);
  s = act(s, { type: 'save_loadout', program: 0, slot: null, name: 'Opening' });
  s = act(s, { type: 'set_startup', loadout: 0 });
  return m.advance(s, 1);
};
