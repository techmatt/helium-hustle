// Key beats (250, Matt's gravitas ruling, docs/ui/space.md): a scout's arrival, a wave of
// scouts closing, a warship launched and an arrival battle starting show a banner across the
// top of every view for about 6 seconds; clicks pass through them to the controls under
// (297). They come from the engine's own
// activity lines (`scouts` `wave_*` and `cleared_*`, `warships` `launched_*`) and the store's
// arrival wave; nothing here decides a rule. First-of-kind beats keep their modals.

import { useCallback, useEffect, useRef, useState } from 'preact/hooks';
import type { Activity } from '../engine';
import type { Store } from '../store';
import { battleNow } from './SpaceView';
import { typeName } from './spaceDraw';
import { panelText } from '../panelText';

type Beat = { key: string; side: 'earth' | 'swarm'; head: string; text: string };

/** How long a banner stays (display only). */
const STAY_MS = 6000;
/** The most banners shown at once; older ones give way. */
const MAX_SHOWN = 3;

function beatOf(a: Activity): Omit<Beat, 'key'> | null {
  const [what, x, y] = a.id.split('_');
  if (a.kind === 'scouts' && what === 'wave')
    return { side: 'swarm', head: panelText('activity.scouts_sighted'), text: panelText('activity.flight_here', { flight: x, count: y, scouts: y === '1' ? 'scout' : 'scouts' }) };
  if (a.kind === 'scouts' && what === 'cleared') return { side: 'earth', head: panelText('activity.flight_closed'), text: panelText('activity.flight_gone', { flight: x }) };
  if (a.kind === 'warships' && what === 'launched')
    return { side: 'earth', head: panelText('activity.warship_launched'), text: panelText('activity.ship_joins', { ship: typeName(a.id.slice('launched_'.length)) }) };
  return null;
}

export function Beats({ s }: { s: Store }) {
  const seen = useRef<Set<string> | null>(null);
  const fought = useRef<string | null>(null);
  const [beats, setBeats] = useState<Beat[]>([]);
  const activity = s.view.activity;
  // The timeline too: a fall starts the retirements and the run's days over (252).
  const run = `${s.view.saga.timeline?.number ?? 0}.${s.view.career.retirements}`;
  const battle = battleNow(s);
  const fight = s.wave ?? (s.fall?.summary.end.battles.length ? s.fall.summary.end.battles[s.fall.summary.end.battles.length - 1] : null);
  useEffect(() => {
    const fresh: Beat[] = [];
    // The first view seen counts as old news: no banners for what was there on load.
    const first = seen.current === null;
    const set = seen.current ?? new Set<string>();
    seen.current = set;
    // Keyed by the run (timeline and retirements), the entry and its count among same-day twins (two
    // ships of a type launched on one day are two beats).
    const twins = new Map<string, number>();
    for (const a of activity) {
      const base = `${run}|${a.day}|${a.kind}|${a.id}`;
      const n = (twins.get(base) ?? 0) + 1;
      twins.set(base, n);
      const key = `${base}|${n}`;
      if (set.has(key)) continue;
      set.add(key);
      const b = first ? null : beatOf(a);
      if (b) fresh.push({ key, ...b });
    }
    if (fresh.length > 0) setBeats((bs) => [...bs, ...fresh].slice(-MAX_SHOWN));
  }, [activity, run]);
  useEffect(() => {
    if (!battle || !fight) return;
    const key = `battle|${s.view.saga.timeline?.number ?? 0}|${fight.wave}|${fight.day}`;
    if (fought.current === key) return;
    fought.current = key;
    setBeats((bs) =>
      [...bs, { key, side: 'swarm' as const, head: 'Battle', text: fight.wave === 1 ? panelText('activity.swarm_arrives') : panelText('activity.wave_attacks', { wave: fight.wave }) }].slice(-MAX_SHOWN),
    );
  }, [battle, fight]);
  // A scene, story page, run summary or the fall's story and summary tells the moment itself:
  // banners give way to it, dropped (252: "Scouts sighted" lay over First Contact's slides).
  const told = s.storyPages.length > 0 || !!s.summary || (!!s.fall && s.fall.phase !== 'battle');
  useEffect(() => {
    if (told) setBeats([]);
  }, [told, beats.length]);
  const drop = useCallback((key: string) => setBeats((bs) => bs.filter((b) => b.key !== key)), []);
  if (told || beats.length === 0) return null;
  return (
    <div class="kbeats" data-testid="beats">
      {beats.map((b) => (
        <BeatBanner key={b.key} b={b} drop={drop} />
      ))}
    </div>
  );
}

function BeatBanner({ b, drop }: { b: Beat; drop: (key: string) => void }) {
  useEffect(() => {
    const id = window.setTimeout(() => drop(b.key), STAY_MS);
    return () => window.clearTimeout(id);
  }, [b.key, drop]);
  // Clicks pass through to the controls under it (297): it only fades on its own.
  return (
    <div class={`kbeat kbeat-${b.side}`} data-testid="beat" role="status">
      <span class="kbeat-head">{b.head}</span> <span class="kbeat-text">{b.text}</span>
    </div>
  );
}
