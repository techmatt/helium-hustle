// The story modal: quest intros and payoffs, one-off events, project completions, objectives.

import { useEffect, useRef } from 'preact/hooks';
import type { View } from '../engine';
import { justMoved, nextStoryPage, type Store } from '../store';
import { paragraphsOf, type StoryPage } from '../story';
import { QuestPicture, scenePanel } from './art';
import { projectArt } from './cardArt';
import { CardPicture } from './CardPicture';
import { Mechanics, PanelLine, PopupPause, onPopupPause } from './common';
import { EffectGroups } from './effectLines';
import { ShipDone, ShipScene } from './ShipScene';

/** The story modal: one panel a page, under the quest's picture when it has one. Queued
 * pages make a chain of modals (a quest's completion, then the next one's intro: story.ts
 * `StoryPage`); each redraws fresh and ends on its own button (`close`); the clock is
 * stopped until the last. */
export function StoryModal({ s }: { s: Store }) {
  const p = s.storyPages[0];
  const last = s.storyPages.length === 1;
  const next = s.storyPages[1];
  const ship = p.project?.ship;
  const ends = !next || next.quest !== p.quest || next.kind !== p.kind;
  // Each page takes the keyboard (Enter reads on): `autoFocus` only works on a page
  // load, so the first modal of a visit had it and later ones didn't.
  const button = useRef<HTMLButtonElement>(null);
  useEffect(() => button.current?.focus(), [p]);
  // Enter reads on wherever the focus went since (a click behind the backdrop, a remount
  // taking it): the modal holds the game, so the key is its.
  useEffect(() => {
    const onKey = (e: KeyboardEvent) => {
      if (e.key !== 'Enter' || e.ctrlKey || e.altKey || e.metaKey || document.activeElement === button.current || onPopupPause(e)) return;
      e.preventDefault();
      if (!e.repeat && !justMoved()) nextStoryPage();
    };
    window.addEventListener('keydown', onKey);
    return () => window.removeEventListener('keydown', onKey);
  }, []);
  return (
    <div class="modal-back">
      <div
        key={`${p.quest}:${p.kind}`}
        class={`modal story-modal${ship ? ` ship-modal${ship.flagship ? ' is-large' : ''}` : ''}`}
        role="dialog"
        aria-label={p.title}
        data-testid="story-modal"
        data-quest={p.quest}
        data-kind={p.kind}
      >
        {ship && <ShipScene id={ship.id} size={ship.flagship ? 'large' : 'normal'} />}
        <h2>
          {p.title}
          {p.kind === 'payoff' && <span class="muted story-done"> complete</span>}
        </h2>
        {p.doneGoal && (
          <div class="story-done-goal" data-testid="story-done-goal">
            <Mechanics goal={`${p.doneGoal.replace(/\.$/, '')} ✓`} />
          </div>
        )}
        <QuestPicture stem={p.picture} at="modal" />
        {p.shows && <CardPicture v={s.view} shows={p.shows} />}
        {p.panel && scenePanel(p.panel) && (
          <img class="modal-scene-panel" data-testid="modal-scene-panel" data-panel={p.panel} src={scenePanel(p.panel)} alt="" draggable={false} />
        )}
        {p.project && ship ? (
          <ShipDone name={p.title} count={p.project.completion ?? 1} ship={ship} />
        ) : p.project ? (
          <ProjectDone v={s.view} p={p.project} />
        ) : (
          paragraphsOf(p.text).map((t, i) => (
            <p key={i} class="story-text">
              {t}
            </p>
          ))
        )}
        {p.ahead && (
          <ul class="ahead-list" data-testid="ahead-list">
            {p.ahead.map((q) => (
              <li key={q.id} data-quest={q.id}>
                <b>{q.title}</b>
                {q.reward && <Mechanics reward={q.reward} />}
              </li>
            ))}
          </ul>
        )}
        {(p.reward || p.effect) && <Mechanics reward={p.reward} effect={p.effect} />}
        {p.arrival && s.view.saga.arrival_year !== null && (
          <div class="story-arrival" data-testid="story-arrival"><PanelLine id="story.arrival" vars={{ year: s.view.saga.arrival_year, day: s.view.saga.arrival_day }} />
          </div>
        )}
        {p.task && (
          <div class="story-task">
            <Mechanics goal={p.task} />
          </div>
        )}
        <button
          type="button"
          class="big"
          data-testid="story-next"
          ref={button}
          // A page is read before it goes: the second click of a double-click, a click
          // just as the modal came up, a held Enter's repeats or an Enter in the moment
          // after a page turned would each turn one unread (pointer clicks only; a click
          // with no pointer behind it, detail 0, was aimed).
          onClick={(e) => (e.detail > 0 && justMoved() ? undefined : nextStoryPage())}
          onKeyDown={(e) => {
            if (e.key === 'Enter' && (e.repeat || justMoved())) e.preventDefault();
          }}
        >
          {ends ? (p.close ?? (last ? 'Begin' : 'Continue')) : 'Continue'}
        </button>
        {ends && <PopupPause onPause={() => nextStoryPage(true)} />}
      </div>
    </div>
  );
}

/** A project completion's popup body: its card's description (Matt, 150), then its card
 * picture beside what it gives, under one "Now:" as bullets (357, Matt: no Cost line; the card
 * keeps it): the card's own sentences, drawn from the same `effects` (471, Matt); a repeatable
 * project's are all its copies together. */
function ProjectDone({ v, p }: { v: View; p: NonNullable<StoryPage['project']> }) {
  const art = projectArt(p.id);
  const card = v.projects.find((x) => x.id === p.id);
  const body = card?.description ?? '';
  // A later copy of a repeatable project (552): "Now:" is all its copies together, as Stats has
  // it. A ship's popup is about the one that joins.
  const live = card?.repeatable && !card.ship ? v.live_rewards.find((x) => x.id === p.id)?.effects : undefined;
  const now = live?.length ? live : (card?.effects ?? []);
  return (
    <>
      {body && (
        <p class="story-text" data-testid="project-done-body">
          {body}
        </p>
      )}
      <div class="project-done" data-testid="project-done">
        {art && <img class="card-art" src={art} alt="" width={128} height={128} draggable={false} />}
        <span class="mechanics" data-testid="mechanics">
          {now.length > 0 && (
            <>
              <span class="mech-line mech-key">Now:</span>
              <EffectGroups v={v} groups={now} sentences bullets />
            </>
          )}
        </span>
      </div>
    </>
  );
}
