// Story and Achievements. Story is a vertical quest timeline: one node per main-story
// beat on one unbroken spine, oldest at the top, each act opening with its painted chapter
// band (a click plays the act's scene), side quests branching off the beat that started them, one dim "???" below the
// active beat. Every card starts collapsed: its quest picture's thumbnail, title (a ✓ once
// finished) and its story's first line, an unfinished one its progress too; a click expands
// it to its story, one panel at a time, and its Goal and Reward lines in the mechanics style (a finished
// main beat's also offers a replay of its story modals). Achievements are badges grouped
// by category. Every text, act and progress comes from the engine's view (the same quest
// rows the story modals read).

import type { ComponentChildren } from 'preact';
import { useEffect, useRef, useState } from 'preact/hooks';
import type { AchievementView, HandAct, HandStep, SideQuestView, StoryView, View } from '../engine';
import { daysText, num } from '../format';
import { justMoved, playedBeats, replayScene, replayStory, sceneForAct, type Store } from '../store';
import { paragraphsOf } from '../story';
import { QuestPicture, actBand, scenePanel } from './art';
import { ScopeIcon } from './icons';
import { Mechanics, PanelHeader, PanelLine, ProgressBar, QuestProgress, QuestTitle, numBelow } from './common';
import { EffectGroups } from './effectLines';
import { tip } from './helpText';
import { panelText } from '../panelText';

/** An act's painted band: its scene's card image, else its own side band (art.tsx
 * `actBand`). When the act has a scene (the one that opens it: Act 1's is the
 * new game's, a later act's the boundary into it, the ending act's slides first) the band
 * plays it on a click or Enter. Bands show only for the acts reached this career (337, Matt:
 * Cheats on or off; once reached, for good). */
function ActBand({ act, name }: { act: number; name: string }) {
  const scene = sceneForAct(act);
  const card = scene?.slides.find((x) => x.card)?.image;
  const art = actBand(act, card);
  const play = scene ? () => replayScene(scene.id) : undefined;
  return (
    <div
      class={`act-band${art ? ' has-art' : ''}${play ? ' plays' : ''}`}
      data-testid="act-band"
      data-act={act}
      data-scene={scene?.id}
      style={art ? { backgroundImage: `url(${art})` } : undefined}
      role={play ? 'button' : undefined}
      tabIndex={play ? 0 : undefined}
      {...tip(scene ? panelText('story.play_scene', { name: scene.name }) : undefined)}
      // Not the second click of a double-click on a modal's last button.
      onClick={play && ((e) => (e.detail > 0 && justMoved() ? undefined : play()))}
      onKeyDown={
        play &&
        ((e) => {
          if (e.key !== 'Enter' || e.repeat) return;
          e.preventDefault();
          play();
        })
      }
    >
      <span class="act-number">Act {act}</span>
      <span class="act-name">{name}</span>
    </div>
  );
}

/** The acts whose bands show: those reached this career (337: never one not reached). */
function bands(v: View): { act: number; name: string }[] {
  return v.acts.map((a) => ({ act: a.act, name: a.name }));
}

/** A finished quest's panels: its story's, then its payoff's. */
function panels(q: StoryView): string[] {
  return [...(q.story ?? []), ...(q.payoff ?? [])];
}

/** A card's one line: the text's first sentence, with "…" when more follows (story-ui.md, *Story cards*). */
function firstLine(texts: string[]): string {
  const t = (texts[0] ?? '').trim();
  const m = /^.*?[.!?](?=\s|$)/s.exec(t);
  const first = m ? m[0] : t;
  const more = first.length < t.length || texts.length > 1;
  // A period gives way to the "…"; a ? or ! stays.
  return more ? `${first.replace(/\.+$/, '')}…` : first;
}

/** A Story card, collapsed by default (Matt, docs/rulings/story-ui.md, *Story cards*): its head
 * (picture, title, ✓) and the story's first line, then `collapsed` (an unfinished quest's
 * progress); a click on the head expands it to the whole story and `children` (its
 * mechanics lines). */
function Card({
  head,
  texts,
  collapsed,
  children,
  testid,
}: {
  head: ComponentChildren;
  texts: string[];
  collapsed?: ComponentChildren;
  children: ComponentChildren;
  testid: string;
}) {
  const [open, setOpen] = useState(false);
  // The story shows one panel at a time (135); a pager under it steps through them.
  const [page, setPage] = useState(0);
  const at = Math.min(page, Math.max(texts.length - 1, 0));
  const step = (d: number) => (e: MouseEvent) => (e.detail > 0 && justMoved() ? undefined : setPage(at + d));
  return (
    <>
      <button
        type="button"
        class="card-toggle"
        data-testid={testid}
        aria-expanded={open}
        {...tip(open ? 'Collapse' : panelText('story.show_whole'))}
        // The second click of a double-click on a modal's last button lands here once the
        // modal is gone: not a toggle (pointer clicks only).
        onClick={(e) => (e.detail > 0 && justMoved() ? undefined : setOpen(!open))}
      >
        {head}
        {!open && texts.length > 0 && (
          // A first sentence longer than the card is cut again by the box: its hover holds it (qa *overflow*, 122).
          <span class="beat-text" data-testid="story-card-line" {...tip(firstLine(texts))}>
            {firstLine(texts)}
          </span>
        )}
      </button>
      {open ? (
        <div class="story-body" data-testid="story-card-body">
          {texts.length > 0 &&
            paragraphsOf(texts[at]).map((t, i) => (
              <p key={`${at}:${i}`} class="card-para" data-testid="story-card-panel">
                {t}
              </p>
            ))}
          {texts.length > 1 && (
            <span class="card-pager" data-testid="story-card-pager">
              <button type="button" class="link" disabled={at === 0} onClick={step(-1)} aria-label={panelText('story.previous')}>
                ‹
              </button>
              <span class="muted">
                {at + 1} / {texts.length}
              </span>
              <button type="button" class="link" disabled={at === texts.length - 1} onClick={step(1)} aria-label={panelText('story.next')}>
                ›
              </button>
            </span>
          )}
          {children}
        </div>
      ) : (
        collapsed
      )}
    </>
  );
}

/** The side quests branching off one beat. */
function Sides({ v, parent }: { v: View; parent: string }) {
  const list = v.side_quests.filter((x) => x.parent === parent);
  if (list.length === 0) return null;
  return (
    <div class="side-branches">
      {list.map((x) => (
        <Side key={x.id} x={x} />
      ))}
    </div>
  );
}

function Side({ x }: { x: SideQuestView }) {
  const bar = !x.done && x.progress && <ProgressBar p={x.progress} />;
  return (
    <div class={`side-node ${x.done ? 'is-done' : 'is-open'}`} data-side={x.id} data-testid="story-side">
      <span class="side-dot" aria-hidden="true" />
      <div class="side-card">
        <Card
          testid="story-side-toggle"
          texts={[...x.story, ...(x.payoff ?? [])]}
          collapsed={bar}
          head={
            <span class="side-title">
              {x.done && <QuestPicture stem={x.picture} at="thumb" />}
              {x.title}
              {x.done && <span class="ok"> ✓</span>}
              <ScopeIcon keep={x.keep} />
            </span>
          }
        >
          <Mechanics goal={x.goal} reward={x.reward} permanent={x.reward_permanent}>
            {bar}
          </Mechanics>
        </Card>
      </div>
    </div>
  );
}

export function Story({ s }: { s: Store }) {
  const v = s.view;
  const done = v.story.filter((q) => q.chain);
  const active = v.quest;
  const activeRef = useRef<HTMLDivElement>(null);
  // On opening, the middle column (only it: scrollIntoView would move the page too)
  // scrolls the active beat to its center.
  useEffect(() => {
    const el = activeRef.current;
    const box = el?.closest('.col-mid');
    if (!el || !box) return;
    const r = el.getBoundingClientRect();
    const b = box.getBoundingClientRect();
    box.scrollTop += r.top - b.top - (b.height - r.height) / 2;
  }, []);
  return (
    <div class="panel story-panel" data-panel="story">
      <PanelHeader title="Story" help="story.intro" />
      <div class="story-timeline" data-testid="story-timeline">
        {bands(v).map((a) => (
          <section key={a.act} class="story-act" data-act={a.act} data-reached="1">
            <ActBand act={a.act} name={a.name} />
            {done
              .filter((q) => q.act === a.act)
              .map((q) => (
                <div key={q.id} class="beat-row">
                  <div class="beat-node is-done" data-beat={q.id} data-testid="story-beat-done">
                    <span class="beat-dot" aria-hidden="true" />
                    <div class="beat-card">
                      <Card
                        testid="story-beat-toggle"
                        texts={panels(q)}
                        head={
                          <span class="beat-head">
                            <QuestPicture stem={q.picture} at="thumb" />
                            <span class="beat-title">
                              {q.title}
                              <span class="ok"> ✓</span>
                            </span>
                          </span>
                        }
                      >
                        <Mechanics goal={q.goal} reward={q.reward} permanent={q.reward_permanent} />
                        <button type="button" class="link replay" data-testid="story-replay"
                          // Not the second click of a double-click on a modal's last button.
                          onClick={(e) => (e.detail > 0 && justMoved() ? undefined : replayStory(q))}
                        ><PanelLine id="story.replay" /></button>
                      </Card>
                    </div>
                  </div>
                  <Sides v={v} parent={q.id} />
                </div>
              ))}
            {active && active.act === a.act && (
              // Keyed by quest: the next quest's card starts collapsed, not this one's state.
              <div key={active.id} class="beat-row">
                <div class="beat-node is-active" data-beat={active.id} data-testid="story-beat-active" ref={activeRef}>
                  <span class="beat-dot" aria-hidden="true" />
                  <div class="beat-card">
                    <Card
                      testid="story-beat-toggle"
                      texts={active.story}
                      collapsed={<QuestProgress q={active} />}
                      head={
                        <span class="beat-head">
                          <QuestPicture stem={active.picture} at="thumb" />
                          <span class="beat-title">
                            <QuestTitle q={active} />
                          </span>
                        </span>
                      }
                    >
                      <Mechanics goal={active.goal} reward={active.reward} permanent={active.reward_permanent}>
                        <QuestProgress q={active} />
                      </Mechanics>
                    </Card>
                  </div>
                </div>
                <Sides v={v} parent={active.id} />
              </div>
            )}
          </section>
        ))}
        {active?.more && (
          <div class="beat-row">
            <div class="beat-node is-unknown" data-testid="story-unknown">
              <span class="beat-dot" aria-hidden="true" />
              <span class="beat-card">???</span>
            </div>
          </div>
        )}
      </div>
      <Scenes />
    </div>
  );
}

/** Scenes (Matt, 215): the big beats this career has played (on their own or from Cheats'
 * Play scene), in content order, each line its first painting and its name; a click
 * replays it. Hidden while none has played. Act scenes replay from their act bands. */
function Scenes() {
  const beats = playedBeats();
  if (beats.length === 0) return null;
  return (
    <section class="story-scenes" data-testid="story-scenes">
      <h3>Scenes</h3>
      <div class="scene-list">
        {beats.map((b) => {
          const art = scenePanel(b.slides[0]?.image ?? '');
          return (
            <button
              key={b.id}
              type="button"
              class="scene-line"
              data-testid="scene-line"
              data-scene={b.id}
              {...tip(panelText('story.play_scene', { name: b.name }))}
              // Not the second click of a double-click on a modal's last button.
              onClick={(e) => (e.detail > 0 && justMoved() ? undefined : replayScene(b.id))}
            >
              {art ? <img class="scene-thumb" src={art} alt="" draggable={false} /> : <span class="scene-thumb" />}
              <span class="scene-name">{b.name}</span>
            </button>
          );
        })}
      </div>
    </section>
  );
}

// ---- Achievements --------------------------------------------------------------------

// The grid (282): rows of entries; a row pays its reward with at most one entry missing.
// Every number here is the engine's (progress, needed, paid); the view only lays it out.

function AchievementProgress({ a }: { a: AchievementView }) {
  if (a.earned || !a.progress) return null;
  if (a.closed) return <div class="badge-progress muted">{a.closed}</div>;
  const now = Number(a.progress.now);
  const target = Number(a.progress.target);
  const share = target > 0 ? Math.max(0, Math.min(1, now / target)) : 0;
  // Not earned yet: the progress never reads as the target (numBelow).
  const shown = numBelow(now, target);
  return (
    <div class="badge-progress" {...tip(`${shown} of ${num(target)}`)}>
      <div class="badge-bar">
        <div class="badge-bar-fill" style={{ width: `${share * 100}%` }} />
      </div>
      <span class="muted">
        {shown} / {num(target)}
      </span>
    </div>
  );
}

/** What the player did by hand, as a `panels.json` row's id. */
const HAND_TEXT: Record<HandAct, string> = {
  program: 'achievements.hand_program',
  load: 'achievements.hand_load',
  processors: 'achievements.hand_processors',
  variable: 'achievements.hand_variable',
  building: 'achievements.hand_building',
  running: 'achievements.hand_running',
  land: 'achievements.hand_land',
  research: 'achievements.hand_research',
  fund: 'achievements.hand_fund',
  atlas: 'achievements.hand_atlas',
  earth_tech: 'achievements.hand_earth_tech',
  talents: 'achievements.hand_talents',
  launch: 'achievements.hand_launch',
  pads: 'achievements.hand_pads',
  loading_priority: 'achievements.hand_loading_priority',
  mass_driver: 'achievements.hand_mass_driver',
  retire: 'achievements.hand_retire',
};

/** What hands-free means for each scope, as a `panels.json` row's id: under its row's heading and
 * on its standing marker. */
const HANDS_FREE_RULE = {
  run: 'achievements.hands_free_run_rule',
  timeline: 'achievements.hands_free_timeline_rule',
};

/** (532) The hands-free marker: whether this run still is and, once Metaprogramming is owned,
 * this timeline, each in its row's color (`--hf-run`, `--hf-timeline`), muted once ended; the
 * hover says the rule, or what ended it and when. On the Achievements and Programs pages
 * only, from Act 2 on. `short` (the Programs tab row, where a long line pushes Program E to a
 * second row at 1280: 429) reads "Hands-free: ✓ run ✓ timeline", each one's full words leading its hover. */
export function HandsFreeMarker({ s, short = false }: { s: Store; short?: boolean }) {
  const h = s.view.achievements.hands_free;
  if (!h) return null;
  const mark = (scope: 'run' | 'timeline', ended: HandStep | null, name: string, full: string, why: string) => (
    <span class={`hands-free is-${scope}${ended ? ' is-ended' : ''}`} data-testid={`hands-free-${scope}`} data-ended={ended?.what} {...tip(short ? `${full}. ${why}` : why)}>
      {ended ? '✗' : '✓'} {short ? name : full}
    </span>
  );
  const run = h.run_ended;
  const timeline = h.timeline_ended;
  return (
    <span class="hands-free-marker" data-testid="hands-free">
      {short && <span class="muted"><PanelLine id="achievements.hands_free_short" /></span>}
      {mark(
        'run',
        run,
        panelText('achievements.hands_free_short_run'),
        run ? panelText('achievements.hands_free_run_ended') : panelText('achievements.hands_free_run', { days: daysText(h.days) }),
        run ? panelText('achievements.run_ended_why', { what: panelText(HAND_TEXT[run.what]), day: run.day }) : panelText(HANDS_FREE_RULE.run),
      )}
      {h.timeline &&
        mark(
          'timeline',
          timeline,
          panelText('achievements.hands_free_short_timeline'),
          timeline ? panelText('achievements.hands_free_timeline_ended') : panelText('achievements.hands_free_timeline'),
          timeline ? panelText('achievements.timeline_ended_why', { what: panelText(HAND_TEXT[timeline.what]), run: timeline.run, day: timeline.day }) : panelText(HANDS_FREE_RULE.timeline),
        )}
    </span>
  );
}

export function Achievements({ s }: { s: Store }) {
  const g = s.view.achievements;
  const shown = g.rows.filter((r) => r.visible);
  const hidden = g.rows.length - shown.length;
  const all = g.rows.flatMap((r) => r.entries);
  const missing = g.missing_allowed === 1 ? panelText('achievements.missing_one') : panelText('achievements.missing', { count: g.missing_allowed });
  return (
    <div class="panel" data-panel="achievements">
      <PanelHeader
        title="Achievements"
        help="achievements.intro"
        chip={
          <span data-testid="achievements-count">
            {all.filter((a) => a.earned).length}/{all.length}
          </span>
        }
        chipTip={panelText('achievements.earned')}
      />
      {/* The rules (415: a body paragraph, panels.json rows). */}
      <p class="muted intro" data-testid="achievements-rule">
        <PanelLine id="achievements.rule" vars={{ missing }} />
      </p>
      <HandsFreeMarker s={s} />
      {shown.map((row) => (
        <section
          key={row.id}
          class={`badge-group achievement-row${row.paid ? ' is-paid' : ''}${row.hands_free ? ` hands-free-row is-${row.hands_free}` : ''}`}
          data-row={row.id}
          data-testid="achievement-row"
        >
          <h3>
            {row.name} <span class="muted">· {row.stage}</span>{' '}
            <span class={row.paid ? 'ok' : 'muted'}>
              {row.earned}/{row.entries.length}
              {row.paid ? ` ${panelText('achievements.reward_earned')}` : ` ${panelText('achievements.needed', { count: row.needed })}`}
            </span>
          </h3>
          <div class={`row-reward${row.paid ? ' is-paid' : ''}`}>
            {row.paid ? '✓ ' : ''}Reward: {row.reward}
          </div>
          {row.hands_free && (
            <p class="muted hands-free-rule">
              <PanelLine id={HANDS_FREE_RULE[row.hands_free]} />
            </p>
          )}
          <div class="badges badges-row">
            {row.entries.map((a) => (
              <div
                key={a.id}
                class={`badge ${a.earned ? 'is-earned' : 'is-unearned'}`}
                data-achievement={a.id}
                data-testid="badge"
              >
                <span class="badge-medal" role="img" aria-label={a.earned ? 'Earned' : panelText('achievements.not_earned')}>
                  {a.earned ? '★' : '☆'}
                </span>
                <div class="badge-name">{a.name}</div>
                <div class="badge-desc">{a.description}</div>
                <AchievementProgress a={a} />
              </div>
            ))}
          </div>
        </section>
      ))}
      {hidden > 0 && (
        <p class="muted" data-testid="achievements-hidden">
          {shown.length === 0
            ? panelText('achievements.hidden_act2', { count: hidden, rows_open: hidden === 1 ? panelText('achievements.hidden_one') : panelText('achievements.hidden_many') })
            : panelText('achievements.hidden_more', { count: hidden, rows_open: hidden === 1 ? panelText('achievements.row_opens') : panelText('achievements.rows_open') })}
          {shown.length > 0 && g.rows.some((r) => !r.visible && !r.hands_free) && ` ${panelText('achievements.hidden_next', { needed: g.reveal_after })}`}
        </p>
      )}
      <WaveAchievements s={s} />
    </div>
  );
}

/** The wave achievements (290): apart from the grid's rows, each a permanent reward for
 * beating an arrival wave the first time in any timeline. "??" until the arrival has been
 * seen; Cheats on shows them as a player sees them once seen, unmarked (Matt, Dec 14). */
function WaveAchievements({ s }: { s: Store }) {
  const g = s.view.achievements;
  const known = g.waves_known || s.cheatsEnabled;
  return (
    <section class="badge-group achievement-row" data-testid="wave-achievements">
      <h3><PanelLine id="achievements.arrival_waves" vars={{ earned: <span class="muted"><PanelLine id="achievements.waves" vars={{ earned: g.waves.filter((w) => w.earned).length, total: g.waves.length }} /></span> }} />
      </h3>
      <div class="badges badges-row">
        {g.waves.map((w) => (
          <div
            key={w.id}
            class={`badge ${w.earned ? 'is-earned' : 'is-unearned'}`}
            data-wave-achievement={w.id}
          >
            <span class="badge-medal" role="img" aria-label={w.earned ? 'Earned' : panelText('achievements.not_earned')}>
              {w.earned ? '★' : '☆'}
            </span>
            <div class="badge-name">{known ? w.name : '??'}</div>
            <div class="badge-desc">{known ? w.description : '??'}</div>
            {known && <EffectGroups v={s.view} groups={w.lines} />}
          </div>
        ))}
      </div>
    </section>
  );
}
