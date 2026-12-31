// The Menu (396, Matt, Dec 18; Options before it): the left nav's last tile, three tabs, and Title
// screen (632), which saves the game and goes back to the splash screen.
// Saves (Saves.tsx): the slot's checkpoints, "New game from…" and
// the files. Settings (Settings.tsx): what Options held, and Wipe everything. About (the splash
// screen shows it too): the
// version, the rules revision, the build stamp (407: date, time and commit, from
// vite.config.ts) and the keyboard shortcuts the page has. The tab last open
// stays open while the page lives.

import { useState } from 'preact/hooks';
import { engine } from '../engine';
import { toTitle, type Store } from '../store';
import { PanelHeader, PanelLine } from './common';
import { Saves } from './Saves';
import { Settings } from './Settings';

const TABS = [
  { id: 'saves', name: 'Saves' },
  { id: 'settings', name: 'Settings' },
  { id: 'about', name: 'About' },
] as const;
type Tab = (typeof TABS)[number]['id'];

let lastTab: Tab = 'saves';

export function Menu({ s }: { s: Store }) {
  const [tab, setTab] = useState<Tab>(lastTab);
  const pick = (t: Tab) => {
    lastTab = t;
    setTab(t);
  };
  return (
    <div class="panel menu" data-panel="menu" data-menu-tab={tab}>
      <PanelHeader title="Menu" />
      <div class="menu-head">
      <div class="mode-toggle menu-tabs" role="tablist" aria-label="Menu">
        {TABS.map((t) => (
          <button type="button" key={t.id} role="tab" data-testid={`menu-tab-${t.id}`} aria-selected={tab === t.id} class={tab === t.id ? 'active' : ''} onClick={() => pick(t.id)}>
            {t.name}
          </button>
        ))}
      </div>
      <button type="button" data-testid="title-screen" onClick={() => void toTitle()}>
        <PanelLine id="menu.title_screen" />
      </button>
      </div>
      <div class="menu-body" role="tabpanel">
        {tab === 'saves' ? <Saves s={s} /> : tab === 'settings' ? <Settings s={s} /> : <About />}
      </div>
    </div>
  );
}

/** The page's keyboard shortcuts, each with its row of content/panels.json, in the order
 * shown. A new shortcut adds its row there and its entry here. */
const KEYS = [
  { id: 'pause', text: 'menu.key_pause', keys: ['Space'] },
  { id: 'speed', text: 'menu.key_speed', keys: ['1', '2', '3', '4', '5'] },
  { id: 'close', text: 'menu.key_close', keys: ['Esc'] },
  { id: 'read', text: 'menu.key_read', keys: ['Enter'] },
  { id: 'complete', text: 'menu.key_complete', keys: ['Tab'] },
  { id: 'indent', text: 'menu.key_indent', keys: ['Tab', 'Shift+Tab'] },
  { id: 'save', text: 'menu.key_save', keys: ['Ctrl+S'] },
  { id: 'undo', text: 'menu.key_undo', keys: ['Ctrl+Z'] },
  { id: 'talent', text: 'menu.key_talent', keys: ['Enter', 'Delete', '←', '→'] },
] as const;

export function About() {
  return (
    <div class="menu-about" data-testid="menu-about">
      <p data-testid="about-version">
        <PanelLine id="menu.about_version" vars={{ version: engine.version(), revision: String(engine.rulesRevision()) }} />
      </p>
      <p class="small" data-testid="about-build">
        <PanelLine id="menu.about_build" vars={{ stamp: __HH_BUILD__ }} />
      </p>
      <h3><PanelLine id="menu.shortcuts" /></h3>
      <table class="menu-keys">
        <tbody>
          {KEYS.map((k) => (
            <tr key={k.id}>
              <th scope="row">
                {k.keys.map((x, i) => (
                  <>
                    {i > 0 && ' '}
                    <kbd>{x}</kbd>
                  </>
                ))}
              </th>
              <td>
                <PanelLine id={k.text} />
              </td>
            </tr>
          ))}
        </tbody>
      </table>
    </div>
  );
}
