// The splash screen (632, Matt, Dec 31): what a visit opens on, over one painting
// (SplashBackground.tsx), the slot last played loading behind it with its clock not started. The
// title at the upper left, then Continue, the three slots, Settings, About and "Skip splash
// screen". New game, in an empty slot, opens the mode view. Settings and About are the Menu's own,
// less what needs a game. No rules here: the slots are store.ts's (`slotsView`).

import { useRef, useState } from 'preact/hooks';
import { MODES, activeSlot, lastSlot, type Mode } from '../save';
import { deleteSlot, playSlot, setNotice, slotsView, startNewGame, type SlotView, type Store } from '../store';
import type { Slot } from '../storageKeys';
import { panelText } from '../panelText';
import { PanelLine } from './common';
import { HelpLayer } from './HelpCard';
import { About } from './Menu';
import { SharedSettings, SkipSplash } from './Settings';
import { SplashBackground } from './SplashBackground';

type Page = 'home' | 'settings' | 'about' | { newGame: Slot };

const modeName = (m: Mode) => panelText(`mode.${m}`);

export function Splash({ s }: { s: Store }) {
  const [page, setPage] = useState<Page>('home');
  const home = () => setPage('home');
  const menu = useRef<HTMLDivElement>(null);
  return (
    <div class="splash" data-testid="splash" data-started={s.started ? '1' : '0'}>
      <SplashBackground menu={menu} />
      <div class="splash-scroll" ref={menu}>
        <h1 class="splash-title">
          Helium <span>Hustle</span>
        </h1>
        {s.notice && (
          <p id="notice" class="notice splash-notice">
            {s.notice}{' '}
            <button type="button" class="tiny" onClick={() => setNotice(null)}>
              ×
            </button>
          </p>
        )}
        {page === 'home' ? (
          <Home s={s} open={setPage} />
        ) : typeof page === 'object' ? (
          <ModeView slot={page.newGame} back={home} />
        ) : (
          <div class="splash-panel" data-testid={`splash-${page}`}>
            <h2>
              {page === 'settings' ? <PanelLine id="splash.settings" /> : <PanelLine id="splash.about" />}
            </h2>
            {page === 'settings' ? <SharedSettings s={s} /> : <About />}
            <Back go={home} />
          </div>
        )}
      </div>
      <HelpLayer v={s.view} />
    </div>
  );
}

function Back({ go }: { go: () => void }) {
  return (
    <p class="splash-back">
      <button type="button" data-testid="splash-back" onClick={go}>
        <PanelLine id="splash.back" />
      </button>
    </p>
  );
}

function Home({ s, open }: { s: Store; open: (p: Page) => void }) {
  const [deleting, setDeleting] = useState<Slot | null>(null);
  const slots = slotsView();
  const held = (slot: Slot) => slots.find((x) => x.slot === slot && !x.empty);
  // 638: this page's slot may have been emptied as it loaded (a game this build can't read).
  const last = held(activeSlot()) ?? held(lastSlot());
  return (
    <div class="splash-home">
      {last && (
        <button type="button" class="splash-continue" data-testid="splash-continue" disabled={!s.started} onClick={() => playSlot(last.slot)}>
          <b>
            <PanelLine id="splash.continue" />
          </b>
          <span data-testid="splash-continue-line">{line(last)}</span>
        </button>
      )}
      <ul class="splash-slots">
        {slots.map((x) => (
          <li key={x.slot} class={`splash-slot${x.empty ? ' is-empty' : ''}`} data-slot={x.slot} data-empty={x.empty ? '1' : '0'}>
            <div class="splash-slot-row">
              <span class="splash-slot-name">
                <PanelLine id="splash.slot" vars={{ slot: String(x.slot) }} />
              </span>
              {x.empty ? (
                <>
                  <span class="splash-slot-text">
                    <PanelLine id="splash.empty" />
                  </span>
                  <button type="button" data-testid={`slot-new-${x.slot}`} disabled={!s.started} onClick={() => open({ newGame: x.slot })}>
                    <PanelLine id="splash.new_game" />
                  </button>
                </>
              ) : (
                <>
                  <span class="splash-slot-text">
                    <span>{line(x)}</span>
                    {x.playedAt !== null && (
                      <small>
                        <PanelLine id="splash.played" vars={{ when: playedText(x.playedAt) }} />
                      </small>
                    )}
                  </span>
                  <button type="button" data-testid={`slot-play-${x.slot}`} disabled={!s.started} onClick={() => playSlot(x.slot)}>
                    <PanelLine id="splash.play" />
                  </button>
                  <button type="button" data-testid={`slot-delete-${x.slot}`} disabled={!s.started} onClick={() => setDeleting(x.slot)}>
                    <PanelLine id="splash.delete" />
                  </button>
                </>
              )}
            </div>
            {deleting === x.slot && !x.empty && (
              <div class="confirm splash-confirm">
                <span>
                  <PanelLine id="splash.delete_confirm" vars={{ slot: String(x.slot) }} />
                </span>
                <button
                  type="button"
                  class="danger"
                  data-testid="slot-delete-confirm"
                  onClick={() => {
                    setDeleting(null);
                    void deleteSlot(x.slot);
                  }}
                >
                  <PanelLine id="splash.delete" />
                </button>
                <button type="button" onClick={() => setDeleting(null)}>
                  <PanelLine id="splash.cancel" />
                </button>
              </div>
            )}
          </li>
        ))}
      </ul>
      <p class="splash-foot">
        <button type="button" data-testid="splash-open-settings" disabled={!s.started} onClick={() => open('settings')}>
          <PanelLine id="splash.settings" />
        </button>
        <button type="button" data-testid="splash-open-about" onClick={() => open('about')}>
          <PanelLine id="splash.about" />
        </button>
        <SkipSplash s={s} />
      </p>
    </div>
  );
}

/** "Programmer · Timeline 2, 2164 · Run 5". */
function line(x: SlotView): string {
  return `${modeName(x.mode)} · ${x.progress ?? panelText('splash.older')}`;
}

function playedText(at: number): string {
  return new Date(at).toLocaleString('en-US', { month: 'short', day: 'numeric', year: 'numeric', hour: 'numeric', minute: '2-digit' });
}

/** New game: the four modes (docs/rulings/ui-options.md). Only Programmer is built, so it is picked
 * and the other three are faded. */
function ModeView({ slot, back }: { slot: Slot; back: () => void }) {
  return (
    <div class="splash-modes" data-testid="mode-view">
      <h2>
        <PanelLine id="mode.title" />
      </h2>
      <div class="splash-mode-cards" role="radiogroup" aria-label={panelText('mode.title')}>
        {MODES.map((m) => {
          const on = m === 'programmer';
          return (
            <button type="button" key={m} role="radio" class="splash-mode" data-mode={m} aria-checked={on} disabled={!on}>
              <b>{modeName(m)}</b>
              <span>
                <PanelLine id={`mode.${m}_text`} />
              </span>
            </button>
          );
        })}
      </div>
      <p class="splash-back">
        <button type="button" class="big go" data-testid="mode-start" onClick={() => startNewGame(slot, 'programmer')}>
          <PanelLine id="mode.start" />
        </button>
        <button type="button" data-testid="splash-back" onClick={back}>
          <PanelLine id="splash.back" />
        </button>
      </p>
    </div>
  );
}
