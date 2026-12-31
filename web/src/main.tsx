// Entry: load the engine, render (the splash screen, or nothing yet), load the game behind it.

import '@fontsource/rajdhani/600.css';
import '@fontsource/rajdhani/700.css';
import '@fontsource/ibm-plex-sans/400.css';
import '@fontsource/ibm-plex-sans/400-italic.css';
import '@fontsource/ibm-plex-sans/600.css';
import '@fontsource/ibm-plex-mono/400.css';
// 399: Text mode's comments (387, `.syn-comment`) are italic.
import '@fontsource/ibm-plex-mono/400-italic.css';
import '@fontsource/ibm-plex-mono/600.css';
import { render } from 'preact';
import { installDebugHook } from './debugHook';
import { loadEngine } from './engine';
import { start } from './store';
import { Root } from './ui/Root';

/** Lays out, hidden, a glyph none of the page's fonts has, so the browser's one search of the
 * system fonts happens here, under the boot line while the engine compiles, not at a
 * glyph's first use in play. 329: the first such glyph a page drew cost ~420 ms there (a
 * first switch to Blocks mode, ⇤; 257's Projects, ◆), every later one ~0 ms. */
function warmFallbackFonts(): void {
  const s = document.createElement('span');
  s.textContent = '⇤';
  s.setAttribute('aria-hidden', 'true');
  s.style.cssText = 'position:absolute;visibility:hidden;font-family:var(--font-body)';
  document.body.appendChild(s);
  void s.offsetWidth;
  s.remove();
}

async function main(): Promise<void> {
  const engine = loadEngine();
  warmFallbackFonts();
  await engine;
  installDebugHook();
  // The boot line goes: left under the app, a page scrolled into view (a focused control
  // near the bottom) showed "Loading…" below the status bar and cut the title. `Root` draws its
  // own until there is something to show.
  document.getElementById('boot')?.remove();
  render(<Root />, document.getElementById('app')!);
  // 398: async, the save's actions are read back from IndexedDB.
  await start();
}

main().catch((e) => {
  const p = document.getElementById('boot') ?? document.body.appendChild(document.createElement('p'));
  p.textContent = `Engine failed to load: ${e}`;
});
