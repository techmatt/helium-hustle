// A page on a `vite preview` (HH_URL) that opens the Space screen on a state of states.mjs, for
// 596's browser scripts. Shots and logs go to out/596_space_view_scout_hunts_and_cards/<name>/.
import { mkdirSync } from 'node:fs';
import { resolve } from 'node:path';
import { launch, driver, capture, pageUrl, sleep, q } from '../../../web/scripts/cdp.mjs';

export { sleep };
export async function open(name, size = { width: 1600, height: 950 }) {
  const here = resolve('out/596_space_view_scout_hunts_and_cards', name);
  mkdirSync(here, { recursive: true });
  const b = await launch({ ...size, emulate: true, profileRoot: resolve(here, 'profile'), log: true });
  const { evaluate, send } = b;
  const d = driver(b, { url: pageUrl('check596'), settle: 500, readyMs: 60000 });
  let served = null;
  /** Opens the game on `state` (the mid-Act 2 checkpoint's file answered with it), paused, on Space. */
  const serve = async (state) => {
    if (served) await send('Page.removeScriptToEvaluateOnNewDocument', { identifier: served });
    else await d.load();
    const source = `{ const real = window.__realFetch ??= window.fetch; window.fetch = async (u, o) => {
      const r = await real(u, o);
      if (!String(u).endsWith('mid_act2.json')) return r;
      const c = await r.json(); c.state = ${q(state)}; c.actions = [];
      return new Response(JSON.stringify(c), { headers: { 'Content-Type': 'application/json' } }); }; }`;
    served = (await send('Page.addScriptToEvaluateOnNewDocument', { source })).result?.identifier;
    await evaluate(source);
    await d.namedCheckpoint('mid_act2');
    await d.clearModals();
    await d.speed(0);
    await d.panel('space');
    await sleep(500);
  };
  const swarm = () => evaluate('window.hhDebug.swarm()');
  const field = () => evaluate('window.hhDebug.field()');
  const text = (id) => evaluate(`(() => { const e = document.querySelector('[data-testid="${id}"]'); return e ? e.innerText.replace(/\\s+/g, ' ').trim() : null; })()`);
  const shot = (n) => capture(b, resolve(here, `${n}.png`));
  return { b, d, evaluate, send, serve, swarm, field, text, shot, here };
}
