// The libraries' folder on disk (621): one plain text file per saved program in `<dir>/programs/`,
// one Export libraries file per talent setup in `<dir>/talents/`, each with an `old/` for what a
// file held before it was replaced or deleted. Written by the dev server and `vite preview` from
// what the page sends (src/libraryFolder.ts); nothing here is ever read back into the game.
//
//   GET  /__libraries        {programs, talents}: the two folders
//   POST /__libraries        {kind, entries: [{name, text}], changes: [Change]}: the whole library
//                            as it stands, and the renames and deletes that led to it
//   POST /__libraries/open   {kind}: opens that folder in the system's file manager
//
// `?bot=1`: a browser under automation, whose files go to `out/library/`. Only this machine is
// answered. A file no entry names is left alone unless a `delete` names it, so a page with an empty
// or another library removes nothing.

import { spawn } from 'node:child_process';
import { existsSync, mkdirSync, readdirSync, readFileSync, renameSync, writeFileSync } from 'node:fs';
import type { IncomingMessage, ServerResponse } from 'node:http';
import { join, resolve } from 'node:path';
import type { Plugin } from 'vite';

export type Kind = 'programs' | 'talents';
const EXT: Record<Kind, string> = { programs: '.txt', talents: '.json' };

export interface Entry {
  name: string;
  text: string;
}
/** What the player did in the Library: `was` is the entry's text just before, `now` just after. */
export type Change = { rename: string; to: string; was: string; now: string } | { delete: string; was: string };

/** A name Windows keeps for a device, whatever follows its first dot. */
const DEVICE = /^(con|prn|aux|nul|conin\$|conout\$|com[0-9¹²³]|lpt[0-9¹²³])\s*(\.|$)/i;
const code = (c: string) => `%${c.charCodeAt(0).toString(16).toUpperCase().padStart(2, '0')}`;

/** A name as a file name, its extension aside. A character Windows refuses is written as `%` and its
 * code (`a/b` is `a%2Fb`), and so is `%` itself, so two names never give one; a device name (`CON`)
 * has its first letter written so. */
export function stemOf(name: string): string {
  const stem = name.replace(/[\u0000-\u001f\u007f<>:"/\\|?*%]/g, code);
  return DEVICE.test(stem) ? code(stem) + stem.slice(1) : stem;
}

/** Two file names Windows takes for one compare equal (its fold is no wider than this). */
const fold = (file: string) => file.toUpperCase().toLowerCase();

/** The files in `dir` that are `name`'s: its own, or ` (%2)`, ` (%3)`... where another name, the same but
 * for capitals, or an entry of the same name had it first (no name's own file ends so: a character's code has two digits, and these never do). */
function filesOf(dir: string, kind: Kind, name: string): string[] {
  const stem = stemOf(name);
  return readdirSync(dir, { withFileTypes: true })
    .filter((f) => f.isFile())
    .map((f) => f.name)
    // 638: the stem and the extension apart: `foo.txt` is not the file of a name `foo.`, `foo..txt`.
    .filter((f) => f.length >= stem.length + EXT[kind].length && f.startsWith(stem) && f.endsWith(EXT[kind]) && /^( \(%(\d|\d{3,})\))?$/.test(f.slice(stem.length, -EXT[kind].length)))
    .sort((a, b) => a.length - b.length || (a < b ? -1 : 1));
}

/** A file name for `name` that no file in `dir` has, `but` aside (the file about to take it). */
function freeFile(dir: string, kind: Kind, name: string, but?: string): string {
  const taken = new Set(readdirSync(dir).filter((f) => f !== but).map(fold));
  for (let n = 1; ; n = n === 9 ? 100 : n + 1) {
    const file = `${stemOf(name)}${n === 1 ? '' : ` (%${n})`}${EXT[kind]}`;
    if (!taken.has(fold(file))) return file;
  }
}

const read = (dir: string, file: string) => readFileSync(join(dir, file), 'utf8');

/** A talent setup's file names the rules revision it was written on; one from another holds the same setup. */
const same = (a: string, b: string) => {
  const bare = (t: string) => t.replace(/"rules_revision":\s*\d+/, '');
  return a === b || bare(a) === bare(b);
};

/** Moves a file to `old/`, the local date and time in its name; never over one there. */
function archive(dir: string, kind: Kind, file: string, now: Date): void {
  const p = (n: number) => String(n).padStart(2, '0');
  const at = `${now.getFullYear()}-${p(now.getMonth() + 1)}-${p(now.getDate())}_${p(now.getHours())}-${p(now.getMinutes())}-${p(now.getSeconds())}`;
  const old = join(dir, 'old');
  mkdirSync(old, { recursive: true });
  const stem = `${file.slice(0, -EXT[kind].length)} ${at}`;
  let to = `${stem}${EXT[kind]}`;
  for (let n = 2; existsSync(join(old, to)); n++) to = `${stem} ${n}${EXT[kind]}`;
  renameSync(join(dir, file), join(old, to));
}

/** Brings `dir` to `entries`, after the player's `changes` in order. A file that can't be moved or
 * written stops none of the others: the first such error is thrown at the end, and the same call again
 * does only what is left. */
export function writeLibrary(dir: string, kind: Kind, entries: Entry[], changes: Change[], now = new Date()): void {
  // An empty library makes no folder.
  if (entries.length === 0 && (changes.length === 0 || !existsSync(dir))) return;
  mkdirSync(dir, { recursive: true });
  const equals = (file: string, text: string) => {
    try {
      return kind === 'talents' ? same(read(dir, file), text) : read(dir, file) === text;
    } catch {
      // Unreadable now: not known to hold it.
      return false;
    }
  };
  // Of an old library's two entries of one name, the file that holds this one's text.
  const pick = (name: string, text: string) => {
    const files = filesOf(dir, kind, name);
    return files.find((f) => equals(f, text)) ?? files[0];
  };
  const errors: unknown[] = [];
  const attempt = (f: () => void) => {
    try {
      f();
    } catch (e) {
      errors.push(e);
    }
  };
  const change = (c: Change) => {
    if ('delete' in c) {
      const file = pick(c.delete, c.was);
      // The library's other entry of that name keeps its own file.
      const other = entries.some((e) => e.name === c.delete);
      if (file !== undefined && (!other || equals(file, c.was))) archive(dir, kind, file, now);
      return;
    }
    const file = c.rename === c.to ? undefined : pick(c.rename, c.was);
    if (file === undefined) return;
    // The library held no other entry of the new name: a file of it is a leftover.
    for (const f of filesOf(dir, kind, c.to)) archive(dir, kind, f, now);
    const to = freeFile(dir, kind, c.to, file);
    const known = equals(file, c.was);
    renameSync(join(dir, file), join(dir, to));
    // A line of its own that loads it by name follows the rename: no old version either.
    if (known && !equals(to, c.now)) writeFileSync(join(dir, to), c.now, 'utf8');
  };
  for (const c of changes) attempt(() => change(c));
  // Every entry that has its file already claims it, then the rest take or make theirs.
  const claimed = new Set<string>();
  const claim = (e: Entry, ok: (file: string) => boolean) => {
    const file = filesOf(dir, kind, e.name).find((f) => !claimed.has(f) && ok(f));
    if (file !== undefined) claimed.add(file);
    return file;
  };
  const rest = entries.filter((e) => claim(e, (f) => equals(f, e.text)) === undefined);
  const write = (e: Entry) => {
    let file = claim(e, () => true);
    if (file !== undefined) archive(dir, kind, file, now);
    else claimed.add((file = freeFile(dir, kind, e.name)));
    // `wx`: never over a file.
    writeFileSync(join(dir, file), e.text, { encoding: 'utf8', flag: 'wx' });
  };
  for (const e of rest) attempt(() => write(e));
  if (errors.length > 0) throw errors[0];
}

/** The command that shows a folder in the system's file manager. */
export function openCommand(dir: string, platform: string = process.platform): [string, string[]] {
  return [platform === 'win32' ? 'explorer.exe' : platform === 'darwin' ? 'open' : 'xdg-open', [dir]];
}

/** Whether a request comes from this machine, sent by a page this server served: another PC playing
 * over the network, and another site open in the same browser, are refused. */
export function fromHere(req: Pick<IncomingMessage, 'headers' | 'method'> & { socket: { remoteAddress?: string; localAddress?: string } }): boolean {
  const { remoteAddress: from, localAddress: at } = req.socket;
  if (!from || !(from === at || from === '::1' || /^(::ffff:)?127\./.test(from))) return false;
  const host = req.headers.host ?? '';
  // A name that is not this machine's own could be another site's, pointed here.
  if (!/^(localhost|[\d.]+|\[[\da-f:.]+\])(:\d+)?$/i.test(host)) return false;
  const origin = req.headers.origin;
  if (origin !== undefined && origin.replace(/^https?:\/\//, '') !== host) return false;
  return req.method !== 'POST' || /^application\/json\b/.test(req.headers['content-type'] ?? '');
}

const isText = (x: unknown): x is string => typeof x === 'string';
/** Half of a surrogate pair can't be written in a file name. */
const isName = (x: unknown): x is string => isText(x) && x !== '' && !/\p{Surrogate}/u.test(x);

/** The posted library, or an error for one that can never be taken. */
function readBatch(body: string): { kind: Kind; entries: Entry[]; changes: Change[] } {
  const b = JSON.parse(body) as { kind: Kind; entries: Entry[]; changes: Change[] };
  const ok =
    Object.hasOwn(EXT, b.kind) &&
    Array.isArray(b.entries) &&
    b.entries.every((e) => isName(e.name) && isText(e.text)) &&
    Array.isArray(b.changes) &&
    b.changes.every((c) => isText(c.was) && ('delete' in c ? isName(c.delete) : isName(c.rename) && isName(c.to) && isText(c.now)));
  if (!ok) throw new Error('bad library batch');
  return b;
}

/** The endpoint, on the dev server and preview. `dir`: the player's folder; `botDir`: a browser's under automation. */
export function libraryServer(dir: string, botDir: string): Plugin {
  const handle = (req: IncomingMessage, res: ServerResponse) => {
    const answer = (status: number, text = '') => {
      res.statusCode = status;
      res.end(text);
    };
    if (!fromHere(req)) return answer(403);
    const url = new URL(req.url ?? '', 'http://x');
    // A headless browser is no player either, whatever its page says.
    const bot = url.searchParams.has('bot') || /headless/i.test(req.headers['user-agent'] ?? '');
    const base = bot ? botDir : dir;
    const folder = (kind: Kind) => resolve(base, kind);
    if (req.method === 'GET') {
      res.setHeader('Content-Type', 'application/json');
      return answer(200, JSON.stringify({ programs: folder('programs'), talents: folder('talents') }));
    }
    if (req.method !== 'POST') return answer(405);
    let body = '';
    req.setEncoding('utf8');
    req.on('data', (c: string) => (body += c));
    req.on('end', () => {
      if (url.pathname === '/open') {
        let at: string;
        try {
          const { kind } = JSON.parse(body) as { kind: Kind };
          if (!Object.hasOwn(EXT, kind)) throw new Error('no such library');
          at = folder(kind);
        } catch (e) {
          return answer(400, String(e));
        }
        try {
          mkdirSync(at, { recursive: true });
        } catch (e) {
          return answer(500, String(e));
        }
        const [exe, args] = openCommand(at);
        const p = spawn(exe, args, { detached: true, stdio: 'ignore' });
        // Explorer's exit code says nothing (1 when it opened).
        p.once('spawn', () => answer(204));
        p.once('error', (e) => answer(500, String(e)));
        p.unref();
        return;
      }
      let batch: ReturnType<typeof readBatch>;
      try {
        batch = readBatch(body);
      } catch (e) {
        return answer(400, String(e));
      }
      try {
        writeLibrary(folder(batch.kind), batch.kind, batch.entries, batch.changes);
        answer(204);
      } catch (e) {
        // The folder can't be written now (a file held open, say): the page keeps the batch and retries.
        answer(500, String(e));
      }
    });
  };
  return {
    name: 'hh-libraries',
    configureServer(server) {
      server.middlewares.use('/__libraries', handle);
      server.config.logger.info(`saved programs and talents: ${dir}`);
    },
    configurePreviewServer(server) {
      server.middlewares.use('/__libraries', handle);
    },
  };
}
