// 596's check of the turning Earth, a part of ../check.mjs: read off the field's own pixels. The map
// moves (a band across the disc's middle, unrolled to degrees and matched against itself later) by
// what one turn in 7 minutes gives, at 1x and at 200x alike; its lit edge (the rim, all round) stays as it is; paused, nothing moves.
import { sleep } from '../page.mjs';
import { space } from '../states.mjs';

const TURN_S = 420;
const read = (page) =>
  page.evaluate(`(() => {
    const c = document.querySelector('.space-main canvas');
    const [W, H] = [c.width, c.height];
    // The field's framing with no fight (spacePlace.ts frameOf) and the globe's disc in its square.
    const R = Math.min(W / (2 * 720 * 1.08), H / (2 * 500 * 1.08)) * 340 * 0.88 * 0.968;
    const d = c.getContext('2d').getImageData(0, 0, W, H).data;
    const px = (x, y) => { const i = 4 * (Math.round(H / 2 + y) * W + Math.round(W / 2 + x)); return [d[i], d[i + 1], d[i + 2]]; };
    const band = [];
    for (let lon = -50; lon <= 50; lon += 0.5) {
      let s = 0;
      for (let y = -0.12; y <= 0.121; y += 0.02) { const [r, , b] = px(R * Math.sqrt(1 - y * y) * Math.sin(lon * Math.PI / 180), R * y); s += (r - b) / (r + b + 30); }
      band.push(s / 13);
    }
    const ring = [];
    for (let a = 0; a < 360; a += 3) { const [r, g, b] = px(R * 0.994 * Math.cos(a * Math.PI / 180), R * 0.994 * Math.sin(a * Math.PI / 180)); ring.push((r + g + b) / 3); }
    return { band, ring, turn: window.hhDebug.earth(), t: performance.now() };
  })()`);

/** The degrees b's band has moved east past a's: the shift where the two match best. */
const shift = (a, b) => {
  let best = [0, Infinity];
  for (let k = -10; k <= 40; k++) {
    let [s, n] = [0, 0];
    for (let i = 0; i < a.length; i++) if (b[i + k] !== undefined) [s, n] = [s + (a[i] - b[i + k]) ** 2, n + 1];
    if (s / n < best[1]) best = [k * 0.5, s / n];
  }
  return best[0];
};
/** The direction the ring's light comes from, in degrees (its first harmonic: the land passing under
 * the edge changes its brightness here and there, not this). A flat picture turned would turn it. */
const from = (ring) => {
  const s = (f) => ring.reduce((t, v, i) => t + v * f((i * 3 * Math.PI) / 180), 0);
  return (Math.atan2(s(Math.sin), s(Math.cos)) * 180) / Math.PI;
};

export async function earth(page, check) {
  await page.serve(space({ scouts: 0, ships: [] }));
  await sleep(1000);
  const p0 = await read(page);
  await sleep(2000);
  const p1 = await read(page);
  check('paused: the Earth stands still', p1.turn === p0.turn && shift(p0.band, p1.band) === 0, `${p1.turn - p0.turn} turns in 2 s`);
  for (const speed of [1, 200]) {
    await page.d.speed(speed);
    await sleep(300);
    const a = await read(page);
    await sleep(9000);
    const b = await read(page);
    await page.d.speed(0);
    const due = ((b.t - a.t) / 1000 / TURN_S) * 360;
    const moved = shift(a.band, b.band);
    check(`${speed}x: the continents move at one turn in ${TURN_S / 60} minutes`, Math.abs(moved - due) <= 1.5 && Math.abs((b.turn - a.turn) * 360 - due) < 0.6, `${moved} degrees in ${((b.t - a.t) / 1000).toFixed(1)} s, ${due.toFixed(1)} due`);
    const by = from(b.ring) - from(a.ring);
    check(`${speed}x: the lit edge stays put`, Math.abs(by) < 2, `its light from ${from(a.ring).toFixed(1)} degrees, moved ${by.toFixed(1)}`);
  }
}
