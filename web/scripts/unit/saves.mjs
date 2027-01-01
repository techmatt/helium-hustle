// The checkpoints, the action list in IndexedDB, the save key, a new save's name. A part of scripts/unit.mjs.
import assert from 'node:assert/strict';
import { nextNumbered, savedIndex } from '../../src/ui/savedFlash.ts';
import { offeredSpeed } from '../../src/speeds.ts';
import { markAfterChange, markAfterImport, markText, newRunSpeedOf, readAfterRetirement, readMark } from '../../src/startupMark.ts';
import { memoryDb } from '../../src/savedb.ts';
import {
  MAX_AUTOSAVES,
  autosave,
  backupReads,
  capture,
  checkOlder,
  clashes,
  clearSlot,
  exportEverything,
  firstToGo,
  freeName,
  importEverything,
  importOne,
  inSlot,
  initSaves,
  keep,
  keepNow,
  listHash,
  load,
  markOf,
  mergeByName,
  momentOf,
  pausedSave,
  readBackupFile,
  readLibrariesFile,
  readSaveFile,
  remove,
  rename,
  rolledOff,
  runsRolledOff,
  saveOfMoment,
  savesView,
  storeIdle,
  wipeEverything,
} from '../../src/saves.ts';
import { tally } from './setup.mjs';

// 458: the Talents library suggests a name no setup holds (a count alone came back to one after
// a delete, and Save replaced it), and a save's row is found.
{
  const held = (...names) => names.map((name) => ({ name }));
  assert.equal(nextNumbered([], 'Talents'), 'Talents 1');
  assert.equal(nextNumbered(held('Talents 1', 'Talents 2'), 'Talents'), 'Talents 3');
  assert.equal(nextNumbered(held('Talents 2', 'Talents 3'), 'Talents'), 'Talents 4', 'the first deleted');
  assert.equal(nextNumbered(held('Mine', 'Talents 4'), 'Talents'), 'Talents 3');
  assert.equal(savedIndex(held('A', 'B', 'A'), false, null, 'A'), 0);
}

// 446: a load is paused, and so is the run after it on "Keep previous", unless a screen holds
// the clock (its Continue resumes the speed before it).
{
  const at = { speed: 10, speedBeforeHold: 10 };
  assert.deepEqual(pausedSave(at), { speed: 0, speedBeforeHold: 0 });
  assert.deepEqual(pausedSave({ ...at, summary: {} }), { speed: 0, speedBeforeHold: 10, summary: {} });
  assert.equal(pausedSave({ ...at, storyPages: [{}] }).speedBeforeHold, 10);
  tally.n++;
}

// 632: the checkpoints (saves.ts): what a checkpoint holds and how its action list comes back,
// what rolls off and what goes first from a full store, a libraries merge by name, the files'
// shapes, and the store's bookkeeping over `memoryDb`.
{
  const stamp = (tick) => ({ tick, action: { type: 'x' } });
  const save = { revision: 1, configHash: 'c', state: '{"tick":5}', seed: '7', scenario: null, actions: [stamp(1), stamp(2), stamp(3)], speed: 3, resumeSpeed: 10, summary: { run: 1 }, careerId: 'log', record: {}, mode: 'programmer', playedAt: 5 };

  // What a checkpoint holds: never the list; a run's or quest's opens on nothing.
  const m = momentOf(save, false);
  assert.deepEqual([m.list.count, m.list.tick, m.summary, 'actions' in m, 'careerId' in m, 'mode' in m], [3, 5, { run: 1 }, false, false, false]);
  const start = momentOf(save, true);
  assert.deepEqual([start.summary, start.speed, start.resumeSpeed], [undefined, 0, 10]);
  // A jump back along the game in play takes its first actions; onto another branch, none.
  const longer = { ...save, actions: [...save.actions, stamp(9)] };
  assert.deepEqual([saveOfMoment(m, longer).actions.length, saveOfMoment(m, longer).actionsFrom], [3, undefined]);
  const branch = { ...save, actions: [stamp(1), stamp(2), stamp(4), stamp(9)] };
  assert.deepEqual([saveOfMoment(m, branch).actions, saveOfMoment(m, branch).actionsFrom], [[], 5], 'another branch');
  assert.deepEqual(saveOfMoment(m, { ...longer, actions: longer.actions.slice(0, 2) }).actions, [], 'a jump forward');
  assert.deepEqual(saveOfMoment(m, { ...longer, seed: '8' }).actions, [], 'another career');
  assert.deepEqual(saveOfMoment(m, { ...longer, actionsFrom: 1 }).actions, [], 'a list that starts elsewhere');
  const none = saveOfMoment(momentOf({ ...save, actions: [] }, false), branch);
  assert.deepEqual([none.actions, none.actionsFrom], [[], undefined], 'none to hold: the whole of it');
  // The running hash reads the same as one from scratch.
  assert.equal(listHash(longer.actions, 3), listHash([...save.actions], 3));
  assert.notEqual(listHash(longer.actions, 4), listHash(longer.actions, 3));

  // What rolls off.
  const meta = (id, kind, at, more = {}) => ({ id, slot: 1, kind, name: id, at, revision: 1, configHash: 'c', when: '', size: 1, mark: id, ...more });
  const run = (timeline, r, at, slot = 1) => meta(`${slot}:run:${timeline}:${r}`, 'run', at, { slot, timeline, run: r, first: timeline === 0 || r === (timeline === 1 ? 2 : 1) });
  const autos = [5, 9, 2, 7, 3, 8, 4].map((at) => meta(`a${at}`, 'auto', at));
  const list = [meta('b', 'kept', 1), ...autos, meta('a', 'kept', 2), meta('other', 'auto', 1, { slot: 2 })];
  assert.deepEqual(rolledOff(list, 1, 5).sort(), ['a2', 'a3'], 'the oldest autosaves of the slot, no kept one');
  assert.deepEqual(inSlot(list, 1, 'kept').map((x) => x.name), ['a', 'b']);
  assert.deepEqual(inSlot(list, 1, 'auto').map((x) => x.at), [9, 8, 7, 5, 4, 3, 2]);
  const runs = [run(0, 1, 1), run(1, 2, 2), run(1, 3, 3)];
  for (let t = 2; t <= 7; t++) runs.push(run(t, 1, t * 10), run(t, 2, t * 10 + 1));
  const staying = (t) => {
    const gone = runsRolledOff(runs, 1, t);
    return runs.filter((x) => !gone.includes(x.id)).map((x) => x.id.slice(6));
  };
  assert.deepEqual(staying(7), ['0:1', '3:1', '4:1', '5:1', '6:1', '6:2', '7:1', '7:2'], 'five timelines, every run of the last two, and Act 1');
  assert.deepEqual(staying(2).slice(0, 5), ['0:1', '1:2', '1:3', '2:1', '2:2'], 'later timelines stay after a jump back');
  assert.equal(runsRolledOff(runs, 1, 2).length, 0);
  assert.deepEqual(runsRolledOff(runs, 2, 7), [], "another slot's are its own");
  // A full store: the oldest runs of any slot, then old timelines' starts; never the latest's.
  const full = [run(5, 1, 50), run(5, 2, 51), run(6, 1, 60), run(6, 2, 61), run(2, 1, 5, 2), run(2, 2, 6, 2), meta('q', 'quest', 0, { quest: 'q' }), ...list];
  assert.deepEqual(firstToGo(full), ['2:run:2:2', '1:run:5:2', '1:run:6:2', '1:run:5:1']);

  assert.equal(freeName('A', ['B']), 'A');
  assert.equal(freeName('A', ['A', 'A (2)']), 'A (3)');
  const have = [{ name: 'x', v: 1 }, { name: 'y', v: 1 }];
  const inc = [{ name: 'y', v: 2 }, { name: 'z', v: 2 }, { name: 'z', v: 3 }];
  assert.deepEqual(clashes(have, inc), ['y']);
  assert.deepEqual(mergeByName(have, inc, false), [{ name: 'x', v: 1 }, { name: 'y', v: 1 }, { name: 'z', v: 3 }], 'skip: held names stay, new ones join');
  assert.deepEqual(mergeByName(have, inc, true), [{ name: 'x', v: 1 }, { name: 'y', v: 2 }, { name: 'z', v: 3 }], 'overwrite: in place');
  assert.throws(() => readLibrariesFile('nope'), /does not read as JSON/);
  assert.throws(() => readLibrariesFile('{"format":"hh-save/2"}'), /not a libraries file \(it says "hh-save\/2"\)/);
  const lib = readLibrariesFile(JSON.stringify({ format: 'hh-libraries/1', rules_revision: 3, programs: [{ name: 'p', entries: [] }, { entries: [] }], talents: [{ name: 't', setup: {} }, 5] }));
  assert.deepEqual([lib.programs.length, lib.talents.length, lib.rules_revision], [1, 1, 3], 'rows that are no program or setup are dropped');

  // The files.
  const saveFile = (mt, body) => JSON.stringify({ format: 'hh-save/2', meta: mt, body });
  assert.throws(() => readSaveFile(saveFile(meta('n', 'kept', 1), {})), /holds no game/);
  assert.throws(() => readSaveFile(saveFile({ ...meta('n', 'kept', 1), id: undefined }, m)), /holds no game/, 'a row with no id');
  assert.throws(() => readSaveFile(saveFile(meta('n', 'kept', 1), { ...m, list: null })), /holds no game/);
  assert.equal(readSaveFile(saveFile(meta('n', 'kept', 1), m)).body.list.count, 3);
  const backupFile = (o) => JSON.stringify({ format: 'hh-backup/2', at: 4, slot: 1, games: [{ slot: 1, save }], checkpoints: [], libraries: {}, settings: {}, ...o });
  assert.throws(() => readBackupFile(backupFile({ games: [] })), /holds no game/);
  const bf = readBackupFile(
    backupFile({
      slot: 3,
      games: [{ slot: 2, save }, { slot: 2, save }, { slot: 4, save }, { slot: 1, save: { state: 1 } }],
      checkpoints: [{ meta: meta('n', 'kept', 1), body: m }, { meta: meta('n', 'kept', 1), body: m }, { meta: 1 }],
      libraries: { programs: [1] },
      settings: { 'hh.theme': 'dark', bad: 3 },
    }),
  );
  assert.deepEqual([bf.slot, bf.games.length, bf.checkpoints.length, bf.libraries.programs.length, bf.libraries.talents.length, bf.settings], [2, 1, 1, 1, 0, { 'hh.theme': 'dark' }]);
  assert.equal(markOf(save, 'f1'), markOf({ ...save }, 'f1'));
  assert.notEqual(markOf(save, 'f1'), markOf(save, 'f2'), 'another state at the same tick is another moment');
  tally.n += 42;

  // 435: the startup mark kept beside the library copy (startupMark.ts), and Settings'
  // "Speed after retirement".
  assert.deepEqual([readMark(null, 3), readMark('', 3), readMark('2', 3), readMark('3', 3), readMark('x', 3)], [undefined, null, 2, null, null], 'never stored, none, a slot, a slot gone, junk');
  assert.deepEqual([markText(null), markText(4)], ['', '4']);
  const L = (...names) => names.map((name) => ({ name, entries: [] }));
  assert.equal(markAfterChange(L('a', 'b', 'c'), L('a', 'c'), 2), 1, 'a delete before the mark moves it up');
  assert.equal(markAfterChange(L('a', 'b', 'c'), L('a', 'c'), 1), null, "the mark's own slot deleted clears it");
  assert.equal(markAfterChange(L('a', 'b', 'c'), L('a', 'b'), 1), 1, 'a delete after the mark leaves it');
  assert.equal(markAfterChange(L('a', 'b', 'c'), L('a', 'b'), 2), null, 'the last slot, marked, deleted');
  assert.equal(markAfterChange(L('a', 'b'), L('a', 'x'), 1), 1, 'a rename keeps the slot');
  assert.equal(markAfterChange(L('a', 'b'), L('a', 'b', 'c'), 1), 1, 'a new slot keeps it');
  assert.equal(markAfterChange(L('a', 'b', 'c'), L('z'), 2), null, 'a library without the slot');
  assert.equal(markAfterChange(L('a', 'b'), L('a'), null), null);
  assert.equal(markAfterImport('p', L('p'), [], false, L('a', 'p')), 1, 'the marked program was added');
  assert.equal(markAfterImport('p', L('p'), ['p'], true, L('p', 'a')), 0, 'written over the one held');
  assert.equal(markAfterImport('p', L('p'), ['p'], false, L('p', 'a')), undefined, 'skipped: the mark stays');
  assert.equal(markAfterImport(undefined, L('p'), [], true, L('p')), undefined, 'a file with no mark');
  assert.equal(markAfterImport('q', L('p'), [], true, L('p')), undefined, 'its marked program was not read');
  const marked = readLibrariesFile(JSON.stringify({ format: 'hh-libraries/1', programs: [{ name: 'p', entries: [] }], talents: [], startup: 'p' }));
  assert.equal(marked.startup, 'p');
  assert.equal('startup' in lib, false, 'a file with no mark names none');
  const bk = (libraries) => readBackupFile(backupFile({ libraries })).libraries;
  assert.deepEqual([bk({ programs: [1, 2], startup: 1 }).startup, bk({ programs: [1], startup: null }).startup, 'startup' in bk({ programs: [1], startup: 5 }), 'startup' in bf.libraries], [1, null, false, false]);
  assert.deepEqual([readAfterRetirement(null), readAfterRetirement('pause'), readAfterRetirement('keep'), readAfterRetirement('200'), readAfterRetirement('junk')], ['pause', 'pause', 'keep', 200, 'pause']);
  {
    const speeds = [0, 1, 3, 10, 50, 200];
    const slow = (x) => offeredSpeed({ game_speeds: speeds, speed_max: 10 }, x);
    const fast = (x) => x;
    assert.equal(newRunSpeedOf('pause', 50, speeds, fast), 0, 'Pause, whatever the speed before');
    assert.equal(newRunSpeedOf('keep', 50, speeds, fast), 50, 'Keep previous');
    assert.equal(newRunSpeedOf('keep', 0, speeds, fast), 0, 'paused before: paused after');
    assert.equal(newRunSpeedOf(200, 1, speeds, fast), 200);
    assert.equal(newRunSpeedOf(200, 1, speeds, slow), 10, 'a speed the run does not have falls to the fastest it has');
    assert.equal(newRunSpeedOf(7, 3, speeds, fast), 0, 'no such speed: paused');
  }
  tally.n += 28;

  // The store's bookkeeping over memoryDb, a stand-in host for the game in play.
  let tick = 5;
  let slot = 1;
  let origin;
  let actions = [];
  const notices = [];
  const left = [];
  let leaveOk = true;
  let replaceWhy = null;
  let restores = 0;
  const host = {
    slot: () => slot,
    snapshot: () => ({ ...save, summary: undefined, actions, state: `{"tick":${tick}}`, ...(origin ? { origin } : {}) }),
    fingerprint: (st) => `f${JSON.parse(st).tick}`,
    when: (st) => `day ${JSON.parse(st).tick}`,
    blocked: () => null,
    unreadable: (sv) => (sv.revision === 99 ? 'too old' : sv.configHash === 'other' ? 'another config' : null),
    settle: () => {},
    resume: () => left.push('resumed'),
    leave: (sv, why) => (left.push({ sv, why }), leaveOk),
    otherGames: async () => [{ slot: 3, save: { ...save, state: '{"tick":33}' } }],
    replaceGames: async (games, then) => {
      if (replaceWhy !== null) return replaceWhy;
      await then();
      left.push({ games });
      return null;
    },
    reload: (why, s) => left.push({ reload: why, slot: s }),
    libraries: () => ({ programs: [], talents: [] }),
    settings: () => ({}),
    restore: () => restores++,
    wipe: () => left.push('wiped'),
    revision: () => 1,
    configHash: () => 'c',
    notice: (t) => notices.push(t),
    emit: () => {},
    download: (text) => left.push(text),
  };
  const db = memoryDb(true);
  const again = () => initSaves(host, async () => db);
  const count = (kind, s = 1) => inSlot(savesView.list, s, kind).length;
  const row = (id) => savesView.list.find((x) => x.id === id);
  await again();
  const idA = await keepNow(' A ');
  assert.equal(row(idA).name, 'A');
  tick = 6;
  const idA2 = await keepNow('A');
  assert.deepEqual([row(idA).when, row(idA2).name, row(idA2).when], ['day 5', 'A (2)', 'day 6'], 'a held name replaces nothing');
  await autosave();
  assert.equal(count('auto'), 0, 'a kept one holds this very moment: no autosave');
  for (tick = 7; tick < 15; tick++) await autosave();
  assert.deepEqual([count('auto'), count('kept')], [MAX_AUTOSAVES, 2], 'autosaves roll off, never a kept one');
  await rename(idA2, 'A');
  assert.equal(row(idA2).name, 'A (2)', 'its own name is no clash with itself, the other one is');
  await rename(idA2, 'B');
  assert.equal(row(idA2).name, 'B');

  // A quest's and a run's rows: the later one in its place; Keep copies one, and the copy stays.
  const quest = (id) => ({ kind: 'quest', quest: id, name: id });
  const runRow = (timeline, r) => ({ kind: 'run', timeline, run: r, first: r === (timeline === 1 ? 2 : 1) });
  capture(quest('q1'), 0);
  capture(runRow(1, 2), 1);
  await storeIdle();
  const idQ = '1:quest:q1';
  assert.equal(row(idQ).when, 'day 15');
  const keptQ = await keep(idQ, 'my quest');
  assert.deepEqual([row(keptQ).kind, row(keptQ).name, row(keptQ).at === row(idQ).at, 'quest' in row(keptQ)], ['kept', 'my quest', true, false]);
  tick = 16;
  capture(quest('q1'), 0);
  for (let t = 2; t <= 7; t++) for (const r of [1, 2]) capture(runRow(t, r), t);
  await storeIdle();
  assert.deepEqual([count('quest'), row(idQ).when, row(keptQ).when], [1, 'day 16', 'day 15'], 'the quest reached again replaces its row, not the kept copy');
  assert.deepEqual(inSlot(savesView.list, 1, 'run').map((x) => `${x.timeline}:${x.run}`), ['7:2', '7:1', '6:2', '6:1', '5:1', '4:1', '3:1']);
  // Another slot's rows are its own.
  slot = 2;
  capture(quest('q1'), 0);
  await storeIdle();
  assert.deepEqual([count('quest', 1), count('quest', 2)], [1, 1]);
  await clearSlot(2, false);
  assert.deepEqual([count('quest', 1), count('quest', 2)], [1, 0]);
  slot = 1;

  // A full store: the oldest runs make room; with none left to go, the write fails and says so.
  {
    const put = db.put;
    let room = 0;
    db.put = async (...a) => {
      if (room <= 0) throw Object.assign(new Error('full'), { name: 'QuotaExceededError' });
      room--;
      return put.apply(db, a);
    };
    const remove0 = db.remove;
    db.remove = async (ids) => ((room += ids.length), remove0.call(db, ids));
    tick = 17;
    const id = await keepNow('squeezed');
    assert.ok(row(id), 'kept, once a run went');
    assert.deepEqual(inSlot(savesView.list, 1, 'run').map((x) => `${x.timeline}:${x.run}`), ['7:2', '7:1', '6:1', '5:1', '4:1', '3:1'], 'the oldest run that starts no timeline');
    for (const r of inSlot(savesView.list, 1, 'run')) await remove0.call(db, [r.id]);
    room = 0;
    assert.equal(await keepNow('no room'), null);
    assert.match(notices.at(-1), /Keeping a checkpoint failed/);
    assert.equal(count('quest'), 1);
    // 638: the game's own checkpoints say so too: an autosave, and a quest's or a run's.
    for (const make of [autosave, () => capture(quest('q2'), 0)]) {
      // A moment no kept one holds.
      tick = 18;
      notices.length = 0;
      await make();
      await storeIdle();
      assert.match(notices.at(-1) ?? '', /Keeping a checkpoint failed/);
    }
    db.put = put;
    db.remove = remove0;
    await remove(id);
  }

  // A load: the game in play is autosaved, the page left paused at the checkpoint.
  tick = 20;
  await load(idA, 'A');
  const sv = left.at(-1).sv;
  assert.deepEqual([sv.speed, JSON.parse(sv.state).tick, sv.careerId, sv.origin.id], [0, 5, undefined, idA]);
  assert.equal(inSlot(savesView.list, 1, 'auto')[0].when, 'day 20', 'the game in play, kept before the load');
  // 399: a second load asked while the first lands (a double click) is ignored; the page's
  // reload (initSaves again) clears that.
  const n = left.length;
  await load(idA, 'A');
  assert.equal(left.length, n, 'a second load while one lands is ignored');
  await again();
  // One the engine can't read is refused, and nothing is left.
  await db.put({ ...row(idA), id: 'cfg', name: 'cfg', configHash: 'other' }, JSON.stringify({ ...m, configHash: 'other' }));
  await db.put({ ...row(idA), id: 'old', name: 'old', revision: 99 }, JSON.stringify({ ...m, revision: 99 }));
  await again();
  await checkOlder();
  assert.equal(savesView.unreadable.get('old'), 'too old', 'marked older version');
  assert.equal(savesView.unreadable.get('cfg'), 'another config', 'this revision, another config: checked too');
  await load('old', 'old');
  assert.equal(left.length, n);
  assert.match(notices.at(-1), /older version this build cannot read/);
  await db.remove(['cfg', 'old']);
  await again();

  // 399: a game loaded from a listed checkpoint and not played since is that checkpoint: leaving
  // it writes no autosave; played, it does, and so it does once that row holds a later moment.
  tick = 40;
  const newest = () => inSlot(savesView.list, 1, 'auto')[0].when;
  origin = { id: idA, at: row(idA).at, mark: markOf(save, 'f40') };
  await load(idA, 'A');
  assert.equal(newest(), 'day 20', 'an unplayed copy: no autosave');
  await again();
  origin = { ...origin, at: 1 };
  await load(idA, 'A');
  assert.equal(newest(), 'day 40', 'its row holds another moment now');
  await again();
  origin = undefined;

  // Everything out: every slot's game, every checkpoint; and back in, all of it or nothing.
  tick = 50;
  await exportEverything();
  const backup = readBackupFile(left.at(-1));
  assert.deepEqual([backup.slot, backup.games.map((g) => g.slot), backup.checkpoints.length], [1, [1, 3], savesView.list.length]);
  tick = 60;
  replaceWhy = 'full';
  const rows = async () => (await db.list()).filter((x) => x.kind !== 'auto').map((x) => x.id).sort();
  const before = await rows();
  await importEverything(backup);
  assert.deepEqual([left.at(-1), restores, await rows(), newest()], ['resumed', 0, before, 'day 60'], 'storage would not take it: nothing changed but one autosave');
  assert.match(notices.at(-1), /Import everything failed \(full\)/);
  replaceWhy = null;
  await remove(keptQ);
  await importEverything(backup);
  assert.deepEqual([left.at(-1), restores], [{ reload: 'a backup restored', slot: 1 }, 1]);
  assert.deepEqual(left.at(-2).games.map((g) => [g.slot, JSON.parse(g.save.state).tick, g.save.speed]), [[1, 50, 0], [3, 33, 0]]);
  await again();
  assert.ok(row(keptQ), 'a kept one is back');
  assert.deepEqual([newest(), count('auto')], ['day 60', MAX_AUTOSAVES], 'the game in play joined the autosaves');
  // A game this build can't read is left out with its checkpoints; with none readable, nothing.
  const part = { ...backup, games: [{ slot: 1, save: { ...save, revision: 99 } }, backup.games[1]] };
  assert.deepEqual(backupReads(part).map((g) => g.slot), [3]);
  assert.deepEqual(backupReads({ ...part, games: [part.games[0]] }), []);
  const r0 = restores;
  await importEverything({ ...part, games: [part.games[0]] });
  assert.equal(restores, r0);
  assert.match(notices.at(-1), /cannot read any game/);
  await importEverything(part);
  await again();
  assert.deepEqual([left.at(-1).slot, savesView.list.map((x) => [x.slot, x.kind])], [3, [[3, 'auto']]]);

  // 638: on a visit without the store, nothing is replaced: the backup's checkpoints would go with the page.
  const n638 = left.length;
  await initSaves(host, async () => memoryDb());
  await importEverything(backup);
  assert.deepEqual([left.length, restores], [n638, r0 + 1]);
  assert.match(notices.at(-1), /nothing was replaced/);
  await again();

  // 399: an imported save's time from a clock ahead is brought to now.
  const future = Date.now() + 1e9;
  const fid = await importOne(saveFile(meta('fut', 'quest', future, { name: 'future', quest: 'q9' }), m));
  assert.deepEqual([row(fid).at <= Date.now(), row(fid).kind, row(fid).name, 'quest' in row(fid)], [true, 'kept', 'future', false]);
  await remove(fid);
  assert.equal(row(fid), undefined);
  await wipeEverything();
  assert.deepEqual([left.at(-1), (await db.list()).length], ['wiped', 0]);
  tally.n += 46;
}

// 398: the game in play's action list in IndexedDB (src/gameActions.ts), over a durable
// memoryDb; `hh.save` as a JSON round trip of `pack`'s output.
{
  const { CHUNK, assemble, chunksOf, gameActions, gather, isPaged } = await import('../../src/gameActions.ts');
  const stamped = (n, from = 0) => Array.from({ length: n }, (_, i) => ({ tick: from + i, action: { type: 'cheat', cheat: { kind: 'grant', resource: 'insight', amount: `${from + i}` } } }));
  const asStored = (packed) => JSON.parse(JSON.stringify({ state: '{}', ...packed }));
  const db = memoryDb(true);
  const ga = gameActions(db);
  // A long list: the first save carries it all as the tail, the store then holds it.
  const list = stamped(CHUNK * 2 + 345);
  let packed = ga.pack(list);
  assert.ok(isPaged(packed) && packed.actionsStored === 0 && packed.actionsTail.length === list.length, 'a new key starts with every action in the tail');
  ga.wrote(true);
  await ga.idle();
  const key = packed.actionsKey;
  assert.deepEqual((await db.chunks(key)).map(([s]) => s), [0, CHUNK, CHUNK * 2], 'chunks keyed by their first position');
  packed = ga.pack(list);
  assert.deepEqual([packed.actionsKey, packed.actionsStored, packed.actionsTail.length], [key, list.length, 0], 'the next save names the stored count, no tail');
  // Appends: the tail is only what the store doesn't hold yet; a write rewrites from the last chunk.
  for (const a of stamped(700, list.length)) list.push(a);
  packed = ga.pack(list);
  assert.deepEqual([packed.actionsStored, packed.actionsTail.length], [CHUNK * 2 + 345, 700]);
  const reread = await gameActions(db).unpack(asStored(packed));
  assert.deepEqual(reread, JSON.parse(JSON.stringify(list)), 'stored count plus tail reassembles the exact list');
  ga.wrote(true);
  await ga.idle();
  assert.deepEqual((await db.chunks(key)).map(([s]) => s), [0, CHUNK, CHUNK * 2, CHUNK * 3]);
  assert.deepEqual(await gameActions(db).unpack(asStored(ga.pack(list))), JSON.parse(JSON.stringify(list)), 'round trip after the append was stored');
  // The store ahead of the save (a write committed, the page closed before the next save):
  // only the first `actionsStored` count, then the tail.
  const behind = { state: '{}', actionsKey: key, actionsStored: 1500, actionsTail: list.slice(1500, 1510) };
  assert.deepEqual(await gameActions(db).unpack(JSON.parse(JSON.stringify(behind))), JSON.parse(JSON.stringify(list.slice(0, 1510))));
  // Missing chunks: refused, never a shorter list.
  await assert.rejects(gameActions(db).unpack({ ...behind, actionsStored: list.length + 1 }), /only 3045 of its 3046 stored actions/);
  await db.dropChunks([key]);
  await db.putChunks(key, chunksOf(list, 0, CHUNK).concat(chunksOf(list, CHUNK * 2, CHUNK * 3)));
  await assert.rejects(gameActions(db).unpack({ ...behind, actionsStored: CHUNK * 3 }), /only 1000 of its 3000/, 'a gap in the chunks');
  assert.throws(() => assemble([[0, '{"a":1}']], 1, []), /do not read as a list/);
  // No IndexedDB: inline; a paged save can't be read there.
  const none = gameActions(memoryDb());
  assert.deepEqual(none.pack(list), { actions: list });
  await assert.rejects(none.unpack(behind), /IndexedDB/);
  // An inline save (written with no IndexedDB) loads as it is; its next save moves to a key.
  const old = stamped(50);
  const ga2 = gameActions(db);
  const oldList = await ga2.unpack(JSON.parse(JSON.stringify({ state: '{}', actions: old })));
  assert.deepEqual(oldList, old, 'an inline save still loads');
  packed = ga2.pack(oldList);
  assert.ok(isPaged(packed) && packed.actionsTail.length === 50 && packed.actionsKey !== key);
  // A page's first landed save drops every other game's chunks; a replaced list gets a new
  // key, and the old one goes once a save naming the new one lands.
  await db.putChunks('stale', [[0, '[]']]);
  ga2.wrote(true);
  await ga2.idle();
  assert.deepEqual((await db.chunkGames()).sort(), [packed.actionsKey]);
  const first = packed.actionsKey;
  const fresh = stamped(3);
  packed = ga2.pack(fresh);
  assert.notEqual(packed.actionsKey, first, 'a list that replaces the game gets a fresh key');
  ga2.wrote(false);
  await ga2.idle();
  assert.deepEqual((await db.chunkGames()).sort(), [first, packed.actionsKey].sort(), 'kept while hh.save still names the old key');
  ga2.pack(fresh);
  ga2.wrote(true);
  await ga2.idle();
  assert.deepEqual(await db.chunkGames(), [packed.actionsKey]);
  // persist (a load): the whole list stored first, nothing in the tail; discard drops it.
  const p2 = await ga2.persist(list);
  assert.deepEqual([p2.actionsStored, p2.actionsTail.length], [list.length, 0]);
  assert.deepEqual(await gameActions(db).unpack(asStored(p2)), JSON.parse(JSON.stringify(list)));
  ga2.discard(p2);
  await ga2.idle();
  assert.deepEqual(await db.chunkGames(), [packed.actionsKey]);
  // Import everything replaces saves and keys, never the game in play's actions; a wipe does.
  await db.replaceAll([]);
  assert.deepEqual(await db.chunkGames(), [packed.actionsKey]);
  await db.clear();
  assert.deepEqual(await db.chunkGames(), []);
  // A set-aside save's key (`spare`) outlives the first sweep; any other is dropped.
  await db.putChunks('aside', [[0, '[]']]);
  await db.putChunks('stale', [[0, '[]']]);
  const ga3 = gameActions(db, () => ['aside']);
  const kept3 = ga3.pack(stamped(2));
  ga3.wrote(true);
  await ga3.idle();
  assert.deepEqual((await db.chunkGames()).sort(), ['aside', kept3.actionsKey].sort(), 'a set-aside save keeps its chunks');
  // 429: a set-aside save's Export (`gather`): what the chunks hold, each gap named [from, to).
  const all = stamped(CHUNK * 2 + 300);
  const whole = chunksOf(all, 0, all.length);
  const tail3 = stamped(3, all.length);
  const plain = (x) => JSON.parse(JSON.stringify(x));
  assert.deepEqual(plain(gather(whole, all.length, tail3)), plain({ actions: [...all, ...tail3], missing: [] }), 'the whole list, then the tail');
  assert.deepEqual(plain(gather([whole[2], whole[0]], all.length, tail3)), plain({ actions: [...all.slice(0, CHUNK), ...all.slice(CHUNK * 2), ...tail3], missing: [[CHUNK, CHUNK * 2]] }), 'a missing middle chunk, in any order');
  assert.deepEqual(plain(gather(whole, CHUNK * 2 + 100, [])), plain({ actions: all.slice(0, CHUNK * 2 + 100), missing: [] }), 'a chunk past the stored count is cut to it');
  assert.deepEqual(plain(gather(whole.slice(0, 2).concat([[CHUNK * 2, JSON.stringify(all.slice(CHUNK * 2, CHUNK * 2 + 50))]]), all.length, tail3)).missing, [[CHUNK * 2 + 50, all.length]], 'a short last chunk');
  assert.deepEqual(plain(gather([], all.length, tail3)), plain({ actions: tail3, missing: [[0, all.length]] }), 'no chunks at all: the tail alone');
  assert.deepEqual(gather([[0, 'nope'], whole[1]], CHUNK * 2, []).missing, [[0, CHUNK]], 'a chunk that does not read is a gap');
  tally.n += 37;
}

// 429: Ctrl+S is the letter S, not the key where QWERTY has it (Dvorak's Ctrl+O sits there);
// the key's place counts only for a letter that is not Latin (a Cyrillic layout's S key).
{
  const { isSaveKey, isUndoKey } = await import('../../src/ui/saveKey.ts');
  const k = (key, code, mods = {}) => isSaveKey({ key, code, ctrlKey: true, metaKey: false, altKey: false, shiftKey: false, ...mods });
  assert.equal(k('s', 'KeyS'), true, 'QWERTY');
  assert.equal(k('s', 'KeyO'), true, "Dvorak's S (QWERTY's O key)");
  assert.equal(k('o', 'KeyS'), false, "Dvorak's Ctrl+O must not save");
  assert.equal(k('ы', 'KeyS'), true, "a Cyrillic layout's S key");
  assert.equal(k('S', 'KeyS', { shiftKey: true }), false, 'Ctrl+Shift+S is not ours');
  assert.equal(k('s', 'KeyS', { ctrlKey: false, metaKey: true }), true, 'Cmd+S');
  assert.equal(k('s', 'KeyS', { ctrlKey: false }), false, 'a plain S');
  assert.equal(k('s', 'KeyS', { altKey: true }), false);
  const z = { key: 'z', code: 'KeyZ', ctrlKey: true, metaKey: false, altKey: false, shiftKey: false };
  assert.deepEqual([isUndoKey(z), isUndoKey({ ...z, shiftKey: true }), isSaveKey(z)], [true, false, false], '443: Ctrl+Z, not redo');
  tally.n += 9;
}
