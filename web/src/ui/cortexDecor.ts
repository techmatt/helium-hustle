// The Cortex's frame and the decoration outside it (Cortex.tsx draws them; 229 moved them here):
// the brass bezel's ticks, the corona of filaments, the neuron field, all seeded so every load
// draws the same; and the polar helpers the drawing shares.

import { SECTOR_DEFS } from './cortexLayout';

const SECTORS = SECTOR_DEFS;

export const SPAN = 72;

// The frame (055): a brass dial bezel round the rim, carrying the sector names; a corona of
// filaments just outside it; sparse neurons beyond. Nothing decorative inside BEZEL_IN.
export const BEZEL_IN = 512;
export const BEZEL_OUT = 556;
export const CORONA_IN = 559;
export const CORONA_LEN: [number, number] = [10, 36];
export const CORONA_COUNT = 140;
/** Background neurons, their dendrites and traces stay outside this radius. */
export const DECO_MIN_R = 640;

export const rad = (deg: number) => (deg * Math.PI) / 180;
export const at = (r: number, deg: number): [number, number] => [r * Math.cos(rad(deg)), r * Math.sin(rad(deg))];
export const f1 = (x: number) => x.toFixed(1);
export const pt = ([x, y]: [number, number]) => `${f1(x)} ${f1(y)}`;

// ---- the frame and the decoration outside it, drawn once (055) ----
/** A small seeded generator, so the decoration is the same on every load and screenshot. */
function rng(seed: number): () => number {
  let s = seed >>> 0;
  return () => {
    s = (s + 0x6d2b79f5) >>> 0;
    let t = s;
    t = Math.imul(t ^ (t >>> 15), t | 1);
    t ^= t + Math.imul(t ^ (t >>> 7), t | 61);
    return ((t ^ (t >>> 14)) >>> 0) / 4294967296;
  };
}
const dot = ([x, y]: [number, number], r: number) => `M ${f1(x - r)} ${f1(y)} a ${r} ${r} 0 1 0 ${f1(2 * r)} 0 a ${r} ${r} 0 1 0 ${f1(-2 * r)} 0 `;
/** The bezel's tick marks: fine ones every 2 degrees on its outer edge, longer every 10, and a fine row on its inner edge. */
function bezelTicks(): { minor: string; major: string; inner: string } {
  let [minor, major, inner] = ['', '', ''];
  for (let k = 0; k < 360; k += 2) {
    if (k % 10 === 0) major += `M ${pt(at(BEZEL_OUT - 12, k))} L ${pt(at(BEZEL_OUT - 2, k))} `;
    else minor += `M ${pt(at(BEZEL_OUT - 7, k))} L ${pt(at(BEZEL_OUT - 2, k))} `;
    if (k % 4 === 0) inner += `M ${pt(at(BEZEL_IN + 2, k))} L ${pt(at(BEZEL_IN + 6, k))} `;
  }
  return { minor, major, inner };
}
/**
 * The corona: short dendrite-like filaments growing out of the bezel, each in the color of the
 * sector it leaves. Every step and twig heads within 80 degrees of its root's outward line, so
 * each point lies further out than CORONA_IN along that line: nothing reaches inside the bezel.
 */
function coronaPaths(): { sector: string; d: string; tips: string }[] {
  const r = rng(55);
  const out = SECTORS.map((s) => ({ sector: s.id, d: '', tips: '' }));
  for (let k = 0; k < CORONA_COUNT; k++) {
    const a = (360 * (k + r() * 0.8)) / CORONA_COUNT;
    const i = Math.floor((((a + 90 + SPAN / 2) % 360) + 360) % 360 / SPAN);
    const o = out[i];
    const len = CORONA_LEN[0] + r() * (CORONA_LEN[1] - CORONA_LEN[0]);
    let p = at(CORONA_IN, a);
    let dir = a + (r() - 0.5) * 20;
    o.d += `M ${pt(p)}`;
    for (let s = 0; s < 3; s++) {
      dir = Math.max(a - 40, Math.min(a + 40, dir + (r() - 0.5) * 30));
      p = [p[0] + (len / 3) * Math.cos(rad(dir)), p[1] + (len / 3) * Math.sin(rad(dir))];
      o.d += ` L ${pt(p)}`;
      if (s < 2 && r() < (s === 0 ? 0.3 : 0.6)) {
        const td = dir + (r() < 0.5 ? -1 : 1) * (25 + r() * 15);
        const tl = len * (s === 0 ? 0.45 : 0.32);
        const tp: [number, number] = [p[0] + tl * Math.cos(rad(td)), p[1] + tl * Math.sin(rad(td))];
        o.d += ` M ${pt(p)} L ${pt(tp)} M ${pt(p)}`;
      }
    }
    if (r() < 0.35) o.tips += dot(p, 1.6);
  }
  return out;
}
/**
 * The background: sparse neurons (a soma and a few branching dendrites) with synapse traces
 * between near neighbors, all outside DECO_MIN_R. Somas sit at least 70 further out and a
 * dendrite reaches at most 60, and a trace is kept only if every sampled point clears it.
 */
function neuralField(): { somas: string; dendrites: string; traces: string; boutons: string; pulses: string[] } {
  const r = rng(553);
  const somas: [number, number][] = [];
  for (let tries = 0; somas.length < 90 && tries < 6000; tries++) {
    const p: [number, number] = [(r() * 2 - 1) * 1700, (r() * 2 - 1) * 1000];
    if (Math.hypot(p[0], p[1]) < DECO_MIN_R + 70) continue;
    if (somas.some((q) => Math.hypot(q[0] - p[0], q[1] - p[1]) < 165)) continue;
    somas.push(p);
  }
  let [soma, dendrites, traces, boutons] = ['', '', '', ''];
  for (const p of somas) {
    soma += dot(p, 2.6 + r() * 2.4);
    const arms = 3 + Math.floor(r() * 3);
    for (let k = 0; k < arms; k++) {
      let dir = (360 * (k + r() * 0.7)) / arms;
      let q = p;
      dendrites += `M ${pt(q)}`;
      for (let s = 0; s < 3; s++) {
        dir += (r() - 0.5) * 50;
        q = [q[0] + 13 * Math.cos(rad(dir)), q[1] + 13 * Math.sin(rad(dir))];
        dendrites += ` L ${pt(q)}`;
        if (s === 1 && r() < 0.45) {
          const td = dir + (r() < 0.5 ? -1 : 1) * 40;
          dendrites += ` M ${pt(q)} L ${pt([q[0] + 9 * Math.cos(rad(td)), q[1] + 9 * Math.sin(rad(td))])} M ${pt(q)}`;
        }
      }
    }
  }
  const pulses: string[] = [];
  const seen = new Set<string>();
  somas.forEach((p, i) => {
    const near = somas
      .map((q, j) => ({ j, d: Math.hypot(q[0] - p[0], q[1] - p[1]) }))
      .filter((e) => e.j !== i && e.d < 330)
      .sort((x, y) => x.d - y.d)
      .slice(0, 2);
    for (const { j, d } of near) {
      const key = [i, j].sort((x, y) => x - y).join('-');
      if (seen.has(key)) continue;
      seen.add(key);
      const q = somas[j];
      const bend = (r() - 0.5) * 0.5 * d;
      const c: [number, number] = [(p[0] + q[0]) / 2 - ((q[1] - p[1]) / d) * bend, (p[1] + q[1]) / 2 + ((q[0] - p[0]) / d) * bend];
      const on = (t: number): [number, number] => [
        (1 - t) * (1 - t) * p[0] + 2 * t * (1 - t) * c[0] + t * t * q[0],
        (1 - t) * (1 - t) * p[1] + 2 * t * (1 - t) * c[1] + t * t * q[1],
      ];
      if (Array.from({ length: 21 }, (_, k) => on(k / 20)).some(([x, y]) => Math.hypot(x, y) < DECO_MIN_R)) continue;
      const path = `M ${pt(p)} Q ${pt(c)} ${pt(q)} `;
      traces += path;
      boutons += dot(on(0.9), 2);
      if (seen.size % 4 === 0) pulses.push(path);
    }
  });
  return { somas: soma, dendrites, traces, boutons, pulses };
}
export const TICKS = bezelTicks();
export const CORONA = coronaPaths();
export const FIELD = neuralField();
