// This run's totals as tiles, the Retirement and Stats pages' one strip (514, 535).

import type { ComponentChildren } from 'preact';
import type { View } from '../engine';
import { num, perDay, uptimeDays, uptimeText } from '../format';
import { panelText } from '../panelText';
import { ResChip } from './common';
import { tip } from './helpText';
import { NavIcon } from './icons';

/** An icon and a big number, its label under them. */
export function Tile({ icon, value, label }: { icon: ComponentChildren; value: ComponentChildren; label: string }) {
  return (
    <div class="card run-tile">
      <div class="run-tile-top">
        {icon}
        <strong>{value}</strong>
      </div>
      <span class="muted small">{label}</span>
    </div>
  );
}

/** `boredom`: a last tile for boredom's base growth and its phase (Stats). */
export function RunTiles({ v, boredom = false }: { v: View; boredom?: boolean }) {
  const x = v.run_stats;
  return (
    <div class="run-tiles" data-testid="run-tiles">
      <Tile icon={<ResChip v={v} id="credits" size={22} />} value={num(x.credits_earned)} label={panelText('stats.credits_earned')} />
      <Tile icon={<NavIcon id="launch_pads" />} value={x.shipments} label={panelText('stats.shipments_completed')} />
      <Tile icon={<NavIcon id="buildings" />} value={x.buildings_built} label={panelText('stats.buildings_built')} />
      <Tile icon={<ResChip v={v} id="energy" size={22} />} value={perDay(x.peak_energy)} label={panelText('retirement.peak_energy')} />
      <Tile icon={<NavIcon id="research" />} value={x.research_completed} label={panelText('stats.research_completed')} />
      {/* 445: the bottom bar's number, a program's `run day` (the days finished: the day being
          run is not in it). */}
      <Tile icon={<NavIcon id="timeline" />} value={<span {...tip(uptimeDays(v.day))}>{uptimeText(v.day, v.days_per_year)}</span>} label={panelText('stats.uptime')} />
      {boredom && (
        <Tile
          icon={<ResChip v={v} id="boredom" size={22} />}
          value={perDay(v.boredom.rate, 2)}
          label={panelText('stats.boredom_base', { phase: v.boredom.phase, phases: v.boredom.phases })}
        />
      )}
    </div>
  );
}
