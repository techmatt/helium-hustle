// The battle ahead (555), Space's second view: Earth's fleet today by color and combined, then each
// arrival wave the player has met with what the fleet would have left after it. The engine
// computes every number (hh-core `view::battle_ahead`); this only words and draws them.
// Rules: docs/rules/arrival-fleets.md. Spec: docs/ui/space.md, *The battle ahead*.

import type { ComponentChildren } from 'preact';
import type { BattleAhead, WaveAhead } from '../engine';
import { num } from '../format';
import { panelText } from '../panelText';
import { PanelLine } from './common';
import { color } from './EarthTechNode';
import { ColorMark } from './FleetMix';
import { tip } from './helpText';

/** A bar on the view's one scale, up to `most`: `parts` drawn end to end, each in its own color. */
function Track({ parts, most }: { parts: { at: number; class?: string; style?: { background: string } }[]; most: number }) {
  return (
    <span class="ahead-track">
      {parts.map((p, i) => (
        <span key={i} class={`ahead-bar ${p.class ?? ''}`} style={{ ...p.style, width: `${most > 0 ? Math.min(100, (100 * p.at) / most) : 0}%` }} />
      ))}
    </span>
  );
}

function Line({ label, value, children, total = false, id }: { label: ComponentChildren; value: string; children: ComponentChildren; total?: boolean; id: string }) {
  return (
    <div class={`ahead-line${total ? ' ahead-total' : ''}`} data-testid={`ahead-${id}`} data-strength={value}>
      <span class="ahead-label">{label}</span>
      {children}
      <span class="num">{value}</span>
    </div>
  );
}

/** The word for how a wave looks. */
const LOOKS = { clear: 'ahead.clear', close: 'ahead.close', lost: 'ahead.lost' } as const;

/** `carried`: the wave before it is still ahead too, so its fleet is what that one leaves, mended. */
function Wave({ w, most, carried }: { w: WaveAhead; most: number; carried: boolean }) {
  const theirs = Number(w.strength ?? 0);
  const intel = Number(w.intel ?? 0);
  // Intel's part as the strength shown less the wave's own, both whole, so the three agree.
  const extra = Math.round(theirs) - Math.round(theirs - intel);
  const head =
    w.state === 'unknown' ? '?' : w.state === 'beaten' ? panelText('ahead.beaten') : extra > 0 ? panelText('ahead.intel', { strength: num(theirs, 0), intel: num(extra) }) : panelText('ahead.no_intel', { strength: num(theirs, 0) });
  const left = Number(w.left ?? 0);
  return (
    <div class="ahead-wave" data-testid={`ahead-wave-${w.wave}`} data-state={w.state} data-looks={w.looks ?? ''}>
      <div class="ahead-wave-head">
        <b>{panelText('battle.wave_row', { wave: w.wave })}</b> <span class={w.state === 'ahead' ? 'space-swarm-text' : 'muted'}>{head}</span>
        {w.looks && <span class={`ahead-looks ahead-looks-${w.looks}`}>{panelText(LOOKS[w.looks])}</span>}
      </div>
      {w.state === 'unknown' && <div class="muted small"><PanelLine id="ahead.unknown" /></div>}
      {w.state === 'ahead' && (
        <>
          <Track most={most} parts={[{ at: theirs - intel, class: 'ahead-swarm' }, { at: intel, class: 'ahead-intel' }]} />
          {w.fleet === null ? (
            <div class="muted small"><PanelLine id="ahead.not_reached" /></div>
          ) : Number(w.fleet) > 0 && (
            <>
              <Track most={most} parts={[{ at: left, class: 'ahead-earth' }, { at: Number(w.fleet) - left, class: 'ahead-spent' }]} />
              <div class="small" data-testid={`ahead-left-${w.wave}`} {...(carried ? tip(panelText('ahead.mended')) : {})}>
                {Math.round(left) > 0 ? panelText('ahead.left', { left: num(left, 0), fleet: num(w.fleet, 0) }) : panelText('ahead.none_left', { fleet: num(w.fleet, 0) })}
              </div>
            </>
          )}
        </>
      )}
    </div>
  );
}

export function BattleAheadView({ a, begun }: { a: BattleAhead; begun: boolean }) {
  // One scale for every bar, so a color, the fleet and a wave compare by eye.
  const most = Math.max(Number(a.strength), ...a.colors.map((c) => Number(c.strength)), ...a.waves.map((w) => Number(w.strength ?? 0)));
  return (
    <div class="ahead" data-testid="battle-ahead">
      <section>
        <h3><PanelLine id={begun ? 'ahead.fleet_now' : 'ahead.fleet'} /></h3>
        <div class="muted small" data-testid="ahead-ships">
          {a.ships > 0 ? panelText('ahead.ships', { ships: num(a.ships), word: a.ships === 1 ? 'ship' : 'ships' }) : panelText('ahead.no_ships')}
          {a.building > 0 && ` ${panelText('ahead.building', { building: num(a.building), are: a.building === 1 ? 'is' : 'are' })}`}
        </div>
        {a.colors.map((c) => (
          <Line key={c.color.id} id={c.color.id} label={<><ColorMark id={c.color.id} /> {c.color.name}</>} value={num(c.strength, 0)}>
            <Track most={most} parts={[{ at: Number(c.strength), style: { background: color(c.color.id) } }]} />
          </Line>
        ))}
        <div {...tip(panelText('fleet.rule'))}>
          <Line id="combined" total label={panelText('ahead.combined')} value={num(a.strength, 0)}>
            <Track most={most} parts={[{ at: Number(a.strength), class: 'ahead-earth' }]} />
          </Line>
        </div>
      </section>
      <section>
        <h3><PanelLine id="ahead.waves" /></h3>
        <div class="muted small"><PanelLine id="ahead.estimate" /></div>
        {a.waves.map((w, i) => (
          <Wave key={w.wave} w={w} most={most} carried={a.waves[i - 1]?.state === 'ahead'} />
        ))}
      </section>
    </div>
  );
}
