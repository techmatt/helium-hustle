// The Timeline view's data (243; spec: docs/ui/timeline.md): the engine's view shaped
// for drawing. Every figure is the engine's (`view.saga`, its chronicles); this file only
// turns calendar days into years and lays runs, gaps, pins and chart points out. Pure: no
// Preact, so the unit checks import it.

import type { Chronicle, EffectGroup, RecordsView, RunMark, TimelineEnd, TimelineRecord, View, When } from '../engine';
import { capitalize, num, otherFactions, percentLess, sharePercent } from '../format.ts';
import { panelText } from '../panelText.ts';

/** A run: a solid segment on the bar. */
export type RunSeg = {
  kind: 'run';
  id: string;
  /** The run's number in its timeline (from 1). */
  number: number;
  start: number;
  /** The current run's end is now. */
  end: number;
  /** Begun before the calendar (timeline 1's Act 1), and ended before it. */
  act1: boolean;
  endAct1: boolean;
  current: boolean;
  days: number;
  credits: number;
  he3: number;
  shipments: number;
  bestLaunch: number;
  /** Why it ended (a plain phrase); null while it plays. */
  ended: string | null;
};

/** A retirement gap: hatched, labeled with its years. */
export type GapSeg = {
  kind: 'gap';
  id: string;
  start: number;
  end: number;
  /** Its calendar years (null in Act 1: before the calendar). */
  years: number | null;
  act1: boolean;
  /** What held through it: Earth Tech and each axis's score at both ends. */
  held: { label: string; from: number; to: number }[];
};

export type Segment = RunSeg | GapSeg;

/** A milestone's kind, as the icons name them. */
export type PinKind = 'earth' | 'quest' | 'scout' | 'research' | 'project';

/** The kinds the milestone row always shows; the rest only with Details. */
export const MAIN_PINS: PinKind[] = ['earth', 'quest', 'scout'];
export const DETAIL_PINS: PinKind[] = ['research', 'project'];

const PIN_KINDS: Record<string, PinKind> = { earth_tech: 'earth', quest: 'quest', scouts: 'scout', research: 'research', project: 'project' };

export type Pin = { id: string; kind: PinKind; name: string; opened: string; effects: EffectGroup[]; year: number; act1: boolean };

/** One chart point. `ideology` is null inside a gap (no run plays). */
export type ChartPoint = { year: number; tech: number; fleet: number; credits: number; ideology: Record<string, number> | null };

/** The chart's series, one at a time. */
export type ChartMode = 'tech' | 'fleet' | 'ideology' | 'credits';

export const CHART_MODES: { id: ChartMode; name: string }[] = [
  { id: 'tech', get name() { return panelText('timeline.chart_tech'); } },
  { id: 'fleet', get name() { return panelText('timeline.chart_fleet'); } },
  { id: 'ideology', get name() { return panelText('timeline.chart_ideology'); } },
  { id: 'credits', get name() { return panelText('timeline.chart_credits'); } },
];

export type TimelineRow = {
  number: number;
  current: boolean;
  /** The first year it draws: Act 1's (timeline 1), else its first run's (598: 2120; 2100 in one
   * begun before that). */
  from: number;
  segments: Segment[];
  /** Timeline 1's Act 1 band (before the calendar), else null. */
  act1: { from: number; to: number } | null;
  pins: Pin[];
  points: ChartPoint[];
  /** A past timeline's end ("fell to wave 1, 2201"); null for the current one. */
  outcome: string | null;
  /** Credits earned over it, the credit record's own bonus included (the record counts them
   * without it: hh-core `TimelineEnd::credits_base`). */
  credits: number;
};

export type TimelineData = {
  /** The first year any timeline here draws (the past timelines' axis; the chart's starts at the
   * earliest it draws: 598). */
  start: number;
  /** The swarm's arrival: one year, the same in every timeline. */
  arrival: number;
  /** The axis's end: the arrival, or later while a timeline plays on through its waves. */
  end: number;
  now: number;
  /** Retirements so far this timeline (timeline 1 counts Act 1's). */
  retirements: number;
  /** The year a retirement now comes back online in; null: no retirement possible. */
  backOnline: number | null;
  current: TimelineRow;
  /** Past timelines, oldest first. */
  past: TimelineRow[];
  /** The past timeline Compare overlays: the most credits earned (as earned, so not always the
   * credits record's timeline, chosen on credits before the record's own bonus (550) times its wave bonus (324)). */
  best: TimelineRow | null;
  /** The ideology axes, in the engine's order. */
  axes: string[];
  /** What passes down, in plain words (empty before the first timeline's end). */
  passesDown: PassLine[];
};

// ---- the adapter ----

const n = (x: string | number | undefined) => Number(x ?? 0);

/** Why a run ended, in plain words. */
function endedText(why: string | null): string | null {
  if (why === null) return null;
  const t: Record<string, string> = {
    retired: panelText('timeline.ended_retired'),
    forced_retirement: panelText('timeline.ended_boredom'),
    act1_end: panelText('timeline.ended_act1'),
    fell: panelText('timeline.ended_fell'),
    won: panelText('timeline.ended_won'),
    super: panelText('timeline.ended_super'),
    victory: panelText('timeline.ended_victory'),
  };
  return t[why] ?? why;
}

/** A past timeline's outcome: "fell to wave 1, 2201". */
export function outcomeText(e: TimelineEnd): string {
  const wave = e.battles.length ? e.battles[e.battles.length - 1].wave : null;
  if (e.outcome === 'fell') return wave !== null ? panelText('timeline.fell_to_wave', { wave, year: e.year }) : panelText('timeline.fell', { year: e.year });
  if (e.outcome === 'won') return wave !== null ? panelText('timeline.won_at_wave', { wave, year: e.year }) : panelText('timeline.won', { year: e.year });
  if (e.outcome === 'super') return panelText('timeline.spent_vault', { year: e.year });
  if (e.outcome === 'victory') return panelText('timeline.victory', { year: e.year });
  return `${e.outcome}, ${e.year}`;
}

/** "×1.02" from a factor. */
const factor = (x: string) => `×${Number(x).toFixed(2)}`;
const whole = (x: number) => num(x);

/** A wave bonus, "×1.2" (324): at most two places, trailing zeros dropped. */
export const bonusText = (b: string) => `×${+Number(b).toFixed(2)}`;

/** "2 waves", "1 wave", "no waves". */
const wavesText = (w: number) => (w === 0 ? panelText('timeline.waves_none') : w === 1 ? panelText('timeline.waves_one') : panelText('timeline.waves', { waves: w }));

/** A record's wave bonus and what gives it (324): "×1.2 (2 waves)". */
export function waveBonusText(rec: TimelineRecord): string {
  return `${bonusText(rec.bonus)} (${wavesText(rec.waves)})`;
}

/** Where a record comes from, for the summary's rows: "Timeline 2, ×1.2 (2 waves)". */
export function recordSource(rec: TimelineRecord): string {
  return rec.timeline > 0 ? panelText('timeline.record_source', { number: rec.timeline, bonus: waveBonusText(rec) }) : panelText('timeline.record_none');
}

/** A record's source and bonus inside a sentence: "Timeline 3's 800K credits, boosted ×1.2 by
 * its 2 waves won" or "Timeline 1's 1M credits (×1: no waves won)". */
function sourced(rec: TimelineRecord, what: string): string {
  const boost = rec.waves > 0 ? panelText('timeline.record_boost', { bonus: bonusText(rec.bonus), waves: wavesText(rec.waves) }) : ` ${panelText('timeline.record_no_boost', { bonus: bonusText(rec.bonus) })}`;
  return panelText('timeline.record_sourced', { number: rec.timeline, what, boost });
}

/** One line of what passes down, and how its bonus grows or levels off (489, the engine's sentence). */
export type PassLine = { text: string; hint?: string };

/** The timeline records, in plain words (243, 324: "Your credits record is Timeline 3's 800K
 * credits, boosted ×1.2 by its 2 waves won: every new timeline gets ×N credits."); none
 * before the first end. */
export function passesDown(rec: RecordsView, ended: number, hints?: View['saga']['record_hints']): PassLine[] {
  if (ended === 0) return [];
  const out: PassLine[] = [];
  // One decimal when not whole (329): a step of 0.025 read "3% more".
  const rate = +(100 * n(rec.wave_step)).toFixed(1);
  if (rate > 0) out.push({ text: panelText('timeline.passes_waves', { share: rate }) });
  if (rec.credits.timeline > 0) out.push({ text: panelText('timeline.passes_credits', { record: sourced(rec.credits, panelText('timeline.record_credits', { amount: whole(n(rec.credits.value)) })), mult: factor(rec.credit_mult) }), hint: hints?.credits });
  for (const a of rec.axes) {
    const ax = capitalize(a.axis);
    if (a.rank > 0) out.push({ text: panelText('timeline.passes_axis', { axis: ax, record: sourced(a.invested, panelText('timeline.record_rank', { rank: a.rank })), others: otherFactions(rec.axes, a.axis), cut: percentLess(a.cross_factor) }), hint: hints?.axis });
  }
  if (rec.insight.timeline > 0) out.push({ text: panelText('timeline.passes_insight', { record: sourced(rec.insight, panelText('timeline.record_insight', { amount: whole(n(rec.insight.value)) })), share: +(100 * n(rec.insight_carry)).toFixed(1), insight: whole(n(rec.insight_start)) }), hint: rec.insight_carry_from.length ? panelText('timeline.insight_raised', { sources: rec.insight_carry_from.map((f) => `${f.label} ×${Number(f.value)}`).join(', ') }) : undefined });
  if (rec.earth_tech.timeline > 0) out.push({ text: panelText('timeline.passes_earth_tech', { record: sourced(rec.earth_tech, panelText('timeline.earth_tech_made', { amount: whole(n(rec.earth_tech.value)) })), share: sharePercent(rec.focus_base) }), hint: hints?.earth_tech });
  return out;
}

type Clock = { start: number; dpy: number; act1From: number; act1To: number };

/** A moment's year: a calendar day, or Act 1's day spread over its band. */
function yearOf(w: When, c: Chronicle, k: Clock): number {
  if (w.act1) return k.act1From + ((k.act1To - k.act1From) * w.day) / Math.max(1, c.act1_days ?? 1);
  return k.start + w.day / k.dpy;
}

/** One timeline's row from its chronicle. `live`: the current run's figures and the
 * chart's point now (the current timeline), else null. */
function rowOf(
  number: number,
  c: Chronicle,
  k: Clock,
  axes: string[],
  pinInfo: Record<string, { name: string; opened: string; effects: EffectGroup[] }>,
  live: { now: number; days: number; credits: number; he3: number; shipments: number; bestLaunch: number; point: ChartPoint | null } | null,
  outcome: string | null,
  credits: number,
): TimelineRow {
  const segs: Segment[] = [];
  const points: ChartPoint[] = c.samples.map((s) => ({
    year: k.start + s.day / k.dpy,
    tech: n(s.earth_tech),
    fleet: n(s.fleet),
    credits: n(s.credits),
    ideology: s.ideology ? Object.fromEntries(axes.map((a) => [a, n(s.ideology?.[a])])) : null,
  }));
  if (live?.point) points.push(live.point);
  const runs: RunMark[] = c.runs;
  runs.forEach((m, i) => {
    const current = m.end === null && live !== null;
    const start = yearOf(m.start, c, k);
    const end = m.end ? yearOf(m.end, c, k) : (live?.now ?? start);
    segs.push({
      kind: 'run',
      id: `t${number}r${i}`,
      number: m.run,
      start,
      end,
      act1: !!m.start.act1,
      endAct1: !!m.end?.act1,
      current,
      days: current && live ? live.days : m.days,
      credits: current && live ? live.credits : n(m.credits),
      he3: current && live ? live.he3 : n(m.he3),
      shipments: current && live ? live.shipments : m.shipments,
      bestLaunch: current && live ? live.bestLaunch : n(m.best_launch),
      ended: endedText(m.ended),
    });
    const next = runs[i + 1];
    if (m.end && next) {
      const gs = end;
      const ge = yearOf(next.start, c, k);
      const act1 = !!m.end.act1;
      // What held: the samples at its two ends (the run's last, the next run's first).
      const before = points.filter((p) => p.year <= gs + 1e-9 && p.ideology).pop();
      const after = points.find((p) => p.year >= ge - 1e-9 && p.ideology);
      const held: GapSeg['held'] = [];
      if (before && after) {
        held.push({ label: panelText('timeline.chart_tech'), from: before.tech, to: after.tech });
        for (const a of axes) held.push({ label: capitalize(a), from: before.ideology?.[a] ?? 0, to: after.ideology?.[a] ?? 0 });
      }
      segs.push({ kind: 'gap', id: `t${number}g${i}`, start: gs, end: ge, years: act1 ? null : Math.round((ge - gs) * 10) / 10, act1, held });
    }
  });
  const pins: Pin[] = c.pins.flatMap((p, i) => {
    const kind = PIN_KINDS[p.kind];
    if (!kind) return [];
    const info = pinInfo[`${p.kind}:${p.id}`] ?? { name: p.id, opened: '', effects: [] };
    return [{ id: `t${number}p${i}`, kind, name: info.name, opened: info.opened, effects: info.effects, year: yearOf(p.at, c, k), act1: !!p.at.act1 }];
  });
  return {
    number,
    current: live !== null,
    from: c.act1_days ? k.act1From : Math.floor(segs[0]?.start ?? k.act1To),
    segments: segs,
    act1: c.act1_days ? { from: k.act1From, to: k.act1To } : null,
    pins,
    points,
    outcome,
    credits,
  };
}

/** The view's data from the engine's view; null before the reveal (Act 1: no calendar). */
export function timelineFromView(v: View): TimelineData | null {
  const g = v.saga;
  const t = g.timeline;
  if (!t || g.year === null || g.arrival_year === null) return null;
  const dpy = g.days_per_year;
  const k: Clock = { start: g.start_year, dpy, act1From: g.start_year, act1To: g.act2_year };
  const axes = v.ideology.map((a) => a.axis);
  const now = g.start_year + t.day / dpy;
  const s = v.run_stats;
  const cn = g.chart_now;
  const point: ChartPoint | null = cn
    ? { year: now, tech: n(cn.earth_tech), fleet: n(cn.fleet), credits: n(cn.credits), ideology: Object.fromEntries(axes.map((a) => [a, n(cn.ideology?.[a])])) }
    : null;
  const live = {
    now,
    days: v.day,
    credits: n(s.credits_earned),
    he3: n(s.shipped?.he3),
    shipments: s.shipments,
    bestLaunch: n(s.best_launch),
    point,
  };
  const current = rowOf(t.number, t.chronicle, k, axes, g.pins, live, null, n(g.credits_earned));
  const past = g.history.map((e) => rowOf(e.number, e.chronicle, k, axes, g.pins, null, outcomeText(e), n(e.credits_earned)));
  const best = past.reduce<TimelineRow | null>((b, r) => (b === null || r.credits > b.credits ? r : b), null);
  const last = Math.max(now, ...[current, ...past].flatMap((r) => r.segments.map((s) => s.end)));
  return {
    start: Math.min(...[current, ...past].map((r) => r.from)),
    arrival: g.arrival_year,
    end: Math.max(g.arrival_year, Math.ceil(last)),
    now,
    retirements: v.career.retirements,
    backOnline: g.back_online_year,
    current,
    past,
    best,
    axes,
    passesDown: passesDown(g.records, g.ended, g.record_hints),
  };
}

// ---- pure helpers the view uses ----

/** Year to x across [x0, x1]. */
export function yearX(year: number, from: number, to: number, x0: number, x1: number): number {
  return x0 + ((year - from) / (to - from)) * (x1 - x0);
}

const untilText = (years: number) => (years === 1 ? panelText('timeline.until_one') : panelText('timeline.until', { years }));
const retirementsText = (count: number) => (count === 1 ? panelText('timeline.retirements_one') : panelText('timeline.retirements', { count }));

/** "2134 · 66 years until the swarm arrives · 3 retirements · retire now: back online
 * 2139"; with `preview` (Retire hovered), the figures as they would be after retiring now. */
export function headerParts(d: TimelineData, preview: boolean): string[] {
  const now = Math.floor(d.now);
  if (now >= d.arrival) return [`${now}`, panelText('timeline.swarm_arrived', { year: d.arrival }), retirementsText(d.retirements), panelText('timeline.no_retirement')];
  if (d.backOnline === null) return [`${now}`, untilText(d.arrival - now), retirementsText(d.retirements), panelText('timeline.no_retirement')];
  const back = d.backOnline;
  if (preview) return [`${now} → ${back}`, untilText(d.arrival - back), retirementsText(d.retirements + 1), panelText('timeline.back_online', { year: back })];
  return [`${now}`, untilText(d.arrival - now), retirementsText(d.retirements), panelText('timeline.retire_now', { year: back })];
}

/** Pins (or merged pins) as drawn: a cluster holds two or more. */
export type PinMark = { x: number; pins: Pin[] };

/** Merges crowded pins into clusters, left to right: a pin joins the group while it is
 * within `minGap` px of the group's last pin. A cluster draws at its pins' mean x,
 * `clusterW` px wide (a pin `minGap` wide), so marks that would still overlap merge too,
 * until none do. `x` maps a year to px. */
export function clusterPins(pins: Pin[], x: (year: number) => number, minGap: number, clusterW = minGap): PinMark[] {
  const sorted = [...pins].sort((a, b) => a.year - b.year || a.id.localeCompare(b.id));
  let groups: { xs: number[]; pins: Pin[] }[] = [];
  for (const p of sorted) {
    const px = x(p.year);
    const last = groups[groups.length - 1];
    if (last && px - last.xs[last.xs.length - 1] < minGap) {
      last.xs.push(px);
      last.pins.push(p);
    } else groups.push({ xs: [px], pins: [p] });
  }
  const mean = (g: { xs: number[] }) => g.xs.reduce((a, b) => a + b, 0) / g.xs.length;
  const half = (g: { pins: Pin[] }) => (g.pins.length > 1 ? clusterW : minGap) / 2;
  for (let merged = true; merged; ) {
    merged = false;
    const next: typeof groups = [];
    for (const g of groups) {
      const last = next[next.length - 1];
      if (last && mean(g) - mean(last) < half(g) + half(last)) {
        last.xs.push(...g.xs);
        last.pins.push(...g.pins);
        merged = true;
      } else next.push({ xs: [...g.xs], pins: [...g.pins] });
    }
    groups = next;
  }
  return groups.map((g) => ({ x: mean(g), pins: g.pins }));
}

/** The chart point nearest `year` (null with none). */
export function pointAt(points: ChartPoint[], year: number): ChartPoint | null {
  let best: ChartPoint | null = null;
  for (const p of points) if (best === null || Math.abs(p.year - year) < Math.abs(best.year - year)) best = p;
  return best;
}

/** A chart mode's value at a point: one line, or (ideology) one per axis. */
export function valuesOf(p: ChartPoint, mode: ChartMode, axes: string[]): (number | null)[] {
  if (mode === 'ideology') return axes.map((a) => (p.ideology ? (p.ideology[a] ?? 0) : null));
  return [mode === 'tech' ? p.tech : mode === 'fleet' ? p.fleet : p.credits];
}
