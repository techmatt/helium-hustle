// Chorus Tech (664, a draft; spec: docs/ui/chorus.md, rules: docs/rules/chorus.md): the cores the
// player has this timeline, where more come from, and the picks they buy. Every number, price,
// state and sentence is the engine's (`View.chorus`). The `chorus` nav tile opens it as a takeover.

import { useEffect, useState } from 'preact/hooks';
import type { ChorusPickView, ChorusView as CView, CoreSource, View } from '../engine';
import { andList, num } from '../format';
import { panelText } from '../panelText';
import { saidText } from '../said';
import { act, type Store } from '../store';
import { Act3Mark } from './Act3';
import { CostLine, PanelLine, navShown } from './common';
import { thingHelp } from './helpText';
import type { Takeover } from './Takeover';

/** The takeover the `chorus` nav tile opens (its tile shows from the timeline after the first win). */
export const chorusTakeover: Takeover = {
  id: 'chorus',
  label: 'Chorus Tech',
  title: <>Chorus Tech</>,
  intro: 'chorus.intro',
  shown: (s) => navShown(s.view, 'chorus'),
  render: (s) => <ChorusPanel s={s} />,
};

const coresText = (n: number) => (n === 1 ? panelText('chorus.one_core') : panelText('chorus.n_cores', { count: n }));

function ChorusPanel({ s }: { s: Store }) {
  const v = s.view;
  const c = v.chorus;
  // The pick being asked about, and the timeline it was asked in: a new one, or the pick no longer
  // to be had (a program spent the core), drops the question.
  const [asked, setAsked] = useState<{ id: string; timeline: number | undefined } | null>(null);
  const timeline = v.saga.timeline?.number;
  const stands = !!asked && asked.timeline === timeline && c?.picks.find((p) => p.id === asked.id)?.state === 'can_take';
  useEffect(() => {
    if (asked && !stands) setAsked(null);
  }, [asked, stands]);
  if (!c) return null;
  const asking = asked && stands ? asked.id : null;
  return (
    <div class="xv ch-view" data-view="chorus">
      <div class="ch-head">
        <Cores c={c} />
        <div class="et-group ch-earn" data-testid="chorus-sources">
          <h3 class="xv-kicker"><PanelLine id="chorus.earn_title" /></h3>
          <div class="ch-sources">
            {c.sources.map((x) => (
              <Source key={x.id} v={v} x={x} />
            ))}
          </div>
        </div>
      </div>
      <div class="cards ch-cards">
        {c.picks.map((p) => (
          <PickCard key={p.id} p={p} asking={asking === p.id} ask={(on) => setAsked(on ? { id: p.id, timeline } : null)} />
        ))}
      </div>
    </div>
  );
}

/** Cores free and spent, and what each timeline starts with. */
function Cores({ c }: { c: CView }) {
  return (
    <div class="et-group ch-cores" data-testid="chorus-cores" data-free={c.free} data-spent={c.spent}>
      <div class="ch-counts">
        <div>
          <span class="xv-kicker"><PanelLine id="chorus.cores_free" /></span>
          <b class="ch-count" data-testid="cores-free">{c.free}</b>
        </div>
        <div>
          <span class="xv-kicker"><PanelLine id="chorus.cores_spent" /></span>
          <b class="ch-count ch-count-spent" data-testid="cores-spent">{c.spent}</b>
        </div>
      </div>
      <p class="muted small">{c.start === 1 ? panelText('chorus.start_one') : panelText('chorus.start_many', { count: c.start })}</p>
    </div>
  );
}

/** What gives cores once a timeline: its price now (an Earth Tech row: the points to go), or that it is done. */
function Source({ v, x }: { v: View; x: CoreSource }) {
  const cores = coresText(x.gives);
  return (
    <div class="ch-source" data-source={x.id} data-done={x.done}>
      <div class="ch-source-head">
        {x.kind === 'earth_tech' ? (
          <b>
            <Act3Mark /> {x.name}
          </b>
        ) : (
          <b {...thingHelp(x.kind, x.id)}>{x.name}</b>
        )}
        {x.done ? (
          <span class="muted">{panelText('chorus.source_done')}</span>
        ) : x.waits ? (
          <span class="muted">{panelText('chorus.source_waits', { waits: x.waits })}</span>
        ) : x.row ? (
          <span class="muted">{panelText('chorus.source_points', { points: num(Number(x.row.left)) })}</span>
        ) : (
          <CostLine v={v} cost={Object.fromEntries(x.costs)} />
        )}
      </div>
      <p class="muted small">
        {x.row
          ? panelText('chorus.source_earth_tech', { level: x.row.level, track: x.row.track, cores })
          : panelText(x.kind === 'research' ? 'chorus.source_research' : 'chorus.source_project', { cores })}
      </p>
    </div>
  );
}

/** One pick: what it costs and does, and its button, or the question once that is clicked. */
function PickCard({ p, asking, ask }: { p: ChorusPickView; asking: boolean; ask: (on: boolean) => void }) {
  const open = p.state === 'can_take';
  return (
    <div class={`card ch-card ch-${p.state}`} data-pick={p.id} data-state={p.state}>
      <PickBody p={p} />
      {asking && open ? (
        <Ask p={p} close={() => ask(false)} />
      ) : (
        <div class="ch-foot">
          {p.state === 'taken' ? (
            <span class="ch-taken" data-testid="chorus-taken">
              {p.taken_track ? panelText('chorus.taken_on', { track: p.taken_track }) : panelText('chorus.taken')}
            </span>
          ) : (
            <>
              <button type="button" class="big" data-testid="chorus-take" disabled={!open} onClick={() => ask(true)}>
                <PanelLine id="chorus.take" />
              </button>
              {p.state === 'short' && <span class="muted small">{panelText('chorus.short', { cores: coresText(p.short) })}</span>}
            </>
          )}
        </div>
      )}
    </div>
  );
}

/** A pick's name, cores and sentences: its card here and over a program's `pick` line. */
export function PickBody({ p }: { p: ChorusPickView }) {
  return (
    <>
      <div class="card-head">
        <h3>{p.name}</h3>
        <span class="ch-cost">{coresText(p.cores)}</span>
      </div>
      {p.says.map((x) => (
        <p key={x.row}>{saidText([x])}</p>
      ))}
    </>
  );
}

/** The question before a pick is taken: that it can't be undone, and, where it names one, the track. */
function Ask({ p, close }: { p: ChorusPickView; close: () => void }) {
  const [track, setTrack] = useState<string | null>(null);
  const needs = p.tracks.length > 0;
  const rows = (t: ChorusPickView['tracks'][number]) =>
    t.rows.length === 0
      ? panelText('chorus.ask_no_rows')
      : panelText('chorus.ask_rows', { rows: andList(t.rows.map((r) => r.name ?? panelText('chorus.ask_row_one', { row: r.row }))) });
  return (
    <div class="ch-ask" role="group" aria-label={panelText('chorus.ask', { name: p.name })} data-testid="chorus-ask">
      <b>{panelText('chorus.ask', { name: p.name })}</b>
      <p>{panelText('chorus.ask_undo', { cores: coresText(p.cores) })}</p>
      {needs && (
        <fieldset class="ch-tracks">
          <legend><PanelLine id="chorus.ask_track" /></legend>
          {p.tracks.map((t) => (
            <label key={t.id} data-track={t.id}>
              <input type="radio" name={`chorus-track-${p.id}`} checked={track === t.id} onChange={() => setTrack(t.id)} />
              <span>
                <b>{t.name}</b> <span class="muted small">{rows(t)}</span>
              </span>
            </label>
          ))}
        </fieldset>
      )}
      <div class="ch-foot">
        <button
          type="button"
          class="big"
          data-testid="chorus-take-confirm"
          disabled={needs && track === null}
          onClick={() => {
            close();
            act({ type: 'chorus_pick', pick: p.id, ...(track === null ? {} : { track }) });
          }}
        ><PanelLine id="chorus.ask_yes" /></button>
        <button type="button" data-testid="chorus-take-cancel" onClick={close}><PanelLine id="chorus.ask_no" /></button>
      </div>
    </div>
  );
}
