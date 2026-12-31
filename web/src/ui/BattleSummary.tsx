// The battle summary after an arrival wave (273; in points since 528): each side's strength
// as the wave began (and the swarm's reinforcements, 605), as rows that add up to it, then after a loss why it was lost and what
// would have helped, in the same points. The engine computes every number (hh-core
// `view::battle_summary`); this only words them. What built the fleet is the fight's own
// record; only the alert level's gains a day come from the swarm view kept from the day
// (`behind`): the one kept as a beaten wave came (`waveBehind`, 341: the calendar runs on
// beneath it), the fallen timeline's last day behind a fall.
// Spec: docs/ui/battle-summary.md.

import type { ComponentChildren } from 'preact';
import type { BattleHelp, BattleRow, BattleSummary, Fx, Part, SwarmView, WaveFight } from '../engine';
import { alertPercent, held, intelMult, mixPercent, mult, num, small } from '../format';
import { panelText } from '../panelText';
import type { Store } from '../store';
import { DEFS } from './battleData';
import { colorNames } from './FleetMix';
import { PanelLine } from './common';
import { Term } from './HelpCard';
import { tip } from './helpText';

const same = (x: BattleSummary, f: WaveFight) => x.wave === f.wave && x.day === f.day;

/** The summary and the swarm view behind it for `fight`: a wave beaten in the live
 * timeline (the view's own), or a fall's last wave (its ended timeline's, over the fallen
 * timeline's last day kept as the backdrop). */
export function summaryFor(s: Store, fight: WaveFight): { summary: BattleSummary | null; behind: SwarmView | null } {
  const live = s.view.swarm?.battle.summaries.find((x) => same(x, fight));
  // The swarm view kept as the wave came (341): the calendar runs on under a beaten wave.
  if (live && !s.fall) return { summary: live, behind: (s.wave && same(live, s.wave) ? s.waveBehind : null) ?? s.view.swarm ?? null };
  const ended = s.fall?.summary.battle_summaries.find((x) => same(x, fight)) ?? null;
  return { summary: ended, behind: s.backdrop?.swarm ?? null };
}

const nameOf = (id: string): string => DEFS.find((d) => d.id === id)?.name ?? id;
/** A side's ships by type, one a line: a hover. */
const typesText = (by: Record<string, number>): string =>
  Object.entries(by)
    .map(([id, n]) => `${n} ${nameOf(id)}`)
    .join('\n');
/** The hull a fleet carried in, as a percent of its full strength: floored, so a hurt fleet
 * never reads 100%. */
const hullPct = (x: Fx): string => `${Math.floor(Number(x) * 100 + 1e-9)}%`;
const partsText = (parts: Part[]): string => parts.map((p) => `${p.label} ${mult(p.amount)}`).join('\n');
const shipsWord = (n: number): string => (n === 1 ? 'ship' : 'ships');

function Line({ label, value, sub = false, hover }: { label: ComponentChildren; value: string; sub?: boolean; hover?: string }) {
  return (
    <div class={`bsum-line${sub ? ' bsum-sub' : ''}`} {...tip(hover)}>
      <span>{label}</span>
      <span class="bsum-val">{value}</span>
    </div>
  );
}

/** How the wave looked beforehand, with the strength expected to be left (555). */
function lookedText(s: BattleSummary): string {
  const left = num(s.left, 0);
  if (s.looks === 'clear') return panelText('battle.looked_clear', { left });
  if (s.looks === 'close') return left === '0' ? panelText('battle.looked_even') : panelText('battle.looked_close', { left });
  return panelText('battle.looked_lost');
}

/** A side's column: its rows, then their total. A row below the first reads "+9" or "−6". */
function Column({ side, rows, total, row }: { side: 'earth' | 'swarm'; rows: BattleRow[]; total: number; row: (x: BattleRow) => { label: string; hover?: string } }) {
  return (
    <div class={`bsum-side bsum-${side}`} data-testid={`battle-summary-${side}`}>
      {rows.map((x, i) => (
        <div key={x.key} data-row={x.key} data-points={x.points}>
          <Line {...row(x)} value={i === 0 ? num(x.points) : `${x.points < 0 ? '−' : '+'}${num(Math.abs(x.points))}`} />
        </div>
      ))}
      <div class="bsum-total" data-total={total}>
        <Line label={panelText('battle.total')} value={num(total)} />
      </div>
    </div>
  );
}

function Bar({ side, name, total, most }: { side: 'earth' | 'swarm'; name: string; total: number; most: number }) {
  return (
    <>
      <span class="bsum-title">{name}</span>
      <span class={`bsum-big bsum-big-${side}`} data-testid={`battle-summary-${side}-total`}>{num(total)}</span>
      <span class="bsum-track">
        <span class={`bsum-bar bsum-bar-${side}`} style={{ width: `${most > 0 ? (100 * total) / most : 0}%` }} />
      </span>
    </>
  );
}

function whyText(s: BattleSummary): string {
  switch (s.why) {
    case 'intel':
      return panelText(s.even_without_intel ? 'battle.why_intel_even' : 'battle.why_intel_weaker');
    case 'hull':
      return panelText('battle.why_hull');
    case 'mix':
      return s.earth.short.length ? panelText('battle.why_mix', { colors: colorNames(s.earth.short) }) : panelText('battle.why_mix_none');
    case 'reinforcements':
      return panelText('battle.why_reinforcements');
    case 'chance':
      return panelText('battle.why_chance');
    case 'few':
      if (s.earth.ships === 0) return panelText('battle.why_none');
      return panelText(s.swarm.rows.length > 1 ? 'battle.why_few_intel' : 'battle.why_few');
    default:
      return '';
  }
}

function helpText(s: BattleSummary, h: BattleHelp): string {
  const points = num(h.points);
  switch (h.key) {
    case 'ships':
      if (h.count === 0) return panelText('battle.help_ships_none');
      return s.short > 0 ? panelText('battle.help_ships', { count: num(h.count) }) : panelText('battle.help_ships_each', { points });
    case 'intel': {
      const ways = s.swarm.intel_ways;
      const more = ways.length === 2 ? 'battle.help_intel_both' : ways[0] === 'swarm_jammer' ? 'battle.help_intel_jammer' : ways[0] === 'vigilance' ? 'battle.help_intel_talent' : null;
      return panelText('battle.help_intel', { points, more: more ? ` ${panelText(more)}` : '' });
    }
    case 'mix':
      return s.earth.short.length ? panelText('battle.help_mix', { points, colors: colorNames(s.earth.short) }) : panelText('battle.help_mix_none', { points });
    case 'ship_tech':
      return panelText('battle.help_ship_tech', { points });
    case 'shipyard_output':
      return panelText('battle.help_shipyards', { points });
    case 'alert_level':
      return panelText('battle.help_alert', { points });
  }
}

export function BattleSummaryPanel({ s, behind }: { s: BattleSummary; behind: SwarmView | null | undefined }) {
  const e = s.earth;
  const w = s.swarm;
  const built = e.built;
  const most = Math.max(e.total, w.total);
  const earthRow = (x: BattleRow): { label: string; hover?: string } => {
    if (x.key === 'hull') return { label: panelText('battle.row_hull'), hover: panelText('battle.row_hull_help', { hull: hullPct(e.hull_share) }) };
    if (x.key === 'mix') {
      const percent = mixPercent(e.mix);
      const each = e.colors.map((c) => `${c.color.name} ${num(c.strength, 0)}`).join(', ');
      const says = e.short.length ? panelText('battle.row_mix_help', { colors: colorNames(e.short), percent }) : panelText('battle.row_mix_help_none', { percent });
      return { label: panelText('battle.row_mix'), hover: `${says}\n${each}` };
    }
    if (x.key === 'ship_tech') return { label: panelText('battle.ship_tech'), hover: [mult(e.ship_tech), ...(built ? [partsText(built.ship_tech_parts)] : [])].join('\n') };
    return { label: `${e.ships} ${shipsWord(e.ships)}`, hover: typesText(e.by_type) };
  };
  const swarmRow = (x: BattleRow): { label: string; hover?: string } => {
    if (x.key === 'intel_rank') {
      const by = `×${intelMult(w.swarm_strength)}`;
      return { label: w.intel_rank == null ? panelText('battle.intel_strength', { mult: by }) : panelText('battle.intel_rank', { rank: w.intel_rank, mult: by }), hover: panelText('battle.intel_rank_help', { mult: by }) };
    }
    if (x.key === 'reinforcements') {
      const more = Object.fromEntries(Object.entries(w.by_type).map(([id, n]) => [id, n * w.came_again]));
      const percent = `${Math.round((Number(w.again_growth) - 1) * 100)}%`;
      return { label: panelText('battle.row_reinforcements'), hover: `${typesText(more)}\n${panelText('battle.row_reinforcements_help', { percent })}` };
    }
    return { label: panelText('battle.wave_row', { wave: s.wave }), hover: typesText(w.by_type) };
  };
  return (
    <div class="bsum" data-testid="battle-summary">
      <div class="bsum-bars">
        <Bar side="earth" name={panelText('battle.your_fleet')} total={e.total} most={most} />
        <Bar side="swarm" name={panelText('arrival.the_swarm')} total={w.total} most={most} />
      </div>
      {s.looks && (
        <div class="bsum-looked" data-testid="battle-summary-looked" data-looks={s.looks}>
          {lookedText(s)}
        </div>
      )}
      <div class="bsum-sides">
        <Column side="earth" rows={e.rows} total={e.total} row={earthRow} />
        <Column side="swarm" rows={w.rows} total={w.total} row={swarmRow} />
      </div>
      {s.why && (
        <div class="bsum-why" data-testid="battle-summary-why" data-why={s.why}>
          <span class="bsum-head"><PanelLine id="battle.why" /></span> {whyText(s)}
        </div>
      )}
      {s.helps.length > 0 && (
        <div data-testid="battle-summary-helps">
          <div class="bsum-head"><PanelLine id="battle.would_help" /></div>
          {s.short > 0 && <div class="bsum-short"><PanelLine id="battle.short" vars={{ points: num(s.short), word: s.short === 1 ? 'point' : 'points' }} /></div>}
          <ul class="bsum-helps">
            {s.helps.map((h) => (
              <li key={h.key} data-help={h.key} data-points={h.points}>{helpText(s, h)}</li>
            ))}
          </ul>
        </div>
      )}
      {s.unspent !== null && (
        <div data-testid="battle-summary-unspent"><PanelLine id="battle.unspent" vars={{ credits: held(s.unspent) }} /></div>
      )}
      {built && (
        <details class="bsum-built" data-testid="battle-summary-built">
          <summary><PanelLine id="battle.built_by" /></summary>
          {/* Full output (280): Space's Shipyard output card headlines it after the alert level. */}
          <Line label={panelText('battle.full_output')} value={num(built.points_per_year, 0)} />
          {built.shipyard_parts.map((p) => (
            <Line key={p.label} label={p.label} value={mult(p.amount)} sub />
          ))}
          {/* Its parts are in the bar's own units (280: "+10 a day" read as points of the %). */}
          <Line label={<Term id="alert" />} value={`${alertPercent(built.alert_fill)} · ${num(built.concern, 0)} of ${num(built.concern_max, 0)}`} />
          {(behind?.concern_parts ?? []).map((p) => (
            <Line key={p.label} label={p.label} value={`+${small(p.amount, 1)} a day`} sub />
          ))}
        </details>
      )}
    </div>
  );
}
