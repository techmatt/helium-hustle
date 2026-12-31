// (621) The saved programs and talent setups as files on disk: the page's half. Each change to a
// library sends the whole of it, with the rename or delete that made it, to the local server's
// `/__libraries` (../libraryFolder.ts, which writes the files and says what each request is); a page
// just loaded sends both libraries once. One way only: nothing is read back. Where no local server
// answers (the deploy build, another PC on the network) nothing is sent and `folderOf` is null.
//
// store.ts `layLibraries` calls `sync` with every view, and `act` calls `note` for a rename or
// delete. A send that fails never holds up the game: it is said once and tried again.

import { panelText } from './panelText';

type Kind = 'programs' | 'talents';
interface Entry {
  name: string;
  text: string;
}
type Change = { rename: string; to: string; was: string; now: string } | { delete: string; was: string };

const STATIC = typeof __HH_STATIC__ !== 'undefined' && __HH_STATIC__;
const ENDPOINT = `${import.meta.env.BASE_URL}__libraries`;
/** Tried again this long after a send that failed. */
const RETRY_MS = 5000;
/** The most a request that must outlive its page may hold, in characters (the browser allows the
 * page 64 KB of them in all). */
const KEEPALIVE_MAX = 60_000;

/** The folders, once the server has said it is there. */
let folders: Record<Kind, string> | null = null;
/** False once it is known that no server takes these: nothing is kept to send. */
let wanted = !STATIC;
/** One library's requests. */
interface Line {
  /** Those not taken yet, oldest first: each state of a library is written, so none skips `old/`. */
  queue: { entries: Entry[]; changes: Change[] }[];
  sending: boolean;
  retry: number | undefined;
  /** A failure was said, and nothing has been written since. */
  said: boolean;
  /** The library as last queued (its JSON), and the player's changes to it since. */
  last: string | null;
  changes: ((now: Entry[]) => Change)[];
}
/** Apart, so a file of one that can't be written holds up nothing of the other. */
const newLine = (): Line => ({ queue: [], sending: false, retry: undefined, said: false, last: null, changes: [] });
const lines: Record<Kind, Line> = { programs: newLine(), talents: newLine() };
const KINDS: Kind[] = ['programs', 'talents'];
let say: (text: string) => void = () => {};

/** Where a library's files are, or null where there is no folder to open. */
export function folderOf(kind: Kind): string | null {
  return folders?.[kind] ?? null;
}

const url = (path = '') => `${ENDPOINT}${path}${navigator.webdriver ? '?bot=1' : ''}`;
const post = (path: string, body: string) => {
  const go = (keepalive: boolean) => fetch(url(path), { method: 'POST', headers: { 'Content-Type': 'application/json' }, body, keepalive });
  // Refused for room, a small one goes as any other.
  return body.length < KEEPALIVE_MAX ? go(true).catch(() => go(false)) : go(false);
};

/** Asks the server for its folders, until it answers. `notice` says a failure; `changed`: `folderOf`
 * has an answer. */
export async function start(notice: (text: string) => void, changed: () => void): Promise<void> {
  if (!wanted) return;
  say = notice;
  let why = '';
  try {
    const r = await fetch(url());
    if (r.status >= 500) why = await reason(r);
    else {
      // A static host may answer with its index page: no server there.
      const j = r.ok ? ((await r.json().catch(() => null)) as Record<Kind, unknown> | null) : null;
      if (typeof j?.programs !== 'string' || typeof j.talents !== 'string') return stop();
      folders = { programs: j.programs, talents: j.talents };
    }
  } catch (e) {
    why = String(e);
  }
  if (!wanted) return;
  if (!folders) {
    // A server restarting, say: what is saved meanwhile waits.
    for (const kind of KINDS) if (lines[kind].queue.length > 0) failed(kind, why);
    window.setTimeout(() => void start(notice, changed), RETRY_MS);
    return;
  }
  changed();
  for (const kind of KINDS) void send(kind);
}

/** Sends nothing more: no server takes these, or another tab holds the game, whose library is newer
 * than anything still waiting here. */
export function stop(): void {
  wanted = false;
  for (const kind of KINDS) {
    window.clearTimeout(lines[kind].retry);
    lines[kind].queue = [];
  }
}

/** The player renamed or deleted entry `at` of a library, which held `was` until now. */
export function note(kind: Kind, what: 'rename' | 'delete', at: number, was: Entry): void {
  if (!wanted) return;
  // The new name as the engine kept it, read once the library is in hand.
  lines[kind].changes.push((now) => (what === 'delete' ? { delete: was.name, was: was.text } : { rename: was.name, to: now[at]?.name ?? was.name, was: was.text, now: now[at]?.text ?? was.text }));
}

/** The library as it stands (`json`: the same as text, to tell a change by): sent if it changed. */
export function sync<T extends { name: string }>(kind: Kind, json: string, library: T[], textOf: (entry: T) => string): void {
  if (!wanted) return;
  const line = lines[kind];
  // A rename to the name it had changes nothing: its note goes too.
  if (json !== line.last) {
    line.last = json;
    const entries = library.map((e): Entry => ({ name: e.name, text: textOf(e) }));
    line.queue.push({ entries, changes: line.changes.map((c) => c(entries)) });
    void send(kind);
  }
  if (line.changes.length > 0) line.changes = [];
}

function failed(kind: Kind, why: string): void {
  if (!lines[kind].said) say(panelText('notice.library_folder_failed', { why }));
  lines[kind].said = true;
}

const reason = async (r: Response) => `${r.status} ${await r.text().catch(() => '')}`.trim().slice(0, 200);

/** Sends what a library has queued, one request at a time and in order. */
async function send(kind: Kind): Promise<void> {
  const line = lines[kind];
  if (line.sending || !folders) return;
  line.sending = true;
  window.clearTimeout(line.retry);
  while (line.queue.length > 0) {
    const head = line.queue[0];
    let why: string;
    try {
      const r = await post('', JSON.stringify({ kind, ...head }));
      if (r.ok) {
        line.queue.shift();
        line.said = false;
        continue;
      }
      why = await reason(r);
      if (r.status < 500) {
        // One it can never take is dropped; the next change sends the library whole again.
        line.queue.shift();
      } else if (line.queue.length > 1) {
        // It wrote all it could, and a file is held: the newer state goes on, the rest of this with it.
        line.queue.shift();
        line.queue[0].changes.unshift(...head.changes);
        failed(kind, why);
        continue;
      }
    } catch (e) {
      why = String(e);
    }
    if (!wanted) break;
    failed(kind, why);
    if (line.queue.length > 0) line.retry = window.setTimeout(() => void send(kind), RETRY_MS);
    break;
  }
  line.sending = false;
}

/** Opens a library's folder in the system's file manager. */
export async function openFolder(kind: Kind): Promise<void> {
  try {
    const r = await post('/open', JSON.stringify({ kind }));
    if (!r.ok) say(panelText('notice.folder_not_opened', { why: await reason(r) }));
  } catch (e) {
    say(panelText('notice.folder_not_opened', { why: String(e) }));
  }
}
