// An act scene's slide, full screen (docs/rulings/story-ui.md, *Act scenes*): one painting
// with a few lines in a band at its foot over a dark fade, or an act's card (its painting
// and title, nothing else). A click, Enter or Space reads on; Esc skips the scene's slides
// to its objective modal (the story modal, StoryModal.tsx). A big beat's last slide has a Pause
// button (475). The clock is held as for any story page (store.ts `openStory`). A slide whose
// painting is missing shows a plain dark slide.

import { useEffect, useRef } from 'preact/hooks';
import type { Frame, SlideView } from '../engine';
import { justMoved, nextStoryPage, skipScene } from '../store';
import { paragraphsOf } from '../story';
import { scenePanel } from './art';
import { onPopupPause, PanelLine, PopupPause } from './common';

/** A crop's CSS: the painting scaled about its focus point. */
function frameStyle(f: Frame): Record<string, string> {
  return { '--sx': `${f.x}%`, '--sy': `${f.y}%`, '--sz': String(f.zoom / 100) };
}

/** `ends`: the scene's last page (a big beat's last slide; an act scene ends on its objective
 * modal instead), so it offers Pause (475). */
export function Scene({ slide, scene, ends }: { slide: SlideView; scene: string; ends: boolean }) {
  const box = useRef<HTMLDivElement>(null);
  useEffect(() => box.current?.focus(), [slide]);
  // The scene holds the game, so its keys are its own: taken before the page's (Space
  // would toggle the pause under it).
  useEffect(() => {
    const onKey = (e: KeyboardEvent) => {
      if (e.ctrlKey || e.altKey || e.metaKey) return;
      if (e.key === 'Escape') {
        e.preventDefault();
        e.stopImmediatePropagation();
        if (!e.repeat) skipScene();
      } else if (e.key === 'Enter' || e.key === ' ') {
        // On its Pause button the key is that button's: the browser presses it.
        if (onPopupPause(e)) {
          e.stopImmediatePropagation();
          if (e.repeat || justMoved()) e.preventDefault();
          return;
        }
        e.preventDefault();
        e.stopImmediatePropagation();
        if (!e.repeat && !justMoved()) nextStoryPage();
      }
    };
    window.addEventListener('keydown', onKey, true);
    return () => window.removeEventListener('keydown', onKey, true);
  }, []);
  const src = scenePanel(slide.image);
  const pan = slide.pan;
  const style = pan
    ? { ...prefix(frameStyle(pan[0]), 'from'), ...prefix(frameStyle(pan[1]), 'to') }
    : slide.view
      ? frameStyle(slide.view)
      : undefined;
  return (
    <div
      key={`${scene}:${slide.id}`}
      ref={box}
      tabIndex={-1}
      class={`scene${slide.card ? ' scene-card' : ''}${src ? '' : ' scene-dark'}`}
      role="dialog"
      aria-label={slide.card ? slide.title : 'Scene'}
      data-testid="scene"
      data-scene={scene}
      data-slide={slide.id}
      onClick={(e) => (e.detail > 0 && justMoved() ? undefined : nextStoryPage())}
    >
      {src && <img class={`scene-art${pan ? ' scene-pan' : ''}`} src={src} alt="" draggable={false} style={style} />}
      {slide.card ? (
        <h1 class="scene-title" data-testid="scene-title">
          {slide.title}
        </h1>
      ) : (
        <div class="scene-band">
          {paragraphsOf(slide.text).map((t, i) => (
            <p key={i} class="scene-text" data-testid="scene-text">
              {t}
            </p>
          ))}
        </div>
      )}
      {ends && <PopupPause onPause={() => nextStoryPage(true)} />}
      <span class="scene-keys" aria-hidden="true"><PanelLine id="scene.skip" /></span>
    </div>
  );
}

/** A crop's custom properties renamed for one end of a pan (`--from-sx`, `--to-sz`). */
function prefix(s: Record<string, string>, end: string): Record<string, string> {
  return Object.fromEntries(Object.entries(s).map(([k, v]) => [`--${end}-${k.slice(2)}`, v]));
}
