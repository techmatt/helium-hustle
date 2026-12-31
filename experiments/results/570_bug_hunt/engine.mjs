// 570's bug hunt, the checks that need no browser: the built engine in Node (web/scripts/engine.mjs). From
// the repo root, ~20 s:   HH_ONLY=ABCDEFG node experiments/results/570_bug_hunt/engine.mjs
// Exit 1 on a FAIL. Steps:
//  A  `set pads <good> N`, `set pads all N` on random pads against a second reading of the rule
//     (counts, the fewest pads switched, cargo back in stock, timer and pause kept, a rerun that
//     changes nothing, the hover's split against what the pads did)
//  B  the same line with variables for the good and the number, odd values, and in `until done:`
//  C  `load pads ... above`: no good ever taken under its reserve, on random stocks
//  D  lines read back as written (Text -> entries -> Text), and what each bad line says
//  E  every prefix of each line: the gray completion and the instruction panel's lines read clean
//  F  `prioritize` with `set pads all`, with the priority set by hand, and across a retirement
//  G  what ends a hands-free run by hand, and the teaching quests' reasons run by run
import { m, start, view, act, can, days, day, edit } from '../../../web/scripts/engine.mjs';

const ONLY = process.env.HH_ONLY ?? 'ABCDEFG';
let failed = 0;
const check = (step, name, ok, detail = '') => {
  if (!ok) failed++;
  if (!ok || process.env.HH_ALL) console.log(ok ? 'PASS' : 'FAIL', `${step}:`, name, typeof detail === 'string' ? detail : JSON.stringify(detail));
};
const note = (step, ...x) => console.log('NOTE', `${step}:`, ...x.map((y) => ((typeof y === 'string' ? y : JSON.stringify(y)).replaceAll('\n', ' / '))));

let seed = 570;
const rand = (n) => {
  seed = (Math.imul(seed, 1103515245) + 12345) & 0x7fffffff;
  return Math.floor((seed / 0x80000000) * n);
};
const pick = (list) => list[rand(list.length)];
const GOODS = ['he3', 'titanium', 'circuits', 'propellant'];
const NAMES = { he3: 'helium-3', titanium: 'titanium', circuits: 'circuit boards', propellant: 'propellant' };
const fx = (n) => n.toFixed(6);
const state = (s) => JSON.parse(s);
/** What a line's hovers say, a row id and its values each. */
const words = (hovers) => hovers.flatMap((h) => h.said ?? []).map((x) => `${x.row} ${Object.values(x.vars ?? {}).map((y) => Object.values(y)[0]).join(' ')}`).join(' | ');

const read = (s, text, i = 0) => JSON.parse(m.parse_program_text(s, text, i));
/** Program `i` from text; throws on a red line. */
const program = (s, i, text, processors = null) => {
  const p = read(s, text, i);
  const red = p.lines.map((x, k) => ({ ...x, line: k + 1 })).filter((x) => x.status === 'red');
  if (red.length) throw new Error(`red: ${red.map((x) => `${x.line}: ${x.reason}`).join('; ')} in ${text}`);
  let next = act(s, { type: 'set_program', program: i, entries: p.entries });
  if (processors !== null) next = act(next, { type: 'set_processors', program: i, processors });
  return next;
};
/** Act 2's start with these pads, no buildings but them, a stock and no other program. */
const base = start('act2_start');
const withPads = (pads, { stock = 100, priority = GOODS, more = () => {} } = {}) =>
  edit(base, (g) => {
    g.run.buildings = pads.length ? { launch_pad: { owned: pads.length, active: pads.length, bonus: 0, free: 0, unpaid: 0 } } : {};
    g.run.buildings.data_center = { owned: 5, active: 5, bonus: 0, free: 5, unpaid: 0 };
    g.run.buildings.storage_depot = { owned: 10, active: 10, bonus: 0, free: 0, unpaid: 0 };
    g.run.buildings.battery = { owned: 10, active: 10, bonus: 0, free: 0, unpaid: 0 };
    g.run.pads = pads.map((p) => ({ good: p.good, paused: !!p.paused, cargo: fx(p.cargo ?? 0), cooldown: p.cooldown ?? 0 }));
    g.run.loading_priority = [...priority];
    for (const x of GOODS) g.run.resources[x] = fx(typeof stock === 'function' ? stock(x) : stock);
    g.run.resources.energy = fx(200);
    g.run.resources.processors = fx(5);
    for (const p of g.run.programs) Object.assign(p, { entries: [], processors: 0, entry: 0, step: 0 });
    more(g);
  });
const randomPads = () =>
  Array.from({ length: rand(9) }, () => {
    const good = rand(4) === 0 ? null : pick(GOODS);
    const back = good && rand(4) === 0;
    return { good, paused: rand(5) === 0, cargo: good && !back ? rand(3) * 7 : 0, cooldown: back ? 2 + rand(5) : 0 };
  });
const shuffled = (list) => list.map((x) => [rand(1e6), x]).sort((a, b) => a[0] - b[0]).map((x) => x[1]);
const padsOf = (s) => state(s).run.pads;
const counts = (pads) => Object.fromEntries(GOODS.map((x) => [x, pads.filter((p) => p.good === x).length]));
const split = (n, pads, priority) => {
  const want = Object.fromEntries(GOODS.map((x) => [x, 0]));
  let left = pads;
  for (let k = 0; k < n && left > 0; k++) for (const x of priority) if (left > 0) (want[x]++, left--);
  return want;
};

const steps = {};
steps.A = () => {
  for (let t = 0; t < 400; t++) {
    const pads = randomPads();
    const priority = shuffled(GOODS);
    const all = rand(2) === 0;
    const good = pick(GOODS);
    const n = rand(all ? 5 : 10);
    const s0 = withPads(pads, { priority });
    const line = all ? `set pads all ${n}` : `set pads ${NAMES[good]} ${n}`;
    const s = program(s0, 0, line, 1);
    const hover = JSON.parse(m.program_line_hovers(s, 0, 0));
    const next = day(s);
    const was = counts(pads);
    const now = counts(padsOf(next));
    const want = all ? split(n, pads.length, priority) : { ...was, [good]: Math.min(n, pads.length) };
    const where = { line, pads, priority, now };
    if (all) check('A', 'all: the split', GOODS.every((x) => now[x] === want[x]), where);
    else {
      check('A', 'one good: exactly N, or every pad', now[good] === want[good], where);
      check('A', 'one good: no other good gains', GOODS.every((x) => x === good || now[x] <= was[x]), where);
    }
    const switched = pads.filter((p, i) => p.good !== padsOf(next)[i].good).length;
    const bare = pads.length - Object.values(was).reduce((a, b) => a + b, 0);
    const over = GOODS.reduce((a, x) => a + Math.max(0, was[x] - want[x]), 0);
    const under = GOODS.reduce((a, x) => a + Math.max(0, want[x] - was[x]), 0);
    if (all) check('A', 'the fewest pads switch', switched === Math.max(over, under), { ...where, switched, bare });
    pads.forEach((p, i) => {
      const q = padsOf(next)[i];
      check('A', 'the pause and the timer stay', q.paused === p.paused && q.cooldown === Math.max(0, p.cooldown - 1), { where, i, q });
      if (q.good === p.good) check('A', 'a kept pad keeps its cargo', Number(q.cargo) === (p.cargo ?? 0), { where, i, q });
      else check('A', 'a switched pad is empty', Number(q.cargo) === 0, { where, i, q });
    });
    for (const x of GOODS) {
      const back = pads.reduce((a, p, i) => a + (p.good === x && padsOf(next)[i].good !== x ? (p.cargo ?? 0) : 0), 0);
      check('A', 'cargo goes back', Number(state(next).run.resources[x]) === 100 + back, { where, x, has: state(next).run.resources[x], back });
    }
    const again = day(next);
    check('A', 'a rerun changes nothing', padsOf(again).every((p, i) => p.good === padsOf(next)[i].good), where);
    const said = words(hover);
    if (all && pads.length) {
      const none = pads.length - Object.values(want).reduce((a, b) => a + b, 0);
      check('A', 'the hover names the split', GOODS.every((x) => want[x] === 0 || said.includes(`${want[x]} `)) && (none === 0 || said.includes(`${none} No cargo`)), { said, want });
    }
    if (t < 6) note('A', line, said, view(next).programs[0].results?.[0] ?? null);
  }
  for (const [n, pads] of [[2, []], [3, [{ good: 'he3' }]], [4, [{ good: 'he3' }, { good: null }]]]) {
    const s = day(program(withPads(pads), 0, `set pads helium-3 ${n}\nidle`, 2));
    note('A', 'short of N', n, pads.length, view(s).programs[0].results, view(s).programs[0].status);
  }
};

steps.B = () => {
  const four = [{ good: 'he3', cargo: 5 }, { good: null }, { good: 'titanium', cooldown: 3 }, { good: null }];
  for (const text of [
    'var NUM = 2\nvar GOOD = titanium\nset pads GOOD NUM',
    'var NUM = 2.7\nset pads titanium NUM',
    'var NUM = 0\nNUM = NUM - 1\nset pads titanium NUM',
    'var NUM = 0\nset pads all NUM',
    'var NUM = 3000000000\nset pads titanium NUM',
    'var NUM = 9999999999\nset pads all NUM',
    'var GOOD = credits\nset pads GOOD 2',
    'var GOOD = regolith\nset pads GOOD 2',
    'var AXIS = nationalist\nset pads AXIS 2',
    'var NUM = 0\nLIST = [1, 2, 3]\nNUM = LIST[run number]\nset pads all NUM\nload pads above NUM',
    'until done:\n  set pads titanium 9\nidle',
    'until done:\n  set pads all 9\nidle',
    'until done:\n  set pads titanium 1\n  set pads helium-3 9\nidle',
    'until done:\n  prioritize titanium\n  set pads all 1\n  load pads above 5\nidle',
    '2x set pads titanium 2',
    'if titanium > 3:\n  set pads titanium 2\nelse:\n  prioritize titanium, helium-3',
  ]) {
    try {
      const p = read(withPads(four), text);
      const red = p.lines.filter((x) => x.status === 'red').map((x) => x.reason);
      if (red.length) {
        note('B', text, 'RED', red);
        continue;
      }
      let s = program(withPads(four), 0, text, 1);
      const trail = [];
      for (let k = 0; k < 4; k++) {
        s = day(s);
        const x = view(s).programs[0];
        trail.push([padsOf(s).map((q) => q.good ?? '-').join(' '), x.entry, (x.results ?? []).filter(Boolean).map((r) => `${r.kind}${r.why ? `: ${JSON.stringify(r.why)}` : ''}`).join(' | ')]);
      }
      note('B', text, trail, words(JSON.parse(m.program_line_hovers(s, 0, text.split('\n').findIndex((l) => l.includes('pads'))))));
    } catch (e) {
      note('B', text, 'THREW', String(e));
      failed++;
    }
  }
};

steps.C = () => {
  for (let t = 0; t < 400; t++) {
    const pads = randomPads();
    const stock = Object.fromEntries(GOODS.map((x) => [x, rand(120)]));
    const good = rand(2) === 0 ? pick(GOODS) : null;
    const pct = rand(2) === 0;
    const n = pct ? rand(120) : rand(110);
    const viaVar = rand(3) === 0 && !pct;
    const line = `load pads${good ? ` ${NAMES[good]}` : ''} above ${viaVar ? 'KEEP' : n}${pct ? '%' : ''}`;
    const text = `${viaVar ? `var KEEP = ${n}\n` : ''}${rand(2) ? `${2 + rand(4)}x ` : ''}${line}`;
    let s = program(withPads(pads, { stock: (x) => stock[x], priority: shuffled(GOODS) }), 0, text, 1 + rand(3));
    const caps = Object.fromEntries(view(s).resources.map((r) => [r.id, Number(r.cap)]));
    const next = days(s, 3);
    for (const x of GOODS) {
      const now = Number(state(next).run.resources[x]);
      const keep = pct ? (caps[x] * n) / 100 : n;
      check('C', 'never under the reserve', now >= Math.min(stock[x], keep) - 0.001, { text, x, had: stock[x], now, keep, pads });
      if (good && x !== good) check('C', 'a named good is the only one taken', now === stock[x], { text, x, had: stock[x], now });
      const carried = padsOf(next).filter((p) => p.good === x).reduce((a, p) => a + Number(p.cargo), 0) - pads.filter((p) => p.good === x).reduce((a, p) => a + (p.cargo ?? 0), 0);
      check('C', 'what left the stock is on the pads', Math.abs(stock[x] - now - carried) < 0.001, { text, x, had: stock[x], now, carried, pads });
    }
  }
};

export const LINES = [
  'set pads helium-3 2', 'set pads all 5', 'set pads circuit boards 0', 'prioritize titanium', 'prioritize propellant, helium-3, titanium',
  'load pads', 'load pads titanium', 'load pads above 25%', 'load pads titanium above 100', '3x load pads above 0', 'launch pads helium-3', '2x launch pads',
  'focus industry, society', 'focus space', 'assign processors A 1, C all', 'assign processors this 2, B 1', 'set mass driver titanium', 'set mass driver no cargo',
  'set speed 200x', 'set speed pause', 'fund foundation grant credits 20', 'fund orbital drydock titanium 5 up to 2', 'fund rationalists up to rank 3', 'research cheapest below 500', 'pay atlas 50%',
  'send science 40%', 'load "X" into this', 'load {idle; set pads all 2; prioritize titanium, helium-3} into C', 'load {} into B', 'retire', 'build launch pad up to 4', 'run smelter 0', 'buy land up to 40',
];
steps.D = () => {
  const s = withPads([{ good: null }]);
  for (const line of LINES) {
    const p = read(s, line);
    if (p.lines[0].status === 'red') {
      check('D', `reads: ${line}`, false, p.lines[0]);
      continue;
    }
    const back = m.program_text(JSON.stringify(p.entries)).trim();
    check('D', 'reads back the same', JSON.stringify(read(s, back).entries) === JSON.stringify(p.entries), { line, back });
    if (back.toLowerCase() !== line.toLowerCase()) note('D', line, '->', back);
  }
  for (const bad of [
    'set pads', 'set pads all', 'set pads 5', 'set pads titanium', 'set pads titanium up to 2', 'set pads all up to 2', 'set pads titanium all', 'set pads all all', 'set pads titanium, helium-3 2', 'set pads titanium 2%',
    'set pads titanium -1', 'set pads titanium 1.5', 'set pads regolith 2', 'set pads no cargo 2', 'set pads bananas 2', 'set pad titanium 2', 'set pads titanium 2 up to 3',
    'prioritize', 'prioritize titanium, titanium', 'prioritize titanium,', 'prioritize titanium helium-3', 'prioritize regolith', 'prioritize all', 'prioritize titanium, bananas', '2x prioritize titanium',
    'load pads above', 'load pads above 5.5', 'load pads above -3', 'load pads above all', 'load pads titanium, helium-3 above 5', 'load pads above 25 %', 'launch pads above 5', 'load pads above 25% titanium', 'load pads up to 5', 'load pads above 5 up to 6',
    'focus industry industry', 'focus bananas, industry', 'assign processors A 1, A 2', 'set speed 5x', 'set pads GOOD 2', 'set pads titanium N',
  ]) {
    const p = read(s, bad);
    note('D', bad, '=>', p.lines[0].status === 'red' ? p.lines[0].reason : ['READS AS', m.program_text(JSON.stringify(p.entries)).trim()]);
  }
};

steps.E = () => {
  const s = withPads([{ good: null }, { good: 'he3' }]);
  const seen = new Set();
  for (const line of LINES)
    for (let k = 1; k <= line.length; k++) {
      const text = line.slice(0, k);
      if (seen.has(text)) continue;
      seen.add(text);
      const c = JSON.parse(m.program_complete(s, text, 0, 0));
      if (!c) continue;
      const done = text.slice(0, text.length - (c.back ?? 0)) + c.insert;
      const p = read(s, done).lines[0];
      if (p.status === 'red' && !/<|,\s*$|\{|"/.test(done)) note('E', `"${text}" completes to "${done}", red:`, p.reason);
    }
  const items = JSON.parse(m.program_instructions(s, '', 0, 0)).flatMap((g) => g.items);
  const flat = (x) => [x, ...(x.choices ?? []), ...(x.forms ?? []).flatMap(flat)];
  for (const it of items.flatMap(flat)) {
    if (!it.text) continue;
    const red = read(s, it.text).lines.filter((l) => l.status === 'red');
    if (red.length) note('E', 'an instruction inserts a red line', it.label ?? it.name, it.text, red[0].reason);
  }
  note('E', 'pads entries', items.filter((x) => /pads|prioritize/.test(x.label)).map((x) => [x.label, x.text, (x.choices ?? []).map((c) => c.text ?? c), (x.forms ?? []).map((f) => [f.label, f.text])]));
};

steps.F = () => {
  const three = [{ good: null }, { good: null }, { good: null }];
  let s = program(withPads(three), 0, 'prioritize propellant, circuit boards\nset pads all 1', 1);
  s = days(s, 2);
  check('F', 'prioritize first, then the split follows it', padsOf(s).map((p) => p.good).sort().join() === 'circuits,he3,propellant', padsOf(s));
  s = act(s, { type: 'set_loading_priority', goods: ['titanium', 'he3', 'circuits', 'propellant'] });
  check('F', 'the priority by hand stands until the line runs again', state(s).run.loading_priority[0] === 'titanium', state(s).run.loading_priority);
  s = day(s);
  note('F', 'after the line runs again', state(s).run.loading_priority, state(s).run.pads.map((p) => p.good), state(s).run.hand ?? null);
};

const quest = (id, more = () => {}) =>
  edit(start('mid_act2'), (g) => {
    const chain = ['qpower_boot_sequence', 'qfirst_shipment', 'qsmelting', 'qtrade', 'qfull_load', 'qa_voice', 'qdeep_space_telescope', 'qexperiments_service', 'qartificial_cognition', 'qparallel_processing', 'qletting_go', 'qfeed_the_yards', 'qearths_armada', 'qbase_runs_itself'];
    const done = new Set(g.career.completed_quests);
    for (const q of chain.slice(0, chain.indexOf(id))) done.add(q);
    for (const q of chain.slice(chain.indexOf(id))) done.delete(q);
    g.career.completed_quests = [...done].sort();
    more(g);
  });
const standing = (s) => {
  const v = view(s);
  return [v.quest?.id, v.quest?.run, v.quest?.progress, v.quest?.sub_objectives?.map((x) => `${x.id} ${x.done} ${x.progress?.now}/${x.progress?.target}`)];
};
steps.G = () => {
  let s = quest('qletting_go');
  note('G', 'Letting Go opens in a run under way', standing(s));
  s = program(s, 0, '3x sell cloud compute');
  s = act(s, { type: 'save_loadout', program: 0, slot: null, name: 'Opening' });
  const slot = view(s).library.findIndex((l) => l.name === 'Opening');
  s = act(s, { type: 'set_startup', loadout: slot });
  note('G', 'marked mid-run', standing(s));
  const { s: next, why } = can(s, { type: 'retire' });
  note('G', 'retire', why ?? 'ok', standing(next));
  s = next;
  check('G', 'the next run counts from its first day', standing(day(s))[1]?.standing === 'counts', standing(day(s)));
  const byHand = [
    ['a pad to No cargo', { type: 'set_pad_good', pad: 0, good: null }],
    ['a pad paused', { type: 'set_pad_paused', pad: 0, paused: true }],
    ['the priority', { type: 'set_loading_priority', goods: ['titanium', 'he3', 'circuits', 'propellant'] }],
    ['the Mass Driver', { type: 'set_mass_driver_good', good: null }],
  ];
  const later = days(edit(s, (g) => {
    g.run.buildings.launch_pad = { owned: 1, active: 1, bonus: 0, free: 0, unpaid: 0 };
    g.run.pads = [{ good: 'he3', paused: false, cargo: fx(4), cooldown: 0 }];
  }), 5);
  for (const [name, a] of byHand) {
    const x = can(later, a);
    if (x.why) note('G', name, x.why);
    else {
      // No line pauses a pad, so by hand it changes nothing.
      const want = name === 'a pad paused' ? 'counts' : 'by_hand';
      check('G', `${name} by hand: ${want}`, standing(day(x.s))[1]?.standing === want, standing(day(x.s))[1]);
    }
  }
  note('G', 'ten days in', standing(days(later, 10)));
  const p = quest('qparallel_processing', (g) => {
    g.run.resources.processors = '9.000000';
  });
  note('G', 'Parallel Processing', standing(p), view(p).programs.map((x) => x.processors), view(p).processors);
};

for (const k of ONLY) steps[k]?.();
console.log(failed ? `${failed} FAILED` : 'all ok');
process.exit(failed ? 1 : 0);
