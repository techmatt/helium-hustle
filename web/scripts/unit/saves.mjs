// The Menu's saves, the action list in IndexedDB, the save key, a new save's name. A part of scripts/unit.mjs.
import assert from 'node:assert/strict';
import { nextNumbered, savedIndex } from '../../src/ui/savedFlash.ts';
import { offeredSpeed } from '../../src/speeds.ts';
import { markAfterChange, markAfterImport, markText, newRunSpeedOf, readAfterRetirement, readMark } from '../../src/startupMark.ts';
import { memoryDb } from '../../src/savedb.ts';
import {
  MAX_AUTOSAVES,
  autosave,
  backupGameReads,
  clashes,
  freeName,
  importEverything,
  importOne,
  initSaves,
  load,
  markOf,
  mergeByName,
  overwrite,
  pausedSave,
  pointFits,
  readBackupFile,
  readLibrariesFile,
  readSaveFile,
  remove,
  rename,
  restart,
  rolledOff,
  saveAs,
  saveOfPoint,
  savesView,
  sorted,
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

// 396: the Menu's saves (saves.ts): which restart point is the game's, the autosaves that
// roll off, a libraries merge by name, the files' shapes, and the store's bookkeeping over
// `memoryDb` (an autosave never replaces a named save).
{
  const now = { seed: '7', tick: 900, run: 3, ended: 1, timeline: true };
  const p = { state: '{}', actions: 4, tick: 800, seed: '7', run: 3, ended: 1, timeline: true, revision: 1, configHash: 'c', when: '', seenPopups: [], seenScenes: [] };
  assert.equal(pointFits(p, 'run', now), true);
  assert.equal(pointFits({ ...p, run: 2 }, 'run', now), false, "another run's start");
  assert.equal(pointFits({ ...p, run: 1 }, 'timeline', now), true, "the timeline's start is its first run's");
  assert.equal(pointFits({ ...p, ended: 0 }, 'timeline', now), false, "another timeline's");
  assert.equal(pointFits({ ...p, tick: 901 }, 'run', now), false, 'ahead of the game');
  assert.equal(pointFits({ ...p, seed: '8' }, 'run', now), false);
  assert.equal(pointFits({ ...p, timeline: false }, 'timeline', now), false, 'Act 1 point, Act 2 game');
  assert.equal(pointFits(null, 'run', now), false);
  const meta = (id, kind, at, name = id) => ({ id, kind, name, at, revision: 1, configHash: 'c', when: '', size: 1, mark: id });
  const list = [meta('n1', 'named', 1, 'b'), ...[5, 9, 2, 7, 3, 8, 4].map((at) => meta(`a${at}`, 'auto', at)), meta('n2', 'named', 2, 'a')];
  assert.deepEqual(rolledOff(list, 5).sort(), ['a2', 'a3'], 'the oldest autosaves, never a named save');
  assert.deepEqual(rolledOff(list.slice(0, 4), 5), []);
  assert.deepEqual(sorted(list, 'named').map((m) => m.name), ['a', 'b']);
  assert.deepEqual(sorted(list, 'auto').map((m) => m.at), [9, 8, 7, 5, 4, 3, 2]);
  assert.equal(freeName('A', ['B']), 'A');
  assert.equal(freeName('A', ['A', 'A (2)']), 'A (3)');
  const have = [{ name: 'x', v: 1 }, { name: 'y', v: 1 }];
  const inc = [{ name: 'y', v: 2 }, { name: 'z', v: 2 }, { name: 'z', v: 3 }];
  assert.deepEqual(clashes(have, inc), ['y']);
  assert.deepEqual(mergeByName(have, inc, false), [{ name: 'x', v: 1 }, { name: 'y', v: 1 }, { name: 'z', v: 3 }], 'skip: held names stay, new ones join');
  assert.deepEqual(mergeByName(have, inc, true), [{ name: 'x', v: 1 }, { name: 'y', v: 2 }, { name: 'z', v: 3 }], 'overwrite: in place');
  assert.throws(() => readLibrariesFile('nope'), /does not read as JSON/);
  assert.throws(() => readLibrariesFile('{"format":"hh-save/1"}'), /not a libraries file \(it says "hh-save\/1"\)/);
  const lib = readLibrariesFile(JSON.stringify({ format: 'hh-libraries/1', rules_revision: 3, programs: [{ name: 'p', entries: [] }, { entries: [] }], talents: [{ name: 't', setup: {} }, 5] }));
  assert.deepEqual([lib.programs.length, lib.talents.length, lib.rules_revision], [1, 1, 3], 'rows that are no program or setup are dropped');
  const save = { revision: 1, configHash: 'c', state: '{"tick":5}', seed: '7', scenario: null, actions: [{ tick: 1 }, { tick: 2 }, { tick: 3 }], speed: 3 };
  assert.throws(() => readSaveFile(JSON.stringify({ format: 'hh-save/1', meta: meta('n', 'named', 1), body: {} })), /holds no game/);
  const sf = readSaveFile(JSON.stringify({ format: 'hh-save/1', meta: meta('n', 'named', 1), body: { save, points: { run: p, timeline: 'junk' } } }));
  assert.deepEqual([sf.body.points.run.tick, sf.body.points.timeline], [800, null], 'a point that is none reads as missing');
  assert.throws(() => readBackupFile(JSON.stringify({ format: 'hh-backup/1' })), /holds no game/);
  const bf = readBackupFile(JSON.stringify({ format: 'hh-backup/1', at: 4, game: { save }, saves: [{ meta: meta('n', 'named', 1), body: { save } }, { meta: 1 }], libraries: { programs: [1] }, settings: { 'hh.theme': 'dark', bad: 3 } }));
  assert.deepEqual([bf.saves.length, bf.libraries.programs.length, bf.libraries.talents.length, bf.settings], [1, 1, 0, { 'hh.theme': 'dark' }]);
  const back = saveOfPoint({ ...p, actions: 2 }, { ...save, resumeSpeed: 10 });
  assert.deepEqual([back.actions.length, back.speed, back.state, back.resumeSpeed, back.record], [2, 0, '{}', 10, null], "a point loads paused with its game's first actions");
  assert.equal(markOf(save, 'f1'), markOf({ ...save }, 'f1'));
  assert.notEqual(markOf(save, 'f1'), markOf(save, 'f2'), 'another state at the same tick is another moment');
  assert.throws(() => readSaveFile(JSON.stringify({ format: 'hh-save/1', meta: { ...meta('n', 'named', 1), id: undefined }, body: { save } })), /holds no game/, 'a row with no id');
  tally.n += 31;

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
  const bk = (libraries) => readBackupFile(JSON.stringify({ format: 'hh-backup/1', at: 4, game: { save }, saves: [], libraries, settings: {} })).libraries;
  assert.deepEqual([bk({ programs: [1, 2], startup: 1 }).startup, bk({ programs: [1], startup: null }).startup, 'startup' in bk({ programs: [1], startup: 5 }), 'startup' in bf.libraries], [1, null, false, false]);
  assert.deepEqual([readAfterRetirement(null), readAfterRetirement('pause'), readAfterRetirement('keep'), readAfterRetirement('200'), readAfterRetirement('junk')], ['pause', 'pause', 'keep', 200, 'pause']);
  {
    const speeds = [0, 1, 3, 10, 50, 200];
    const slow = (x) => offeredSpeed({ game_speeds: speeds, slow_speed_max: 10 }, x, false);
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
  let origin;
  const notices = [];
  const left = [];
  // 429: `leave` fails (storage full) while false; `restores` counts the libraries written.
  let leaveOk = true;
  let restores = 0;
  const host = {
    snapshot: () => ({ ...save, state: `{"tick":${tick}}`, ...(origin ? { origin } : {}) }),
    fingerprint: (st) => `f${JSON.parse(st).tick ?? 'p'}`,
    when: (st) => `day ${JSON.parse(st).tick ?? 0}`,
    points: () => ({ run: p, timeline: null }),
    blocked: () => null,
    unreadable: (sv) => (sv.revision === 99 ? 'too old' : sv.configHash === 'other' ? 'another config' : null),
    settle: () => {},
    resume: () => {},
    leave: (sv, why) => (left.push({ sv, why }), leaveOk),
    reload: (why, notice) => left.push(notice ? { reload: why, notice } : { reload: why }),
    libraries: () => ({ programs: [], talents: [] }),
    settings: () => ({}),
    restore: () => restores++,
    wipe: () => left.push('wiped'),
    revision: () => 1,
    configHash: () => 'c',
    notice: (t) => notices.push(t),
    emit: () => {},
    download: () => {},
  };
  const db = memoryDb();
  const stored = await initSaves(host, async () => db);
  assert.deepEqual(stored, { run: null, timeline: null });
  const idA = await saveAs(' A ');
  assert.equal(savesView.list.length, 1);
  assert.equal(savesView.list[0].name, 'A');
  tick = 6;
  assert.equal(await saveAs('A'), idA, 'a save under a held name replaces it in place');
  assert.equal(savesView.list.length, 1);
  await autosave();
  assert.equal(savesView.list.length, 1, 'the newest save holds this very moment: no autosave');
  for (tick = 7; tick < 15; tick++) await autosave();
  assert.equal(sorted(savesView.list, 'auto').length, MAX_AUTOSAVES);
  assert.equal(sorted(savesView.list, 'named').length, 1, 'autosaves roll off, never a named save');
  await rename(idA, 'B');
  assert.equal(savesView.list.find((m) => m.id === idA).name, 'B');
  // Overwrite writes the row it was pressed on, and a rename can't make two of one name.
  tick = 15;
  const idC = await saveAs('C');
  await rename(idC, 'B');
  assert.equal(savesView.list.find((m) => m.id === idC).name, 'C', 'a held name is refused');
  assert.match(notices.at(-1), /already named "B"/);
  tick = 16;
  assert.equal(await overwrite(idC), idC);
  assert.deepEqual([savesView.list.find((m) => m.id === idC).when, savesView.list.find((m) => m.id === idA).when], ['day 16', 'day 6']);
  await remove(idC);
  // A load: the game in play is autosaved, the loaded game's points written, the page left paused.
  tick = 20;
  await load(idA);
  assert.equal(left.length, 1);
  assert.deepEqual([left[0].sv.speed, JSON.parse(left[0].sv.state).tick, left[0].sv.careerId], [0, 6, undefined]);
  assert.equal(sorted(savesView.list, 'auto')[0].when, 'day 20', 'the game in play, kept before the load');
  assert.equal(JSON.parse(await db.get('points')).run.tick, 800, "the loaded save's own points");
  // 399: a second load asked while the first lands (a double click) is ignored; the page's
  // reload (initSaves again) clears that.
  await load(idA);
  assert.equal(left.length, 1, 'a second load while one lands is ignored');
  await initSaves(host, async () => db);
  // A restart point loads through the same door.
  await restart('timeline');
  assert.equal(left.length, 1);
  assert.match(notices.at(-1), /did not keep this timeline's first day/);
  await restart('run');
  assert.deepEqual([left.length, left[1].sv.state, left[1].sv.speed], [2, '{}', 0]);
  // One the engine can't read is refused, and nothing is left.
  await db.put({ ...savesView.list.find((m) => m.id === idA), id: 'cfg', name: 'cfg', configHash: 'other' }, JSON.stringify({ save: { ...save, configHash: 'other' }, points: { run: null, timeline: null } }));
  await db.put({ ...savesView.list.find((m) => m.id === idA), id: 'old', name: 'old', revision: 99 }, JSON.stringify({ save: { ...save, revision: 99 }, points: { run: null, timeline: null } }));
  await initSaves(host, async () => db);
  await new Promise((r) => setTimeout(r, 20));
  assert.equal(savesView.unreadable.get('old'), 'too old', 'marked older version');
  assert.equal(savesView.unreadable.get('cfg'), 'another config', 'this revision, another config: checked too');
  await db.remove(['cfg']);
  await initSaves(host, async () => db);
  await load('old');
  assert.equal(left.length, 2);
  assert.match(notices.at(-1), /older version this build cannot read/);
  // Import everything: the backup's rows and points replace the store's in one step, the
  // game in play joins the autosaves, and the page leaves for the backup's game, paused.
  const backup = readBackupFile(JSON.stringify({ format: 'hh-backup/1', at: 1, game: { save: { ...save, state: '{"tick":77}' }, points: { run: { ...p, tick: 70 }, timeline: null } }, saves: [{ meta: meta('bk', 'named', 1, 'kept'), body: { save } }], libraries: {}, settings: {} }));
  assert.equal(backupGameReads(backup), true);
  tick = 30;
  await importEverything(backup);
  assert.deepEqual(savesView.list.length && (await db.list()).map((m) => m.name).sort(), ['Autosave', 'kept']);
  assert.equal((await db.list()).find((m) => m.kind === 'auto').when, 'day 30', 'the game in play, kept');
  assert.deepEqual([JSON.parse(left.at(-1).sv.state).tick, left.at(-1).sv.speed, JSON.parse(await db.get('points')).run.tick], [77, 0, 70]);
  await initSaves(host, async () => db);
  // One whose game this build can't read restores the rest and keeps the game in play.
  const oldBackup = { ...backup, game: { save: { ...save, revision: 99 }, points: { run: null, timeline: null } } };
  assert.equal(backupGameReads(oldBackup), false);
  await importEverything(oldBackup);
  assert.deepEqual([left.at(-1), (await db.list()).map((m) => m.name), JSON.parse(await db.get('points')).run.tick], [{ reload: 'a backup restored' }, ['kept'], 800]);
  await initSaves(host, async () => db);
  // 429: a backup whose game storage won't take: the page reloads to the game in play (never
  // plays on, so its old libraries are never copied back over the backup's, written again
  // first), with that game's own points and a notice for after the reload.
  leaveOk = false;
  const restores0 = restores;
  await importEverything(backup);
  assert.deepEqual(
    [left.at(-1), restores - restores0, JSON.parse(await db.get('points')).run.tick, (await db.list()).map((m) => m.name).sort()],
    [{ reload: 'a backup restored, its game not loaded', notice: "The backup's saves, libraries and settings were restored; the game in play goes on, paused." }, 2, 800, ['Autosave', 'kept']],
  );
  leaveOk = true;
  await initSaves(host, async () => db);
  // 399: a game loaded from a listed save and not played since is that save: leaving it
  // writes no autosave (looking through saves never rolls the played game off); played, it does.
  tick = 40;
  const autos = () => sorted(savesView.list, 'auto').length;
  const autos0 = autos();
  origin = { id: 'bk', mark: markOf({ ...save, state: '{"tick":40}' }, 'f40') };
  await load('bk');
  assert.equal(autos(), autos0, 'an unplayed copy of a listed save: no autosave');
  assert.deepEqual(left.at(-1).sv.origin, { id: 'bk', mark: '' }, 'the loaded game names its save');
  await initSaves(host, async () => db);
  tick = 41;
  await load('bk');
  assert.equal(autos(), autos0 + 1, 'played since: autosaved');
  await initSaves(host, async () => db);
  origin = undefined;
  // 399: an imported save's time from a clock ahead is brought to now.
  const future = Date.now() + 1e9;
  const fid = await importOne(JSON.stringify({ format: 'hh-save/1', meta: meta('fut', 'named', future, 'future'), body: { save, points: { run: null, timeline: null } } }));
  assert.ok(savesView.list.find((m) => m.id === fid).at <= Date.now(), 'no save time ahead of now');
  await remove(fid);
  await remove('bk');
  assert.equal(savesView.list.some((m) => m.id === 'bk'), false);
  await wipeEverything();
  assert.deepEqual([left.at(-1), (await db.list()).length, await db.get('points')], ['wiped', 0, null]);
  tally.n += 32;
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
  await db.replaceAll([], {});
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
