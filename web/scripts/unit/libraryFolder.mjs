// The libraries' folder on disk (621): its file names, what each change does to the files, who may ask. A part of scripts/unit.mjs.
import assert from 'node:assert/strict';
import { mkdirSync, mkdtempSync, readdirSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { join, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';
import { fromHere, openCommand, stemOf, writeLibrary } from '../../libraryFolder.ts';
import { tally } from './setup.mjs';

const out = resolve(fileURLToPath(new URL('../../../', import.meta.url)), 'out');
mkdirSync(out, { recursive: true });
const root = mkdtempSync(join(out, 'unit-library-'));
const check = (f) => {
  f();
  tally.n += 1;
};
let made = 0;
/** A fresh folder: `write` sends a library, `files` and `old` list what is there as `name: text`. */
const folder = (kind = 'programs') => {
  const dir = join(root, String(made++));
  const list = (d) => {
    try {
      return Object.fromEntries(readdirSync(d, { withFileTypes: true }).filter((f) => f.isFile()).map((f) => [f.name, readFileSync(join(d, f.name), 'utf8')]));
    } catch {
      return {};
    }
  };
  return {
    dir,
    write: (entries, changes = []) => writeLibrary(dir, kind, Object.entries(entries).map(([name, text]) => ({ name, text })), changes, new Date(2026, 11, 31, 14, 5, 9)),
    files: () => list(dir),
    old: () => list(join(dir, 'old')),
  };
};
const AT = '2026-12-31_14-05-09';

try {
  check(() => {
    assert.equal(stemOf('Act2-BasicResources'), 'Act2-BasicResources');
    assert.equal(stemOf('a/b: c?'), 'a%2Fb%3A c%3F');
    assert.equal(stemOf('100%'), '100%25');
    assert.equal(stemOf('con'), '%63on');
    assert.equal(stemOf('NUL.x'), '%4EUL.x');
    assert.equal(stemOf('Console'), 'Console');
  });
  // A save, one that changes nothing, a replace (twice in a second), a delete.
  check(() => {
    const f = folder();
    f.write({ A: '1\n', B: 'b\n' });
    f.write({ A: '1\n', B: 'b\n' });
    assert.deepEqual([f.files(), f.old()], [{ 'A.txt': '1\n', 'B.txt': 'b\n' }, {}]);
    f.write({ A: '2\n', B: 'b\n' });
    f.write({ A: '3\n', B: 'b\n' });
    assert.deepEqual(f.old(), { [`A ${AT}.txt`]: '1\n', [`A ${AT} 2.txt`]: '2\n' });
    f.write({ A: '3\n' }, [{ delete: 'B', was: 'b\n' }]);
    assert.deepEqual(f.files(), { 'A.txt': '3\n' });
    assert.equal(f.old()[`B ${AT}.txt`], 'b\n');
  });
  // An empty library, or another browser's, removes nothing.
  check(() => {
    const f = folder();
    f.write({ A: '1' });
    f.write({});
    f.write({ C: 'c' });
    assert.deepEqual([f.files(), f.old()], [{ 'A.txt': '1', 'C.txt': 'c' }, {}]);
  });
  // A rename leaves no old copy, its own lines following included; run again it does nothing.
  check(() => {
    const f = folder();
    f.write({ A: 'load "A" into B' });
    const rename = [{ rename: 'A', to: 'Z', was: 'load "A" into B', now: 'load "Z" into B' }];
    f.write({ Z: 'load "Z" into B' }, rename);
    f.write({ Z: 'load "Z" into B' }, rename);
    assert.deepEqual([f.files(), f.old()], [{ 'Z.txt': 'load "Z" into B' }, {}]);
    // An edit sent with a rename that had to wait is still a replace.
    const late = folder();
    late.write({ A: '1' });
    late.write({ Z: '2' }, [{ rename: 'A', to: 'Z', was: '1', now: '1' }]);
    assert.deepEqual([late.files(), Object.values(late.old())], [{ 'Z.txt': '2' }, ['1']]);
    // Only in capitals.
    f.write({ z: 'load "z" into B' }, [{ rename: 'Z', to: 'z', was: 'load "Z" into B', now: 'load "z" into B' }]);
    assert.deepEqual([f.files(), f.old()], [{ 'z.txt': 'load "z" into B' }, {}]);
  });
  // A file of the new name that no entry held, and one edited by hand, go to old/.
  check(() => {
    const f = folder();
    f.write({ A: 'a', Z: 'left over' });
    writeFileSync(join(f.dir, 'A.txt'), 'by hand');
    f.write({ Z: 'a' }, [{ rename: 'A', to: 'Z', was: 'a', now: 'a' }]);
    assert.deepEqual(f.files(), { 'Z.txt': 'a' });
    assert.deepEqual(Object.values(f.old()).sort(), ['by hand', 'left over']);
  });
  // Names that differ in capitals, and two entries of one name: a file each, kept through a delete.
  check(() => {
    const f = folder();
    f.write({ PhaseB: '1', phaseb: '2', 'a/b: c?': '3', '..': '4', con: '5' });
    assert.deepEqual(f.files(), { 'PhaseB.txt': '1', 'phaseb (%2).txt': '2', 'a%2Fb%3A c%3F.txt': '3', '...txt': '4', '%63on.txt': '5' });
    f.write({ phaseb: '2b' }, [{ delete: 'PhaseB', was: '1' }]);
    assert.equal(f.files()['phaseb (%2).txt'], '2b');
    assert.equal(f.files()['PhaseB.txt'], undefined);
    const two = folder();
    const send = (texts, changes = []) => writeLibrary(two.dir, 'programs', texts.map((text) => ({ name: 'A', text })), changes);
    send(['1', '2']);
    send(['1', '2']);
    assert.deepEqual([two.files(), two.old()], [{ 'A.txt': '1', 'A (%2).txt': '2' }, {}]);
    send(['2'], [{ delete: 'A', was: '1' }]);
    // Sent again, it leaves the other's file.
    send(['2'], [{ delete: 'A', was: '1' }]);
    assert.deepEqual([two.files(), Object.values(two.old())], [{ 'A (%2).txt': '2' }, ['1']]);
  });
  // 638: names one within another: `foo.` is not `foo`, nor is `a (%)` a later `a`.
  check(() => {
    const f = folder();
    const send = (o, changes = []) => writeLibrary(f.dir, 'programs', Object.entries(o).map(([name, text]) => ({ name, text })), changes);
    send({ foo: '1', 'foo.': '2', 'a (%)': '3', a: '4' });
    send({ foo: '1b', 'foo.': '2b', 'a (%)': '3b', a: '4b' });
    assert.deepEqual(f.files(), { 'foo.txt': '1b', 'foo..txt': '2b', 'a (%25).txt': '3b', 'a.txt': '4b' });
  });
  // ...and many of one name, past the numbers a character's code could be.
  check(() => {
    const f = folder();
    const texts = Array.from({ length: 12 }, (_, i) => ({ name: 'a', text: `${i}` }));
    for (let twice = 0; twice < 2; twice++) writeLibrary(f.dir, 'programs', texts, []);
    assert.deepEqual([Object.keys(f.files()).length, 'a (%100).txt' in f.files(), 'a (%10).txt' in f.files(), f.old()], [12, true, false, {}]);
  });
  // A file that can't be replaced (nothing can go to old/) is left whole, and stops no other.
  check(() => {
    const f = folder();
    f.write({ A: '1' });
    writeFileSync(join(f.dir, 'old'), 'in the way');
    assert.throws(() => f.write({ A: '2', B: 'b' }));
    assert.deepEqual([f.files()['A.txt'], f.files()['B.txt']], ['1', 'b']);
    rmSync(join(f.dir, 'old'));
    f.write({ A: '2', B: 'b' });
    assert.deepEqual([f.files(), Object.values(f.old())], [{ 'A.txt': '2', 'B.txt': 'b' }, ['1']]);
  });
  // A talent setup written on another rules revision is the same setup.
  check(() => {
    const f = folder('talents');
    f.write({ T: '{\n  "rules_revision": 5,\n  "x": 1 }' });
    f.write({ T: '{\n  "rules_revision": 6,\n  "x": 1 }' });
    assert.deepEqual([f.files(), f.old()], [{ 'T.json': '{\n  "rules_revision": 5,\n  "x": 1 }' }, {}]);
    f.write({ T: '{\n  "rules_revision": 6,\n  "x": 2 }' });
    assert.equal(Object.keys(f.old()).length, 1);
  });
  // The folder is opened by one fixed command; only this machine's own pages may ask.
  check(() => {
    assert.deepEqual(openCommand('C:\\x\\programs', 'win32'), ['explorer.exe', ['C:\\x\\programs']]);
    const ask = (o = {}, headers = {}) =>
      fromHere({ method: 'POST', socket: { remoteAddress: '127.0.0.1', localAddress: '127.0.0.1', ...o }, headers: { host: 'localhost:5173', origin: 'http://localhost:5173', 'content-type': 'application/json', ...headers } });
    assert.equal(ask(), true);
    assert.equal(ask({ remoteAddress: '::1' }), true);
    assert.equal(ask({ remoteAddress: '192.168.1.5', localAddress: '192.168.1.5' }, { host: '192.168.1.5:5173', origin: 'http://192.168.1.5:5173' }), true);
    assert.equal(ask({ remoteAddress: '192.168.1.9', localAddress: '192.168.1.5' }), false);
    assert.equal(ask({}, { origin: 'https://example.com' }), false);
    assert.equal(ask({}, { host: 'example.com', origin: 'http://example.com' }), false);
    assert.equal(ask({}, { 'content-type': 'text/plain' }), false);
  });
} finally {
  rmSync(root, { recursive: true, force: true });
}
