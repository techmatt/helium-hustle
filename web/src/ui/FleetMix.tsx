// Earth's fleet by color (542): the mix strip on the Projects panel's Ships group, its bar on the
// Space screen's strength card (596), a ship card's color line, and a wave's makeup. A color is an Earth Tech track's, always
// drawn with its emblem and name. The engine computes every number (hh-core `view::fleet_mix`,
// `view::swarm`'s makeup); this only words them. Rules: docs/rules/arrival-fleets.md.
// Spec: docs/ui/space.md, *The cards*.

import type { ColorView, FleetMixView, Fx, ShipCardView, WaveMakeup } from '../engine';
import { mult, num } from '../format';
import { panelText } from '../panelText';
import { typeName } from './spaceDraw';
import { FromIntel } from './common';
import { color, emblem } from './EarthTechNode';
import { tip } from './helpText';

/** A color's emblem, in its color. */
export function ColorMark({ id, size = 14 }: { id: string; size?: number }) {
  return (
    <svg class="fleet-mark" viewBox="-12 -12 24 24" width={size} height={size} style={{ color: color(id) }} aria-hidden="true">
      {emblem(id, 24)}
    </svg>
  );
}

const percent = (x: string) => `${num(Number(x) * 100, 0)}%`;

/** "Aerospace", "Aerospace and Society". */
export const colorNames = (list: ColorView[]): string => list.map((c) => c.name).join(` ${panelText('fleet.and')} `);

type Seg = { key: string; id: string | null; label: string; share: string; value: string; hover: string };

/** One bar cut by share, each piece in its color, over its key: each color's emblem, name and value. */
function Cut({ segs }: { segs: Seg[] }) {
  return (
    <>
      <div class="fleet-bar">
        {segs
          .filter((s) => Number(s.share) > 0)
          .map((s) => (
            <span key={s.key} class={`fleet-seg${s.id ? '' : ' plain'}`} data-color={s.id ?? 'none'} style={{ flexGrow: Number(s.share), ...(s.id ? { background: color(s.id) } : {}) }} />
          ))}
      </div>
      <div class="fleet-key">
        {segs.map((s) => (
          <span key={s.key} class="fleet-key-item" data-key={s.id ?? 'none'} data-share={s.share} {...tip(s.hover)}>
            {s.id && <ColorMark id={s.id} />} {s.label} {s.value}
          </span>
        ))}
      </div>
    </>
  );
}

/** What the strip and Space's bar say on hover. */
function mixHover(m: FleetMixView): string {
  const split = m.parts.map((p) => panelText(m.own_open ? 'fleet.split' : 'fleet.split_earth', { color: p.color.name, earth: num(p.earth, 0), yours: num(p.yours, 0) }));
  return [
    panelText('fleet.rule'),
    ...(m.plain ? [panelText('fleet.rule_no_color', { percent: percent(m.neutral_strength) })] : []),
    ...(m.building > 0 ? [panelText('fleet.built')] : []),
    '',
    ...(Number(m.strength) > 0 ? [...split, ''] : []),
    ...(m.next_ship ? [panelText('fleet.next', { ship: typeName(m.next_ship) })] : []),
  ].join('\n');
}

/** The fleet's strength in each color, a bar and its key. */
function Colors({ m, hover }: { m: FleetMixView; hover: string }) {
  return <Cut segs={m.parts.map((p) => ({ key: p.color.id, id: p.color.id, label: p.color.name, share: p.strength, value: num(p.strength, 0), hover }))} />;
}

const Short = ({ m }: { m: FleetMixView }) => <span data-testid="fleet-short">{panelText('fleet.short', { colors: colorNames(m.short) })}</span>;

/** The fleet's colors on Space's strength card (596), whose headline has the combined strength. */
export function FleetColors({ m }: { m: FleetMixView | null }) {
  if (!m || Number(m.strength) <= 0) return null;
  const hover = mixHover(m);
  const uneven = m.short.length > 0;
  return (
    <div class="fleet-wave" data-testid="space-fleet-colors" data-short={m.short.map((c) => c.id).join(',')} {...tip(hover)}>
      {uneven && (
        <div class="fleet-mix-head">
          <Short m={m} />
        </div>
      )}
      <Colors m={m} hover={hover} />
      {uneven && (
        <div class="muted small" data-testid="space-uneven">
          {panelText('space.uneven')}
        </div>
      )}
    </div>
  );
}

/** The strip: the fleet's combined strength, the color it is short of, and its strength in each
 * color (Earth's ships and yours, those under construction included). */
export function FleetMix({ m }: { m: FleetMixView | null }) {
  if (!m) return null;
  const any = Number(m.strength) > 0;
  const hover = mixHover(m);
  return (
    <div class="fleet-mix" data-testid="fleet-mix" data-strength={m.strength} data-short={m.short.map((c) => c.id).join(',')} {...tip(hover)}>
      <div class="fleet-mix-head">
        <b>{!any ? panelText('fleet.none') : m.building > 0 ? panelText('fleet.strength_building', { strength: num(m.strength, 0) }) : panelText('fleet.strength', { strength: num(m.strength, 0) })}</b>
        {m.short.length > 0 && <Short m={m} />}
      </div>
      <Colors m={m} hover={hover} />
    </div>
  );
}

/** A ship card's lines: its color and size, a tag while its color is one the fleet has the least
 * of, and the type it beats and the one it is weak to. */
export function ShipColor({ ship, short }: { ship: ShipCardView; short: ColorView[] }) {
  const c = ship.color;
  if (!c || !ship.strong || !ship.weak) return null;
  return (
    <>
      <p class="small" data-testid="ship-color" data-color={c.id}>
        <ColorMark id={c.id} /> {c.name} · {panelText(ship.size === 'heavy' ? 'fleet.heavy' : 'fleet.light')}
        {short.some((x) => x.id === c.id) && (
          <span class="fleet-needed" data-testid="ship-needed">
            {panelText('fleet.needed')}
          </span>
        )}
      </p>
      <p class="small" data-testid="ship-beats" {...tip(panelText('fleet.damage', { strong: ship.strong, weak: ship.weak, up: mult(ship.strong_damage), down: mult(ship.weak_damage) }))}>
        {panelText('fleet.beats', { strong: ship.strong, weak: ship.weak })}
      </p>
    </>
  );
}

/** A wave's makeup by type, each type in the color that beats it; the rest (the Resonator) plain.
 * A type with no strength of its own (a scout) is left out. `head`: its name and strength over it,
 * for a wave the card's headline doesn't give. `intel`: the swarm's multiplier. */
export function WaveMix({ w, head, intel }: { w: WaveMakeup; head: boolean; intel: Fx }) {
  const segs = w.units
    .filter((u) => Number(u.share) > 0)
    .map((u) => ({
      key: u.kind,
      id: u.beaten_by?.id ?? null,
      label: `${u.count} ${u.name}${u.count === 1 ? '' : 's'}`,
      share: u.share,
      value: percent(u.share),
      hover: u.beaten_by ? panelText('fleet.beaten_by', { type: u.name, color: u.beaten_by.name }) : panelText('fleet.neutral', { type: u.name }),
    }));
  return (
    <div class="fleet-wave" data-testid={`wave-makeup-${w.wave}`}>
      {head && (
        <div class="fleet-mix-head">
          <b>{panelText('battle.wave_row', { wave: w.wave })}</b> <span>≈ {num(w.strength, 0)}<FromIntel base={w.base} mult={intel} /></span>
        </div>
      )}
      <Cut segs={segs} />
    </div>
  );
}
