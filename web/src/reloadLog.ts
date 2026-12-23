// The dev server's reload log (465): each page notes in this tab's sessionStorage why it is
// about to reload, and the next one tells the server, which adds a line to out/reloads.log
// (devReload.ts, which also gives the page this file as a script of its own). Does nothing in a
// built page.

import { LEAVING_KEY } from './storageKeys';

/** What the last page in this tab left: `why` when it knew, `at` when it went. Neither: it
 * never said goodbye. */
interface Leaving {
  at?: number;
  why?: string;
}

const read = (): Leaving | null => {
  try {
    return JSON.parse(sessionStorage.getItem(LEAVING_KEY) ?? 'null') as Leaving | null;
  } catch {
    return null;
  }
};
const write = (l: Leaving): void => {
  try {
    sessionStorage.setItem(LEAVING_KEY, JSON.stringify(l));
  } catch {}
};

/** This page is about to reload, and why. */
export function noteReload(why: string): void {
  if (import.meta.env.DEV) write({ at: Date.now(), why });
}

/** Why this page was loaded, or null for a tab's first page. */
function reasonFor(last: Leaving | null): string | null {
  if (last?.why) return last.why;
  if ((document as { wasDiscarded?: boolean }).wasDiscarded) return 'the browser discarded the tab in the background and loaded it again';
  const nav = performance.getEntriesByType('navigation')[0] as PerformanceNavigationTiming | undefined;
  if (last?.at === undefined)
    return last || nav?.type === 'reload' ? 'unknown: the last page ended without a goodbye (a crash, the browser closed, or a copied tab)' : null;
  return nav?.type === 'reload'
    ? 'unknown: nothing here asked for it (a refresh by hand, most likely)'
    : 'opened again in the same tab (the address bar, a link, or Back)';
}

// Once a page, though Vite may serve this file under two addresses (its script, store.ts's import).
const page = globalThis as { __hhReloadLog?: true };
if (import.meta.env.DEV && !page.__hhReloadLog) {
  page.__hhReloadLog = true;
  const last = read();
  write({});
  const why = reasonFor(last);
  if (why)
    void fetch(`${import.meta.env.BASE_URL}__reload`, {
      method: 'POST',
      body: JSON.stringify({ at: last?.at ?? Date.now(), why }),
    }).catch(() => {});

  addEventListener('pagehide', () => write({ ...read(), at: Date.now() }));
  // Back from the browser's page cache: the same page goes on.
  addEventListener('pageshow', (e) => {
    if (e.persisted) write({});
  });
}

// Each time this file runs, not once a page: a second run under another address drops the
// first's `import.meta.hot` listeners.
if (import.meta.env.DEV) {
  let leaving = false;
  addEventListener('beforeunload', () => (leaving = true));
  addEventListener('pageshow', () => (leaving = false));
  import.meta.hot?.on('vite:beforeFullReload', (p) => noteReload((p as { why?: string }).why ?? 'Vite asked, giving no reason'));
  import.meta.hot?.on('vite:ws:disconnect', () => {
    // Vite's client reloads the page as soon as the server answers again.
    if (!leaving) noteReload("lost the server's connection");
  });
}
