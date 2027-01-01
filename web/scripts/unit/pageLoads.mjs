// Every module Root.tsx (the splash screen and App.tsx) imports loads with no text read (523): the rows of content/panels.json
// come with the engine, after the modules, and a read before then keeps the page from opening.
// It catches what panelText.mjs's scan can't, a read through a helper. A part of scripts/unit.mjs.
import assert from 'node:assert/strict';
import { fileURLToPath } from 'node:url';
import { createServer } from 'vite';
import { tally } from './setup.mjs';

/** Stands in for the browser's objects while the modules load: any property, call or `new`
 * gives itself; a storage has nothing kept. */
const any = new Proxy(function () {}, { get: (_, k) => (k === Symbol.toPrimitive ? () => '' : k === Symbol.iterator ? [][k].bind([]) : any), apply: () => any, construct: () => any });
const storage = { getItem: () => null, setItem() {}, removeItem() {} };
const stubs = { document: any, window: any, location: any, matchMedia: any, addEventListener: any, localStorage: storage, sessionStorage: storage };
const old = Object.keys(stubs).map((k) => [k, Object.getOwnPropertyDescriptor(globalThis, k)]);

const WASM = '\0no-wasm';
const server = await createServer({
  root: fileURLToPath(new URL('../../', import.meta.url)),
  configFile: false,
  logLevel: 'silent',
  server: { middlewareMode: true, hmr: false, ws: false, watch: null },
  optimizeDeps: { noDiscovery: true },
  // Nothing of the engine runs as the modules load, so none is needed here.
  plugins: [{ name: 'no-wasm', enforce: 'pre', resolveId: (id) => (id.endsWith('hh_wasm.js') ? WASM : null), load: (id) => (id === WASM ? 'export default () => {};' : null) }],
});
try {
  for (const [k, value] of Object.entries(stubs)) Object.defineProperty(globalThis, k, { value, configurable: true, writable: true });
  // Vite's own copy of panelText.ts, apart from the one setup.mjs gave the rows to.
  const { panelText } = await server.ssrLoadModule('/src/panelText.ts');
  let early = null;
  try {
    panelText('timeline.until_one');
  } catch (e) {
    early = e;
  }
  if (!/before the engine loaded/.test(early?.message)) throw new Error('the check has rows of its own, so it would miss a read');
  await server.ssrLoadModule('/src/ui/Root.tsx');

  // 638: a tab stays in its own slot over a refresh, whichever slot another tab has played since.
  const holds = () => {
    const m = new Map();
    return { getItem: (k) => m.get(k) ?? null, setItem: (k, v) => void m.set(k, String(v)), removeItem: (k) => void m.delete(k) };
  };
  for (const k of ['localStorage', 'sessionStorage']) Object.defineProperty(globalThis, k, { value: holds(), configurable: true, writable: true });
  const { lastSlot, setActiveSlot, tabSlot } = await server.ssrLoadModule('/src/save.ts');
  const { SLOT_KEY, slotKey } = await server.ssrLoadModule('/src/storageKeys.ts');
  assert.equal(tabSlot(), null);
  for (const s of [1, 2]) localStorage.setItem(slotKey(s), '{"state":"{}"}');
  setActiveSlot(1);
  localStorage.setItem(SLOT_KEY, '2');
  assert.deepEqual([tabSlot(), lastSlot()], [1, 2]);
  localStorage.removeItem(slotKey(1));
  assert.equal(tabSlot(), null, 'its game deleted since');
} finally {
  for (const [k, d] of old) {
    if (d) Object.defineProperty(globalThis, k, d);
    else delete globalThis[k];
  }
  await server.close();
}
tally.n += 4;
