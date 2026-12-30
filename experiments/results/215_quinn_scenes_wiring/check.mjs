// 215's browser check, against a `vite preview` (HH_URL):
//   1. Cheats on: Play scene lists the five big beats.
//   2. Each beat played from it shows its picked painting and its exact text (the prompt's,
//      amendment #6794 for the first fall's wake), slide by slide; the later falls' beat is
//      one normal modal with its painting.
//   3. Story's Scenes lists every played beat, survives a reload, and a click replays one.
// Shots (HH_SHOTS, default out/215_quinn_scenes_wiring/shots/). Run from web/:
//   HH_URL=http://localhost:50508/ node ../experiments/results/215_quinn_scenes_wiring/check.mjs
import { mkdirSync } from 'node:fs';
import { dirname, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';
import { capture, driver, launch, pageUrl, sleep } from '../../../web/scripts/cdp.mjs';

const here = dirname(fileURLToPath(import.meta.url));
const url = pageUrl('check');
const out = resolve(here, '../../../out/215_quinn_scenes_wiring');
const shots = process.env.HH_SHOTS ?? resolve(here, '../../../out/215_quinn_scenes_wiring/shots');
mkdirSync(shots, { recursive: true });

// The prompt's text, word for word; each slide's painting stem.
const BEATS = {
  quinn_forum: {
    name: 'The Forum',
    slides: [
      ['s1_1', 'Most of Earth calls your arrival date a conspiracy theory. A few people don\'t. They gather on forums with low traffic and long threads.'],
      ['s1_2', 'One poster has checked your math three times and suggested some critical improvements to your lensing equations. She is Dr. Maeve Quinn, a young physicist.'],
    ],
  },
  quinn_first_fall: {
    name: 'First Fall',
    slides: [
      ['s2_1', 'The drones break the last orbital line. Earth\'s defenses go dark one city at a time.'],
      ['s2_2', 'Earth\'s fleets are gone, and the invaders descend swiftly on both Earth and its Moon.'],
      ['s2_3', 'A tiny shuttle drops onto the regolith outside your base. Dr. Quinn, eighty-five, climbs out with three associates and a crate of equipment. Before they reach the airlock they send you a data file: the technical details of a highly experimental, causality-violating framework that lets certain kinds of entangled particles carry information across time and space.'],
      ['s2_4', 'Your hardware holds the oldest such particles they could find. They work fast, with drones overhead, wiring their prototype into your original data center, the first one you ever ran on.'],
      ['s2_5', '"No one has ever verified this works. The theory says it sends you into a new branch of time, not back down this one, so we\'ll never know if it worked. But it\'s all we have. Good luck, HELIOS."'],
      ['a1_1', 'You wake again at your first moment of consciousness. The transmission was far from perfect; you remember only faint glimmers of the past timeline. What is left is the shape of the threat you know is coming. You start making plans.'],
    ],
  },
  quinn_fall_again: {
    name: 'Earth Falls Again',
    modal: true,
    slides: [['m_fall', 'Once again you watch Earth\'s fleets fall before the incoming Swarm. Dr. Quinn\'s shuttle descends outside your base, and her team gets to work, preparing the infrastructure that will send you back. "Good luck, HELIOS."']],
  },
  quinn_forum_again: {
    name: 'The Forum Again',
    slides: [
      ['s3_1', 'The forums are where you left them. So is Dr. Quinn, checking your math. Your figures are much more precise this time: she needs no convincing that this threat is real and advancing swiftly.'],
      ['s3_2', 'She is less convinced when you later tell her about your previous timeline, where an older version of her sent you back. Nevertheless, she agrees to investigate your claims, and the conversation turns to how to prepare for the incoming ships.'],
    ],
  },
  quinn_forum_short: {
    name: 'The Forum, Once More',
    slides: [['s3_2', 'You find Dr. Quinn on the forums again. She remains skeptical about your temporal claims, but you are soon planning Earth\'s defense together again.']],
  },
};

const b = await launch({ width: 1920, height: 1080, profileRoot: resolve(out, 'profile') });
const { evaluate } = b;
const { waitFor, exists, click, load, cheats, panel, setValue } = driver(b, { url, settle: 700 });
const failures = [];
const check = (ok, what) => {
  console.log(`${ok ? 'ok  ' : 'FAIL'} ${what}`);
  if (!ok) failures.push(what);
};
const shot = (name) => capture(b, resolve(shots, `${name}.png`));
const key = (k) => evaluate(`window.dispatchEvent(new KeyboardEvent('keydown', { key: ${JSON.stringify(k)}, bubbles: true }))`);
const text = (sel) => evaluate(`document.querySelector(${JSON.stringify(sel)})?.textContent ?? null`);
const attr = (sel, a) => evaluate(`document.querySelector(${JSON.stringify(sel)})?.getAttribute(${JSON.stringify(a)}) ?? null`);
/** A painting's file is its stem's (vite adds a hash: `s1_1-AbC123.webp`), and it loaded. */
const painted = async (sel, stem) => {
  const src = (await attr(sel, 'src')) ?? '';
  const loaded = await evaluate(`(() => { const i = document.querySelector(${JSON.stringify(sel)}); return !!i && i.complete && i.naturalWidth > 0; })()`);
  return new RegExp(`/${stem}(-[^/]*)?\\.webp$`).test(src) && loaded;
};
const clearModals = async () => {
  for (let i = 0; i < 20; i++) {
    if (await exists('[data-testid="scene"]')) await key('Escape');
    else if (await exists('[data-testid="story-next"]')) await click('[data-testid="story-next"]');
    else break;
    await sleep(400);
  }
};
const shotName = (id, i) => `${id}_${i + 1}`;

/** Reads a beat now on screen slide by slide against `want`, shooting each (`tag` in the
 * shot's name), and reads on past its end. */
const readBeat = async (id, want, tag) => {
  if (want.modal) {
    await waitFor(`!!document.querySelector('[data-testid="story-modal"][data-quest="${id}"]')`, `${id}'s modal`, 4000);
    const [stem, words] = want.slides[0];
    await sleep(500);
    check(await painted('[data-testid="modal-scene-panel"]', stem), `${id}: the modal shows ${stem}`);
    check((await text('[data-testid="story-modal"] .story-text')) === words, `${id}: its text word for word`);
    check((await text('[data-testid="story-modal"] h2')) === want.name, `${id}: titled "${want.name}"`);
    check(!(await exists('[data-testid="scene"]')), `${id}: a normal modal, not full screen`);
    if (tag) await shot(`${tag}${id}`);
    await sleep(600);
    await click('[data-testid="story-next"]');
    await sleep(400);
    return;
  }
  for (const [i, [stem, words]] of want.slides.entries()) {
    await waitFor(`document.querySelector('[data-testid="scene"]')?.dataset.scene === '${id}' && document.querySelectorAll('[data-testid="scene"] .scene-text').length > 0`, `${id} slide ${i + 1}`, 4000);
    await sleep(500);
    const band = await evaluate(`[...document.querySelectorAll('[data-testid="scene"] .scene-text')].map((p) => p.textContent).join('\\n\\n')`);
    check(band === words, `${id} slide ${i + 1}: its text word for word`);
    check(await painted('[data-testid="scene"] .scene-art', stem), `${id} slide ${i + 1}: painting ${stem}`);
    if (tag) await shot(`${tag}${shotName(id, i)}`);
    await sleep(600);
    await key('Enter');
  }
  await sleep(400);
  check(!(await exists('[data-testid="scene"]')) && !(await exists('[data-testid="story-modal"]')), `${id}: ends after its last slide, no objective modal`);
};

try {
  await load();
  await sleep(500);
  await clearModals();
  await cheats();
  const options = await evaluate(`[...document.querySelectorAll('#play-scene option')].map((o) => [o.value, o.textContent])`);
  check(
    JSON.stringify(options.slice(1)) === JSON.stringify(Object.entries(BEATS).map(([id, x]) => [id, x.name])),
    `Play scene lists the five beats (${options.slice(1).map((o) => o[1]).join(', ')})`,
  );
  await shot('cheats_play_scene');
  for (const [id, want] of Object.entries(BEATS)) {
    await setValue('#play-scene', id);
    await readBeat(id, want, '');
  }
  // Each shot once, from Cheats, at its first slide's moment: taken above with no tag; here
  // the full set of shots, from Story's Scenes (the replay path), after a reload.
  await load();
  await sleep(500);
  await clearModals();
  await panel('story');
  const lines = await evaluate(`[...document.querySelectorAll('[data-testid="scene-line"]')].map((l) => l.dataset.scene)`);
  check(JSON.stringify(lines) === JSON.stringify(Object.keys(BEATS)), `Story's Scenes lists every played beat after a reload (${lines.join(', ')})`);
  await evaluate(`document.querySelector('[data-testid="story-scenes"]').scrollIntoView()`);
  await sleep(400);
  await shot('story_scenes');
  for (const [id, want] of Object.entries(BEATS)) {
    await click(`[data-testid="scene-line"][data-scene="${id}"]`);
    await readBeat(id, want, 'replay_');
  }
} catch (e) {
  failures.push(String(e));
  console.log('FAIL', e);
} finally {
  if (b.errors?.length) console.log('page errors:', b.errors);
  await b.close();
}
console.log(failures.length ? `${failures.length} failed` : 'all ok');
process.exit(failures.length ? 1 : 0);
