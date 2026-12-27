// The Cortex (docs/rules/cortex.md): the talent tree as a takeover view, drawn as a radial
// tree on a plain ground in a brass dial bezel (neural decoration only outside it). Every
// rule (points, ranks, what opens, what a removal would strand, Axioms) comes from the
// engine's view (`View.cortex`) and every click is an engine action; this file holds only the
// drawing: each node's place, glyph and lines, by its content id (`cortexLayout.ts`). Talent
// effects come from content/cortex_effects.json through the view; an unnamed talent's view
// name is its effect text. The nodes and what the engine says of them are `cortexTree.ts`, the
// glyphs `cortexGlyphs.ts`, the hover text `CortexTip.tsx`, the Theorems `CortexTheorems.tsx`.
// It follows the app's theme: its
// colors are `--cx-*` tokens set per theme in CSS (`cortexCss.ts`), sector colors included; the
// frame's decoration is `cortexDecor.ts`.

import { Fragment } from 'preact';
import { useLayoutEffect, useRef, useState } from 'preact/hooks';
import type { CortexView } from '../engine';
import { held, mult } from '../format';
import { runKey } from '../freshKeys';
import { panelText } from '../panelText';
import { act, store, type Store } from '../store';
import { PanelLine } from './common';
import type { Takeover } from './Takeover';
import { CORE_R, RIM_R, SPAN, at, center } from './cortexLayout';
import { BY_ID, EDGES, GLOW, NODES, SECTORS, axGlow, color, countSteps, drafting, drawPick, drawRank, edgeLit, fullIn, joins, layout, live, nextSector, num, owned, partMid, plural, rank, refresh, sectorIndex, sectorOf, slice, stateOf, type Node, type Pending, type State, type Theorem } from './cortexTree';
import { GLYPHS } from './cortexGlyphs';
import { Tip } from './CortexTip';
import { Theorems } from './CortexTheorems';
import { CSS } from './cortexCss';
import { BEZEL_IN, BEZEL_OUT, CORONA, CORONA_IN, FIELD, TICKS, f1, pt } from './cortexDecor';
import { axiomHelp, tip } from './helpText';
import { TalentsLibrary } from './TalentsLibrary';
import { overlay, planEdit, planNumbers, planView, planner } from './cortexPlanner';
import { Diamond } from './icons';

// ---- the drawing, in SVG units around the core at (0, 0) ----
const VIEW = 612;
const NAME_R = 524;
/** The narrowest margin beside the wheel the hint line takes (px); narrower, it goes under. */
const FLASH_MIN_W = 160;

/** (408, Matt, Dec 19) What the next retirement changes, each part only when it applies:
 * "+1 talent, −1 talent, 1 part switched, 1 point back to spend". */
function retirementChanges(cx: CortexView): string {
  const parts: string[] = [];
  if (cx.talents_added > 0) parts.push(`+${cx.talents_added} ${plural(cx.talents_added, 'talent')}`);
  if (cx.talents_removed > 0) parts.push(`−${cx.talents_removed} ${plural(cx.talents_removed, 'talent')}`);
  if (cx.switches > 0) parts.push(`${cx.switches} ${plural(cx.switches, 'part')} switched`);
  const back = cx.points_back;
  if (back > 0) parts.push(panelText('cortex.points_back', { count: back, points: plural(back, 'point') }));
  if (back < 0) parts.push(`${-back} more ${plural(-back, 'point')} spent`);
  return parts.join(', ') || panelText('cortex.as_queued');
}

// ---- the takeover ----

export const cortexTakeover: Takeover = {
  id: 'cortex',
  label: 'Cortex',
  title: <>Cortex</>,
  intro: 'cortex.intro',
  // 415: free talent points, the view's currency.
  chip: (s) => {
    const cx = s.view.cortex;
    if (!cx) return null;
    return (
      <span data-testid="cortex-chip">
        <b>{cx.free}</b> free talent {cx.free === 1 ? 'point' : 'points'}
      </span>
    );
  },
  bleed: true,
  shown: (s) => !!s.view.cortex,
  render: (s) => <Cortex s={s} />,
};

type Hover = { id: string; part: number | null };
/** A talent joined to a hovered locked node, which would open it: at full rank, or still missing. */
type Need = 'have' | 'miss';

function Cortex({ s }: { s: Store }) {
  // 432: in planner mode the tree drawn is the plan, laid over the real view; `real` stays
  // the game's (Insight, the points earned, the Talents library).
  const real = s.view.cortex!;
  const plan = planner.on ? planView() : null;
  const cx = plan ? overlay(real, plan) : real;
  layout(real);
  refresh(cx);
  countSteps();
  live.planning = !!plan;
  // Sectors a hovered Theorem lights, and the node under the pointer: the view's own state,
  // so closing it mid-hover leaves nothing lit.
  const [lit, setLit] = useState<string[]>([]);
  const [hover, setHover] = useState<Hover | null>(null);
  // This run, in this timeline: a line said (flash) or a refusal shown in an earlier run is
  // moot once it ends (its "at your next retirement" has come).
  const thisRun = runKey(s.view);
  if (live.flash !== null && live.flashRun !== thisRun) live.flash = null;
  // 516: a drafted talent's notice goes as the draft commits.
  if (live.flash !== null && live.flashDraft && !s.view.cortex?.draft) live.flash = null;
  const [refusalAt, setRefusalAt] = useState<{ id: string; text: string; run: string } | null>(null);
  const refusal = refusalAt?.run === thisRun ? refusalAt : null;
  const setRefusal = (r: { id: string; text: string } | null) => setRefusalAt(r && { ...r, run: thisRun });
  const [, setTick] = useState(0);
  const treeRef = useRef<HTMLDivElement>(null);
  const tipRef = useRef<HTMLDivElement>(null);
  const pointer = useRef<[number, number] | null>(null);
  // Each opening starts on the hint: a line said at the last opening (a queued respec) may
  // be done or moot since (227).
  const opened = useRef(false);
  if (!opened.current) {
    opened.current = true;
    live.flash = null;
  }
  const redraw = () => setTick((x) => x + 1);
  // A plan has no point limit: every open talent takes a click.
  const tpFree = plan ? Infinity : cx.free;
  const nextCost = num(cx.next_cost);
  const axFree = cx.axioms_free;
  const say = (text: string, draft = false) => {
    live.flash = text;
    live.flashDraft = draft;
    live.flashRun = thisRun;
    redraw();
  };

  // What the next retirement does to a node now, read from the view the action left (224).
  const pendingAfter = (id: string) => store.view.cortex?.nodes.find((x) => x.id === id)?.pending ?? null;
  // 432: an edit of the plan: the engine's answer is drawn, or its refusal said. No action
  // is sent, so nothing in the game changes.
  const planDo = (edit: Parameters<typeof planEdit>[0], done: () => string) => {
    const no = planEdit(edit);
    setRefusal(null);
    say(no ?? done());
  };
  const numberOf = (id: string) => planNumbers(id).at(-1) ?? 0;
  const add = (n: Node, part: number | null) => {
    setRefusal(null);
    if (plan) {
      if (n.parts && part === null) return;
      if (n.parts && owned(n)) {
        if (live.picks[n.id] === part) return;
        return planDo({ type: 'add', node: n.id, part }, () => panelText('cortex.did_plan_switch', { name: n.parts![part!].name }));
      }
      const st = stateOf(n);
      if (st !== 'buyable' && st !== 'partial') return;
      const nm = n.parts ? n.parts[part!].name : n.name;
      return planDo({ type: 'add', node: n.id, part: n.parts ? part : null }, () => panelText('cortex.did_plan', { name: nm, number: numberOf(n.id) }));
    }
    // An owned split socket switches to a dim part in one click, free: it
    // stays owned whichever part is lit, so nothing beyond it is stranded.
    if (n.parts && part !== null && owned(n)) {
      if (live.picks[n.id] === part) return;
      const from = n.parts[live.picks[n.id]].name;
      if (act({ type: 'cortex_add', node: n.id, part }))
        say(
          drafting()
            ? `Drafted ${n.parts[part].name}: ${
                pendingAfter(n.id) === 'switching'
                  ? panelText('cortex.did_switch_later')
                  : pendingAfter(n.id) === 'adding'
                    ? panelText('cortex.did_draft')
                    : 'nothing changes'
              }`
            : pendingAfter(n.id) === 'switching' ? panelText('cortex.did_switching', { from, name: n.parts[part].name }) : `Switched to ${n.parts[part].name}`,
          drafting() && pendingAfter(n.id) !== 'switching',
        );
      return;
    }
    const st = stateOf(n);
    if (!(st === 'buyable' || (st === 'partial' && tpFree >= 1))) return;
    if (n.parts && part === null) return;
    const wasRemoving = live.pending[n.id] === 'removing';
    if (!act({ type: 'cortex_add', node: n.id, part: n.parts ? part : null })) return;
    const nm = n.parts ? n.parts[part!].name : n.name;
    const r = rank(n.id) + 1;
    const after = pendingAfter(n.id);
    if (wasRemoving) {
      // Re-adding a rank of a talent being removed: a rank may still go, or a split re-added
      // on another part switches at the retirement.
      if (after === 'removing') return say(panelText('cortex.did_keep_rank', { name: n.name }));
      if (after === 'switching' && n.parts) {
        const v = store.view.cortex?.nodes.find((x) => x.id === n.id);
        const from = v?.active_pick != null ? n.parts[v.active_pick].name : '?';
        const to = v?.pick != null ? n.parts[v.pick].name : nm;
        return say(panelText('cortex.did_keep_switch', { name: n.name, from, to }));
      }
      return say(panelText('cortex.did_keep', { name: nm }));
    }
    const waits = store.view.cortex?.waits;
    if (drafting()) {
      const now = store.view.cortex?.nodes.find((x) => x.id === n.id)?.on_resume;
      return say(now ? panelText('cortex.did_drafted_now', { name: nm }) : panelText('cortex.did_drafted', { name: nm, when: waits ? panelText('cortex.when_retirement') : panelText('cortex.when_point') }), true);
    }
    if (after === 'adding') return say(panelText('cortex.did_queued', { name: nm, when: waits ? 'starts at' : panelText('cortex.waits_point') }));
    say(n.kind === 'end' && r >= n.ranks ? `+1 Axiom from ${sectorOf(n.sector).name}` : n.parts ? `Took ${nm}` : `Bought ${nm}${n.ranks > 1 ? ` (${r}/${n.ranks})` : ''}`);
  };
  const remove = (n: Node) => {
    if (!owned(n)) return;
    const block = live.blocks[n.id];
    if (block) {
      setRefusal({ id: n.id, text: block });
      return say(block);
    }
    setRefusal(null);
    const nm = n.parts ? n.parts[live.picks[n.id]].name : n.name;
    if (plan) return planDo({ type: 'remove', node: n.id }, () => panelText('cortex.did_plan_remove', { name: nm }));
    const freeBefore = store.view.cortex?.free ?? 0;
    if (!act({ type: 'cortex_remove', node: n.id })) return;
    if (drafting() && pendingAfter(n.id) !== 'removing') {
      // A loaded setup still filling takes its next talent with the point (458).
      const free = store.view.cortex?.free ?? 0;
      return say(free > freeBefore ? panelText('cortex.did_back', { name: nm }) : panelText('cortex.did_back_next', { name: nm }));
    }
    // The part that works till then is the active one, whatever a switch had queued (458).
    const was = live.activePicks[n.id];
    const works = n.parts && was !== undefined ? n.parts[was].name : nm;
    say(pendingAfter(n.id) === 'removing' ? panelText('cortex.did_removing', { name: works }) : panelText('cortex.did_back_queued', { name: nm }));
  };
  const learn = (t: Theorem) => {
    if (!live.canLearn.has(t.id)) return;
    if (plan) return planDo({ type: 'learn', theorem: t.id }, () => panelText('cortex.did_plan', { name: t.name, number: numberOf(t.id) }));
    if (!act({ type: 'cortex_learn', theorem: t.id })) return;
    const now = store.view.cortex?.theorems.find((x) => x.id === t.id)?.active;
    if (drafting()) return say(panelText('cortex.did_draft_theorem', { name: t.name }), true);
    say(now ? `Learned ${t.name}` : store.view.cortex?.waits ? panelText('cortex.did_learning', { name: t.name }) : panelText('cortex.did_queue_theorem', { name: t.name }));
  };
  // 432: a planned Theorem is taken out by a right-click, so it can be placed again later in
  // the order. 461: so is one learned but not working yet (learned while paused), as a talent
  // in the draft; one that works takes a respec.
  const unlearn = (t: Theorem) => {
    if (!live.canUnlearn.has(t.id)) return;
    if (plan) return planDo({ type: 'unlearn', theorem: t.id }, () => panelText('cortex.did_plan_remove_theorem', { name: t.name }));
    if (act({ type: 'cortex_unlearn', theorem: t.id })) say(panelText('cortex.did_back_theorem', { name: t.name }));
  };
  const respec = () => {
    if (plan) return planDo({ type: 'clear' }, () => panelText('cortex.did_clear'));
    if (!act({ type: 'cortex_respec' })) return;
    // Nothing working to take back: the queued ones are gone at once (458).
    say(store.view.cortex?.pending ? panelText('cortex.did_respec_queued') : panelText('cortex.did_respec'));
  };
  const setPlanning = (on: boolean) => {
    planner.on = on;
    setRefusal(null);
    setHover(null);
    // Each mode starts on its own hint.
    live.flash = null;
    redraw();
  };
  const enter = (id: string, part: number | null) => {
    if (refusal && refusal.id !== id) setRefusal(null);
    setHover({ id, part });
  };
  const leave = () => {
    setHover(null);
    setRefusal(null);
  };
  // The tooltip follows the pointer without re-rendering the tree; after a render (a new
  // node, or longer text) it is placed again, now that its size is known. It takes the place
  // nearest the pointer, outward (away from the core) first, that fits and covers neither the
  // pointer nor any of a hovered locked node's outlined neighbors: beside the pointer, or
  // just past the outlined nodes when they crowd it.
  const place = () => {
    const tree = treeRef.current;
    const box = tipRef.current;
    if (!tree || !box || !pointer.current) return;
    const b = tree.getBoundingClientRect();
    const core = tree.querySelector('[data-testid="cortex-core"]')!.getBoundingClientRect();
    const [mx, my] = [pointer.current[0] - b.left, pointer.current[1] - b.top];
    const [cx, cy] = [core.left + core.width / 2 - b.left, core.top + core.height / 2 - b.top];
    const [w, h] = [box.offsetWidth, box.offsetHeight];
    const keep = [...tree.querySelectorAll('.cx-prereq')].map((el) => {
      const r = el.getBoundingClientRect();
      return { l: r.left - b.left, r: r.right - b.left, t: r.top - b.top, b: r.bottom - b.top };
    });
    keep.push({ l: mx - 12, r: mx + 12, t: my - 12, b: my + 12 });
    const xs = [mx + 18, mx - 18 - w, Math.max(...keep.map((k) => k.r)) + 8, Math.min(...keep.map((k) => k.l)) - 8 - w];
    const ys = [my + 14, my - 14 - h, Math.max(...keep.map((k) => k.b)) + 8, Math.min(...keep.map((k) => k.t)) - 8 - h];
    const fits = ([x, y]: number[]) => x >= 4 && y >= 4 && x + w <= b.width - 4 && y + h <= b.height - 4;
    const clear = ([x, y]: number[]) => keep.every((k) => k.r <= x || k.l >= x + w || k.b <= y || k.t >= y + h);
    // Distance from the pointer to the tooltip's nearest point, plus a step for each inward side.
    const score = ([x, y]: number[]) =>
      Math.hypot(Math.max(x - mx, 0, mx - x - w), Math.max(y - my, 0, my - y - h)) +
      ((x + w / 2 > mx) !== (mx >= cx) ? 30 : 0) +
      ((y + h / 2 > my) !== (my >= cy) ? 30 : 0);
    const all = xs.flatMap((x) => ys.map((y) => [x, y])).sort((p, q) => score(p) - score(q));
    const [x, y] = all.find((c) => fits(c) && clear(c)) ?? all.find(fits) ?? [mx + 18, my + 14];
    box.style.transform = `translate(${Math.round(Math.max(4, Math.min(x, b.width - w - 4)))}px, ${Math.round(Math.max(4, Math.min(y, b.height - h - 4)))}px)`;
  };
  const onMove = (e: MouseEvent) => {
    pointer.current = [e.clientX, e.clientY];
    place();
  };
  useLayoutEffect(place);
  // The wheel scales to fit its box; `--cx-scale` (screen px per wheel unit) keeps the
  // vignette's clear middle just outside the corona at any window size.
  useLayoutEffect(() => {
    const tree = treeRef.current;
    if (!tree) return;
    const main = tree.parentElement!;
    const fit = () => {
      const scale = Math.min(tree.clientWidth, tree.clientHeight) / (2 * VIEW);
      main.style.setProperty('--cx-scale', String(scale));
      // The hint line sits beside the wheel, never over its rim (329: it covered RHETORIC at
      // 1280): in the margin left of the corona's inner edge (clear of the rim and the
      // sector names, though it may sit over the outer rays) when that is wide enough, else under the wheel.
      const side = tree.clientWidth / 2 - scale * CORONA_IN - 24;
      tree.dataset.flash = side >= FLASH_MIN_W ? 'side' : 'below';
      tree.style.setProperty('--cx-flash-w', `${Math.floor(side)}px`);
    };
    fit();
    const ro = new ResizeObserver(fit);
    ro.observe(tree);
    return () => ro.disconnect();
  }, []);
  /** Keyboard focus: the tooltip goes by the node, not the last pointer place. */
  const focusAt = (el: Element) => {
    const r = el.getBoundingClientRect();
    pointer.current = [r.right, r.top + r.height / 2];
  };
  const hn = hover ? BY_ID.get(hover.id)! : null;
  // A hovered locked node shows why: each talent that would open it outlined, `have` at full
  // rank, `miss` not.
  const needLock = hn && stateOf(hn) === 'locked' ? hn : null;
  const need: Record<string, Need> = {};
  for (const p of needLock?.near ?? []) need[p] = fullIn(p) ? 'have' : 'miss';
  const freeSectors = cx.sectors.filter((x) => x.axioms_free > 0);
  // The core's Axiom marks: a diamond a branch, then the count free, centered together.
  const AX_STEP = 11;
  const axW = AX_STEP * (SECTORS.length - 1) + 8 + 5 + 7.2 * String(axFree).length;
  return (
    <div class="cx-root" data-testid="cortex" data-planner={plan ? '1' : '0'}>
      <style>{CSS}</style>
      <div class="cx-bar">
        <span {...tip(panelText('cortex.insight'))}>
          Insight <b id="cortex-insight">{held(cx.insight)}</b> <span class="cx-dim">{mult(cx.yield_mult)} yield</span>
        </span>
        <span
          {...tip(
            [
              cx.bonus_points > 0 && panelText('cortex.points_permanent', { permanent: cx.bonus_points, points: cx.points }),
              // 513: the Earth Tech rows held now, named.
              cx.earth_tech_points.length > 0 &&
                panelText('cortex.points_earth_tech', {
                  count: cx.earth_tech_points.reduce((n, x) => n + x.points, 0),
                  points: cx.points,
                  rows: cx.earth_tech_points.map((x) => x.name).join(', '),
                }),
            ]
              .filter(Boolean)
              .join('\n') || undefined,
          )}
        >
          Talent points <b id="cortex-tp">{real.free}</b> <span class="cx-dim">free of {cx.points}</span>
        </span>
        {/* Nothing left to take: no "Plan: 0 to take" chip (292). */}
        {cx.auto && cx.auto.waiting > 0 && (
          <span
            class="cx-queued"
            data-testid="cortex-plan"
            {...tip(panelText('cortex.plan_loaded'))}
          >
            Plan: <b>{cx.auto.waiting}</b> <span class="cx-dim">to take</span>
            {cx.auto.next ? (
              <>
                <span class="cx-dim">, next</span> {cx.auto.next}
              </>
            ) : null}
          </span>
        )}
        {cx.draft && cx.draft_changes > 0 && (
          <span
            class="cx-queued cx-draft-chip"
            data-testid="cortex-draft"
            {...tip(
              panelText('cortex.draft'),
            )}
          >
            Draft: <b>{cx.draft_changes}</b> {cx.draft_changes === 1 ? 'change' : 'changes'}<span class="cx-dim"><PanelLine id="cortex.draft_applied" /></span>
          </span>
        )}
        {cx.pending && (
          <span
            class="cx-queued"
            data-testid="cortex-queued"
            {...tip(
              panelText('cortex.removals', { when: cx.waits ? panelText('cortex.additions_respec') : panelText('cortex.additions') }),
            )}
          >
            <span class="cx-dim">Active now:</span> <b>{cx.active_talents}</b> {plural(cx.active_talents, 'talent')}{' '}
            <span class="cx-dim"><PanelLine id="cortex.at_next_retirement" /></span> {retirementChanges(cx)}
          </span>
        )}
        <span {...tip(panelText('cortex.next_point'))}>
          Next <b id="cortex-next">{held(cx.to_next)}</b>{' '}
          <span class="cx-track">
            <span class="cx-fill" style={{ width: `${nextCost > 0 ? (100 * num(cx.next_progress)) / nextCost : 0}%` }} />
          </span>
        </span>
        <span class="cx-actions">
          {/* 432 (Matt, Dec 20): planner mode, up by Respec. */}
          <label
            class="cx-planner"
            {...tip(panelText('cortex.planner'))}
          >
            <input type="checkbox" id="cortex-planner" data-testid="cortex-planner" checked={!!plan} onChange={(e) => setPlanning((e.target as HTMLInputElement).checked)} /> Planner mode
          </label>
          <button
            type="button"
            id="cortex-respec"
            class="cx-btn cx-danger"
            {...tip(plan ? panelText('cortex.planner_clear') : undefined)}
            onClick={respec}
          >
            {plan ? 'Clear plan' : 'Respec'}
          </button>
        </span>
      </div>
      <div class="cx-main">
        <div class="cx-tree" ref={treeRef} onMouseMove={onMove} onContextMenu={(e) => e.preventDefault()}>
          {/* Decoration outside the bezel only: neurons and synapse traces, fading toward the edges.
              Same viewBox as the wheel, so the two line up; it overflows the square into the box's margins. */}
          <svg class="cx-field" viewBox={`${-VIEW} ${-VIEW} ${2 * VIEW} ${2 * VIEW}`} aria-hidden="true" data-deco="field">
            <path class="cx-field-trace" d={FIELD.traces} />
            {FIELD.pulses.map((d, k) => (
              <path key={k} class="cx-field-pulse" d={d} style={{ animationDelay: `${-1.7 * k}s` }} />
            ))}
            <path class="cx-field-dendrite" d={FIELD.dendrites} />
            <path class="cx-field-soma" d={FIELD.somas} />
            <path class="cx-field-bouton" d={FIELD.boutons} />
          </svg>
          <svg class="cx-svg" viewBox={`${-VIEW} ${-VIEW} ${2 * VIEW} ${2 * VIEW}`} role="group" aria-label={panelText('cortex.tree')}>
            <defs>
              <radialGradient id="cx-bezel-fill" gradientUnits="userSpaceOnUse" cx="0" cy="0" r={BEZEL_OUT}>
                <stop offset={BEZEL_IN / BEZEL_OUT} style={{ stopColor: 'var(--cx-bezel-edge)' }} />
                <stop offset={(BEZEL_IN + 8) / BEZEL_OUT} style={{ stopColor: 'var(--cx-bezel-mid)' }} />
                <stop offset={(BEZEL_OUT - 14) / BEZEL_OUT} style={{ stopColor: 'var(--cx-bezel-mid)' }} />
                <stop offset="1" style={{ stopColor: 'var(--cx-bezel-edge)' }} />
              </radialGradient>
              <radialGradient id="cx-core-fill">
                <stop offset="0%" stop-color="#fff3d6" />
                <stop offset="35%" stop-color="#ffc861" />
                <stop offset="75%" stop-color="#b36a00" />
                <stop offset="100%" stop-color="#3a2200" />
              </radialGradient>
              <radialGradient id="cx-core-halo">
                <stop offset="45%" stop-color="#f5a524" stop-opacity="0.5" />
                <stop offset="100%" stop-color="#f5a524" stop-opacity="0" />
              </radialGradient>
              {SECTORS.map((s) => (
                <Fragment key={s.id}>
                  <radialGradient id={`cx-glow-${s.id}`}>
                    <stop offset="40%" style={{ stopColor: color(s.id), stopOpacity: 'var(--cx-glow-a)' }} />
                    <stop offset="100%" style={{ stopColor: color(s.id) }} stop-opacity="0" />
                  </radialGradient>
                  <radialGradient key={`f-${s.id}`} id={`cx-fill-${s.id}`} cx="40%" cy="35%">
                    <stop offset="0%" style={{ stopColor: `color-mix(in srgb, ${color(s.id)} var(--cx-hi-mix), #ffffff)` }} />
                    <stop offset="45%" style={{ stopColor: color(s.id) }} />
                    <stop offset="100%" style={{ stopColor: color(s.id), stopOpacity: 'var(--cx-fill-edge-a)' }} />
                  </radialGradient>
                </Fragment>
              ))}
            </defs>
            {/* Sector floors and the rim that a hovered Theorem lights. No boundary line: inside the
                bezel every drawn line joins two talents (the floors' tints tell the sectors apart). */}
            {SECTORS.map((s, i) => {
              const [a0, a1] = [center(i) - SPAN / 2, center(i) + SPAN / 2];
              const on = lit.includes(s.id);
              return (
                <g key={s.id} class={`cx-sector${on ? ' cx-lit' : ''}`} data-sector={s.id} data-lit={on ? '1' : '0'} style={{ color: color(s.id) }}>
                  <path class="cx-floor" d={`M ${pt(at(CORE_R + 8, a0))} L ${pt(at(RIM_R, a0))} A ${RIM_R} ${RIM_R} 0 0 1 ${pt(at(RIM_R, a1))} L ${pt(at(CORE_R + 8, a1))} A ${CORE_R + 8} ${CORE_R + 8} 0 0 0 ${pt(at(CORE_R + 8, a0))} Z`} />
                  <path class="cx-rim-glow" d={`M ${pt(at(RIM_R, a0 + 1.2))} A ${RIM_R} ${RIM_R} 0 0 1 ${pt(at(RIM_R, a1 - 1.2))}`} />
                  <path class="cx-rim" d={`M ${pt(at(RIM_R, a0 + 1.2))} A ${RIM_R} ${RIM_R} 0 0 1 ${pt(at(RIM_R, a1 - 1.2))}`} />
                </g>
              );
            })}
            {/* The dial bezel: a brass ring hugging the rim, fine ticks on its edges, a stud on each
                sector boundary; the sector names are engraved on it. */}
            <g class="cx-bezel-ring" data-deco="bezel" aria-hidden="true">
              <circle class="cx-bz-band" r={(BEZEL_IN + BEZEL_OUT) / 2} style={{ strokeWidth: BEZEL_OUT - BEZEL_IN }} />
              <circle class="cx-bz-edge" r={BEZEL_IN} />
              <circle class="cx-bz-edge" r={BEZEL_OUT} />
              <circle class="cx-bz-fine" r={BEZEL_OUT - 13.5} />
              <path class="cx-bz-tick" d={TICKS.minor} />
              <path class="cx-bz-tick cx-bz-major" d={TICKS.major} />
              <path class="cx-bz-tick" d={TICKS.inner} />
              {SECTORS.map((s, i) => {
                const [x, y] = at((BEZEL_IN + BEZEL_OUT) / 2 - 2, center(i) - SPAN / 2);
                return <path key={s.id} class="cx-bz-stud" d={`M ${f1(x)} ${f1(y - 6)} L ${f1(x + 6)} ${f1(y)} L ${f1(x)} ${f1(y + 6)} L ${f1(x - 6)} ${f1(y)} Z`} />;
              })}
            </g>
            {/* The corona: faint filaments growing out of the bezel, in their sector's color. */}
            <g class="cx-corona" data-deco="corona" aria-hidden="true">
              {CORONA.map((c) => (
                <g key={c.sector} class={`cx-corona-sector${lit.includes(c.sector) ? ' cx-lit' : ''}`} style={{ color: color(c.sector) }}>
                  <path class="cx-corona-fil" d={c.d} />
                  <path class="cx-corona-tip" d={c.tips} />
                </g>
              ))}
            </g>
            {/* Sector names along the outer rim; the lower ones run the other way to read upright. */}
            {SECTORS.map((s, i) => {
              const [a0, a1] = [center(i) - SPAN / 2 + 3, center(i) + SPAN / 2 - 3];
              const c = ((center(i) % 360) + 360) % 360;
              const flip = c > 0 && c < 180;
              const r = flip ? NAME_R + 15 : NAME_R;
              const d = flip ? `M ${pt(at(r, a1))} A ${r} ${r} 0 0 0 ${pt(at(r, a0))}` : `M ${pt(at(r, a0))} A ${r} ${r} 0 0 1 ${pt(at(r, a1))}`;
              return (
                <g key={s.id}>
                  <path id={`cx-name-path-${s.id}`} d={d} fill="none" />
                  <text class="cx-sector-name" style={{ fill: color(s.id) }} data-sector-name={s.id}>
                    <textPath href={`#cx-name-path-${s.id}`} startOffset="50%">
                      {s.name.toUpperCase()}
                    </textPath>
                  </text>
                </g>
              );
            })}
            {/* Links, one a pair of talents: dim traces, or glowing outward from the core once bought. */}
            {EDGES.map((e) => {
              const lit = edgeLit(e);
              const on = lit !== null;
              const d = lit ?? e.d;
              return (
                <g
                  key={e.key}
                  class={`cx-edge${on ? ' cx-on' : ''}${e.feed ? ' cx-feed' : ''}`}
                  style={{ color: e.color }}
                  data-edge={e.key}
                  data-from={e.from?.id ?? 'core'}
                  data-to={e.to.id}
                >
                  {on && <path class="cx-e-glow" d={d} />}
                  <path class="cx-e-line" d={e.d} />
                  {on && <path class="cx-e-pulse" d={d} />}
                </g>
              );
            })}
            {/* A hovered locked node's ways in: the lines from the talents joined to it, cased so they read
                apart from any trace, solid from one at full rank, dotted from one still missing. */}
            {needLock &&
              EDGES.filter((e) => needLock.near.some((p) => joins(e, needLock, p))).map((e) => {
                const p = e.to === needLock ? e.from!.id : e.to.id;
                const d = e.to === needLock ? e.d : e.back;
                return (
                  <g key={`need-${e.key}`} class={`cx-need-line cx-need-${need[p]}`} data-need-edge={e.key} data-need={need[p]}>
                    <path class="cx-e-case" d={d} />
                    <path class="cx-e-need" d={d} />
                  </g>
                );
              })}
            {/* The core: free points. */}
            <g class="cx-core" data-testid="cortex-core">
              <circle class="cx-core-halo" r={CORE_R + 34} />
              <circle class="cx-core-ring" r={CORE_R + 4} />
              <circle class="cx-core-orb" r={CORE_R - 6} />
              {/* 432: a plan has no point limit: "∞", and under it the points the plan uses. */}
              <text class={`cx-core-num${plan ? ' cx-core-inf' : ''}`} y={plan ? 12 : 10} id="cortex-core-tp">
                {plan ? '∞' : tpFree}
              </text>
              <text class={`cx-core-sub${plan ? ' cx-core-sub-plan' : ''}`} y="30" id="cortex-core-sub">
                {plan ? `${plan.points} ${plan.points === 1 ? 'POINT' : 'POINTS'} USED` : tpFree === 1 ? 'FREE POINT' : 'FREE POINTS'}
              </text>
              {/* 434: "◆◆◆◆◆ N": a diamond a branch in its color, glowing while that branch
                  has an Axiom free, then the count free (mono, each character 7.2 px). Drawn:
                  Plex lacks ◆, and the browser's font search for it is slow. */}
              {SECTORS.map((sd, k) => (
                <path
                  key={sd.id}
                  class={`cx-core-ax-mark${axGlow(sd.id) ? GLOW : ''}`}
                  data-axiom-branch={sd.id}
                  data-lit={axGlow(sd.id) ? '1' : '0'}
                  style={{ color: color(sd.id) }}
                  d={`M${f1(-axW / 2 + 4 + AX_STEP * k)} -38.2l4 4-4 4-4-4z`}
                  aria-hidden="true"
                />
              ))}
              <text class="cx-core-ax" x={f1(axW / 2 - 3.6 * String(axFree).length)} y="-30">
                {axFree}
              </text>
            </g>
            {NODES.map((n) => (
              <Socket
                key={n.id}
                n={n}
                st={stateOf(n)}
                hover={hover?.id === n.id ? hover.part : undefined}
                refused={refusal?.id === n.id}
                need={need[n.id]}
                onAdd={(part) => add(n, part)}
                onRemove={() => remove(n)}
                onEnter={(part) => enter(n.id, part)}
                onFocusAt={focusAt}
                onLeave={leave}
              />
            ))}
          </svg>
          <div class={`cx-tip${hn ? '' : ' cx-hidden'}`} ref={tipRef} data-testid="cortex-tip" role="tooltip">
            {hn && <Tip n={hn} part={hover!.part} st={stateOf(hn)} tpFree={tpFree} refusal={refusal?.id === hn.id ? refusal.text : null} />}
          </div>
          <p class="cx-flash" id="cortex-flash">
            {live.flash ?? panelText(plan ? 'cortex.help_planner' : 'cortex.help')}
          </p>
        </div>
        <aside class="cx-side">
          <TalentsLibrary
            cx={real}
            nameMax={s.view.loadout_name_max}
            say={say}
            plan={
              plan && {
                setup: planner.setup,
                // Load in planner mode: the saved setup into the plan, to edit; no action.
                // `size`: the setup's entries as the engine counts them; fewer in the plan
                // means the plan's tree could not take some (432: Earth Tech's Axioms).
                load: (name, setup, size) =>
                  planDo({ type: 'load', setup }, () => {
                    const left = size - (planner.view?.talents ?? size);
                    return panelText('cortex.did_load', { name, left_out: left > 0 ? panelText('cortex.did_load_left_out', { count: left }) : '' });
                  }),
              }
            }
          />
          {/* Available Axioms (Matt, Dec 19; 408): only while one is free, each branch with a
              free Axiom as "◆ Logic ×2" in its color, with its 404 hover. */}
          {freeSectors.length > 0 && (
            <div class="cx-axioms" data-testid="cortex-axioms">
              <h3 class="cx-axioms-title">Available Axioms</h3>
              <div class="cx-axioms-list">
                {freeSectors.map((x) => (
                  <span key={x.id} class="cx-ax" data-axiom-branch={x.id} style={{ color: color(x.id) }} {...axiomHelp(x.id)}>
                    {/* 434: listed means free, so its mark glows. */}
                    <span class={`cx-ax-mark${GLOW}`} data-lit="1">
                      <Diamond />
                    </span>{' '}
                    {x.name} <b>×{x.axioms_free}</b>
                  </span>
                ))}
                {cx.axioms_earth_tech > 0 && (
                  <span class="cx-dim" data-testid="cortex-axioms-earth-tech" {...tip(panelText('cortex.axioms_earth_tech_help'))}><PanelLine id="cortex.axioms_earth_tech" vars={{ count: cx.axioms_earth_tech }} /></span>
                )}
              </div>
            </div>
          )}
          <Theorems cx={cx} plan={!!plan} setLit={setLit} learn={learn} unlearn={unlearn} />
        </aside>
      </div>
    </div>
  );
}

const glyph = (key: string, size: number, x = 0, y = 0) => (
  <g class="cx-glyph" transform={`translate(${f1(x - size / 2)} ${f1(y - size / 2)}) scale(${(size / 24).toFixed(3)})`} dangerouslySetInnerHTML={{ __html: GLYPHS[key] ?? '' }} />
);

/** One node: a round socket with a glyph, rank pips on the rim; a split socket's parts as slices. */
function Socket({
  n,
  st,
  hover,
  refused,
  need,
  onAdd,
  onRemove,
  onEnter,
  onFocusAt,
  onLeave,
}: {
  n: Node;
  st: State;
  hover: number | null | undefined;
  refused: boolean;
  /** Set when it would open the hovered locked node. */
  need: Need | undefined;
  onAdd: (part: number | null) => void;
  onRemove: () => void;
  onEnter: (part: number | null) => void;
  onFocusAt: (el: Element) => void;
  onLeave: () => void;
}) {
  const c = color(n.sector);
  const r = n.size;
  // Drawn from the build, except that a talent pending removal still works: it stays lit,
  // marked (224). `st` (the build's) still decides clicks and the tooltip.
  const pick = drawPick(n.id);
  const pend: Pending | undefined = live.pending[n.id];
  const activePick = live.activePicks[n.id];
  const activeRank = live.activeRanks[n.id] ?? 0;
  const dr = drawRank(n.id);
  const planNums = live.planning ? planNumbers(n.id) : [];
  const planW = Math.max(22, 9.5 * planNums.join(',').length + 9);
  const drawSt: State = pend === 'removing' && st !== 'owned' ? (dr >= n.ranks ? 'owned' : 'partial') : st;
  // 434: a capstone's diamond is its branch's Axiom mark: full color in every state, glowing
  // while an Axiom of the branch is free. Its halo says owned, as on every talent.
  const end = n.kind === 'end';
  const axLit = end && axGlow(n.sector);
  const ctx = (e: MouseEvent) => {
    e.preventDefault();
    onRemove();
  };
  const handlers = (part: number | null) => ({
    onMouseEnter: () => onEnter(part),
    onClick: (e: MouseEvent) => {
      e.stopPropagation();
      onAdd(part);
    },
  });
  let body;
  if (n.parts) {
    body = (
      <>
        <circle class="cx-bezel" r={r + 3} />
        {n.parts.map((pp, i) => {
          const taken = pick === i;
          // A pending switch: the part working now until the next retirement.
          const working = pend === 'switching' && activePick === i && !taken;
          const [gx, gy] = partMid(n, i, r * 0.48);
          const [ox, oy] = partMid(n, i, 1.6);
          return (
            <g
              key={i}
              class={`cx-part${taken ? ' cx-taken' : working ? ' cx-working' : pick !== undefined ? ' cx-other' : ''}${hover === i ? ' cx-hov' : ''}`}
              data-part={i}
              transform={`translate(${f1(ox)} ${f1(oy)})`}
              {...handlers(i)}
            >
              <path class="cx-slice" d={slice(n, i, r)} style={taken || working ? { fill: `url(#cx-fill-${n.sector})` } : undefined} />
              {glyph(pp.glyph, 14, gx, gy)}
            </g>
          );
        })}
      </>
    );
  } else if (n.kind === 'bridge') {
    const next = nextSector(n.sector).id;
    const other = color(next);
    // Each half of the bezel in one neighbor's color, split across the boundary; once bought,
    // each half of the disc is filled like a bought node of that neighbor.
    const a = center(sectorIndex(n.sector)) + SPAN / 2;
    const arc = (from: number, to: number) => `M ${pt(at(r + 2, from))} A ${r + 2} ${r + 2} 0 0 1 ${pt(at(r + 2, to))}`;
    const half = (from: number, to: number) => `M ${pt(at(r, from))} A ${r} ${r} 0 0 1 ${pt(at(r, to))} Z`;
    body = (
      <g {...handlers(null)}>
        <circle class="cx-disc" r={r} />
        {drawSt === 'owned' && (
          <>
            <path class="cx-bridge-fill" data-half={n.sector} d={half(a + 180, a + 360)} style={{ fill: `url(#cx-fill-${n.sector})` }} />
            <path class="cx-bridge-fill" data-half={next} d={half(a, a + 180)} style={{ fill: `url(#cx-fill-${next})` }} />
          </>
        )}
        <path class="cx-half" d={arc(a + 180, a + 360)} style={{ stroke: c }} />
        <path class="cx-half" d={arc(a, a + 180)} style={{ stroke: other }} />
        {glyph(n.glyph, r * 1.05)}
      </g>
    );
  } else {
    body = (
      <g {...handlers(null)}>
        {n.kind === 'end' && <circle class="cx-end-ring" r={r + 6} />}
        <circle class="cx-bezel" r={r + 2.5} />
        <circle class="cx-disc" r={r} style={drawSt === 'owned' ? { fill: `url(#cx-fill-${n.sector})` } : undefined} />
        {drawSt === 'partial' && <circle class="cx-partial-fill" r={r * (0.35 + (0.55 * dr) / n.ranks)} />}
        {glyph(n.glyph, r * (n.kind === 'end' ? 1.1 : 1.15))}
      </g>
    );
  }
  // Rank pips around the top of the rim.
  const pips =
    n.ranks > 1
      ? Array.from({ length: n.ranks }, (_, k) => {
          const a = -90 + (k - (n.ranks - 1) / 2) * 24;
          const [x, y] = at(r + 9, a);
          // A rank being removed still works (lit, marked); one being added waits (queued).
          const mark = k < rank(n.id) ? (k >= activeRank ? ' cx-pip-on cx-pip-adding' : ' cx-pip-on') : k < dr ? ' cx-pip-on cx-pip-removing' : '';
          return <circle key={k} class={`cx-pip${mark}`} cx={f1(x)} cy={f1(y)} r="3.6" />;
        })
      : null;
  return (
    <g
      class={`cx-node cx-${n.kind} cx-${drawSt}${pend ? ` cx-pend-${pend}` : ''}${live.draft.has(n.id) ? ' cx-draft' : ''}${hover !== undefined ? ' cx-hover' : ''}${refused ? ' cx-refused' : ''}${axLit ? ' cx-ax-lit' : ''}`}
      data-axiom-glow={end ? (axLit ? '1' : '0') : undefined}
      transform={`translate(${f1(n.x)} ${f1(n.y)})`}
      style={{ color: c }}
      data-node={n.id}
      data-state={st}
      data-pending={pend ?? ''}
      data-draft={live.draft.has(n.id) ? '1' : '0'}
      data-rank={rank(n.id)}
      data-active-rank={activeRank}
      data-pick={pick ?? ''}
      data-near={n.near.join(' ')}
      data-r={r}
      data-need={need ?? ''}
      role="button"
      tabIndex={0}
      aria-label={n.named ? `${n.name}: ${n.parts ? n.parts.map((pp) => pp.name).join(' / ') : n.text}` : n.name}
      onMouseLeave={onLeave}
      onContextMenu={ctx}
      // A click doesn't focus the node (292): an unseen focus took the page's keys, so Space
      // bought a rank instead of pausing, and the focus reset a split's hovered part.
      onMouseDown={(e) => e.preventDefault()}
      onFocus={(e) => {
        onFocusAt(e.currentTarget as Element);
        onEnter(n.parts ? (pick ?? 0) : null);
      }}
      onBlur={onLeave}
      onKeyDown={(e) => {
        // Kept here: the page's own keys (space pauses) must not see them.
        const k = n.parts?.length ?? 0;
        // 458: with no part hovered (the mouse crossed another node), the lit part, as on focus.
        const cur = typeof hover === 'number' ? hover : (pick ?? 0);
        if ((e.key === 'Enter' || e.key === ' ') && e.repeat) {
          // A held key adds once.
        } else if (e.key === 'Enter' || e.key === ' ') onAdd(k ? cur : null);
        else if (e.key === 'Delete' || e.key === 'Backspace') onRemove();
        else if (k && (e.key === 'ArrowLeft' || e.key === 'ArrowRight')) onEnter((cur + (e.key === 'ArrowRight' ? 1 : k - 1)) % k);
        else return;
        e.preventDefault();
        e.stopPropagation();
      }}
    >
      {(drawSt === 'buyable' || drawSt === 'owned' || drawSt === 'partial') && <circle class="cx-halo" r={r + 16} style={{ fill: `url(#cx-glow-${n.sector})` }} />}
      {need && (
        <g class={`cx-prereq cx-need-${need}`}>
          <circle class="cx-e-case" r={r + (n.kind === 'end' ? 11 : n.kind === 'split' ? 8 : 7)} />
          <circle class="cx-e-need" r={r + (n.kind === 'end' ? 11 : n.kind === 'split' ? 8 : 7)} />
        </g>
      )}
      {body}
      {pips}
      {n.kind === 'end' && drawSt === 'owned' && (
        <g class="cx-axiom-badge" transform={`translate(${f1(r * 0.75)} ${f1(-r * 0.75)})`}>
          <path d="M 0 -6 L 6 0 L 0 6 L -6 0 Z" />
        </g>
      )}
      {/* 432: its number in the plan's order (one a rank), a plain number. */}
      {planNums.length > 0 && (
        <g class="cx-plan-num" data-plan-number={planNums.join(',')} transform={`translate(${f1(r * 0.85)} ${f1(r * 0.85)})`}>
          <rect x={-planW / 2} y="-11" width={planW} height="22" rx="11" />
          <text y="5.5">{planNums.join(',')}</text>
        </g>
      )}
      {/* What the next retirement does here: − removing, + adding, ⇄ switching (224). */}
      {pend && (
        <g class={`cx-pend-badge cx-pend-badge-${pend}`} data-pend-badge={pend} transform={`translate(${f1(-r * 0.78)} ${f1(-r * 0.78)})`}>
          <circle r="7.5" />
          <text y="3.6">{pend === 'removing' ? '−' : pend === 'adding' ? '+' : '⇄'}</text>
        </g>
      )}
    </g>
  );
}
