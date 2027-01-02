// The small text cards of the Earth Tech things a program line names (293): a `focus` line's
// tracks and a `pick` line's part, or (664) Chorus Tech pick. The All instructions list draws them beside a filled-in
// line (Instructions.tsx) and the help card over a written Focus or Pick line (424,
// HelpCard.tsx). Display only: every word is the view's.

import type { ComponentChildren } from 'preact';
import type { View } from '../engine';
import { andList } from '../format';
import { multiValues } from './multiTarget';
import { panelText } from '../panelText';
import { PickBody } from './ChorusView';
import { PanelLine } from './common';

/** A plain card: a title and its text. */
export function TextCard({ title, children }: { title: string; children: ComponentChildren }) {
  return (
    <div class="card">
      <div class="card-head">
        <h3>{title}</h3>
      </div>
      {children}
    </div>
  );
}

/** A `focus` line's cards: one per track it names (`target`: their ids, a comma between, as
 * the line holds them), each track's description under "Focus: <name>". One track's card
 * says what the line does with it; several end in one sentence naming them all (424). Null
 * when the view shows none of them (no timeline yet). */
export function TrackCards({ v, target }: { v: View; target: string }) {
  // 425: a track the view still hides (Fringe before its scene, typed by name) has no card.
  const tracks = multiValues(target).flatMap((id) => v.earth_tech?.tracks.find((x) => x.id === id && !x.hidden) ?? []);
  if (tracks.length === 0) return null;
  if (tracks.length === 1) {
    const t = tracks[0];
    return (
      <TextCard title={`Focus: ${t.name}`}>
        <p>{t.description}</p>
        <p class="muted"><PanelLine id="earth_tech.focus_card" vars={{ name: t.name }} /></p>
      </TextCard>
    );
  }
  return (
    <>
      {tracks.map((t) => (
        <TextCard key={t.id} title={`Focus: ${t.name}`}>
          <p>{t.description}</p>
        </TextCard>
      ))}
      <div class="card focus-all" data-focus-all>
        <p class="muted"><PanelLine id="earth_tech.focus_line" vars={{ name: andList(tracks.map((t) => t.name)) }} /></p>
      </div>
    </>
  );
}

/** A `pick` line's card: the part, its "Pick one" row and where that row stands. Null when
 * the view shows no such part. */
export function PartCard({ v, id }: { v: View; id: string }) {
  for (const t of v.earth_tech?.tracks ?? [])
    for (const u of t.upgrades) {
      const part = u.parts.find((p) => p.id === id);
      // 425: a row the Earth Tech view still shows as "??" has no card either.
      if (part && (t.hidden || !u.known)) return null;
      if (part)
        return (
          <TextCard title={`Pick: ${part.name}`}>
            <p>
              <PanelLine id="earth_tech.next_upgrade" vars={{ track: t.name, level: u.row, name: u.name }} />
              {part.description ? `: ${part.description}` : '.'}
            </p>
            <p class="muted">{u.reached ? (u.held ? panelText('earth_tech.pick_done') : panelText('earth_tech.pick_waits')) : panelText('earth_tech.pick_not_reached')}</p>
          </TextCard>
        );
    }
  return null;
}

/** (664) A `pick` line's card for a Chorus Tech pick: its own, and where it stands. Null until
 * Chorus Tech is open. */
export function ChorusCard({ v, id }: { v: View; id: string }) {
  const p = v.chorus?.picks.find((x) => x.id === id);
  if (!p) return null;
  return (
    <div class="card ch-card">
      <PickBody p={p} />
      {p.state === 'taken' && <p class="muted">{p.taken_track ? panelText('chorus.taken_on', { track: p.taken_track }) : panelText('chorus.taken')}</p>}
    </div>
  );
}
