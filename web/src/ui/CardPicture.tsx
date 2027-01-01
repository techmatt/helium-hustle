// The picture at the top of a new system's card (603, Matt; docs/rulings/story-ui.md, *A card for
// each new system*): the page's nav button and the one thing to look at there, sharp, everything
// around them blurred (`.cardpic-soft`). What it points at is the event's `shows`
// (content/events.json); it is drawn from the game's own pieces, so it follows the theme.
// It is a picture: inert, one label for a screen reader, and no live number, so nothing in it
// changes while the popup is open.

import type { ComponentChildren } from 'preact';
import { useState } from 'preact/hooks';
import type { ShowsView, View } from '../engine';
import { panelText } from '../panelText';
import { Portrait, adversaryName, toneOf } from './adversaryLook';
import { AdvStatus } from './common';
import { projectArt } from './cardArt';
import { CortexMiddle } from './CortexMiddle';
import { EmblemDisc, color as trackColor } from './EarthTechNode';
import { Chip, NavIcon } from './icons';
import { pictureTiles, type PictureTiles } from './navSlots';
import { capitalize } from '../format';

/** The factions, in the Ideologies view's order. */
const AXES = ['nationalist', 'humanist', 'rationalist'];

/** `count` words of the filler from its word `from` on, wrapping round: it is only ever blurred. */
function filler(from: number, count: number): string {
  const words = panelText('story.card_filler').split(' ');
  return Array.from({ length: count }, (_, i) => words[(from + i) % words.length]).join(' ');
}

const Soft = ({ children, block = false }: { children: ComponentChildren; block?: boolean }) =>
  block ? <div class="cardpic-soft">{children}</div> : <span class="cardpic-soft">{children}</span>;

export function CardPicture({ v, shows }: { v: View; shows: ShowsView }) {
  // The tiles as the popup opened.
  const [nav] = useState(() => pictureTiles(v.nav, shows.panel));
  const page = pagePiece(v, shows);
  return (
    <div class="cardpic" role="img" aria-label={panelText('story.card_picture', { page: nav.name })} data-testid="card-picture" data-shows={shows.panel}>
      <div class="cardpic-in" inert>
        <NavPiece nav={nav} whole={!page} />
        {page && <div class={`cardpic-page cardpic-${shows.panel}`}>{page}</div>}
      </div>
    </div>
  );
}

/** The nav around the page's button, in its real two columns: the button's own whole and a sliver
 * of the other beside it, or both `whole` when the picture is the nav alone. */
function NavPiece({ nav, whole }: { nav: PictureTiles; whole: boolean }) {
  return (
    <div class={`cardpic-nav${whole ? ' cardpic-nav-whole' : nav.right ? ' cardpic-nav-right' : ''}`}>
      <div class="nav-grid">
        {nav.tiles.map((t) => (
          <button type="button" key={t.id} tabIndex={-1} class={`nav-tile ${t.id === nav.id ? 'active' : 'cardpic-soft'}`}>
            <NavIcon id={t.id} />
            <span class="nav-name">{t.name}</span>
          </button>
        ))}
      </div>
    </div>
  );
}

/** The page's piece beside the nav; none for Space's, whose page opens as the card closes. */
function pagePiece(v: View, shows: ShowsView): ComponentChildren {
  if (shows.adversary) return <AdversaryPiece id={shows.adversary} />;
  if (shows.tracks.length > 0) return <TracksPiece tracks={shows.tracks} />;
  if (shows.panel === 'ideologies') return <FactionsPiece />;
  if (shows.panel === 'cortex' && v.cortex) return <CortexMiddle nodes={v.cortex.nodes} />;
  if (shows.ship) return <ShipsPiece ship={shows.ship} />;
  if (shows.panel === 'retirement') return <CarriesPiece />;
  return null;
}

/** Any adversary's card, from its portrait, name and color. */
function AdversaryPiece({ id }: { id: string }) {
  return (
    <div class="adv-card" style={toneOf(id)}>
      <Portrait id={id} />
      <div class="adv-body">
        <div class="adv-head">
          <span class="adv-name">{adversaryName(id)}</span>
          <Soft>
            <AdvStatus active />
          </Soft>
        </div>
        <Soft block>
          <p class="adv-line">{filler(0, 9)}</p>
          <p>{filler(9, 7)}</p>
          <p>{filler(16, 14)}</p>
        </Soft>
      </div>
    </div>
  );
}

/** The Projects page's Ships heading and a class's card under it. */
function ShipsPiece({ ship }: { ship: NonNullable<ShowsView['ship']> }) {
  return (
    <section class="fold fold-dark">
      <div class="fold-head cardpic-name">{panelText('projects.group_ships')}</div>
      <div class="fold-body">
        <div class="card project">
          <h3 class="cardpic-name">{ship.name}</h3>
          <div class="card-body">
            <img class="card-art" src={projectArt(ship.id)} alt="" width={96} height={96} draggable={false} />
            <div class="card-text">
              <Soft block>
                <p>{filler(0, 8)}</p>
                <p>{filler(8, 10)}</p>
              </Soft>
            </div>
          </div>
        </div>
      </div>
    </section>
  );
}

/** The Retirement page's What carries over. */
function CarriesPiece() {
  return (
    <section class="fold card ret-card">
      <div class="fold-head cardpic-name">{panelText('retirement.what_carries')}</div>
      <div class="fold-body">
        <Soft block>
          <ul class="carries-over">
            {[0, 1, 2, 3, 4, 5].map((i) => (
              <li key={i}>{filler(i * 5, 2 + (i % 3))}</li>
            ))}
          </ul>
        </Soft>
      </div>
    </section>
  );
}

function FactionsPiece() {
  return (
    <div class="ideo-cols">
      {AXES.map((a, i) => (
        <div key={a} class={`ideo-col axis-tone-${a}`}>
          <h3 class={`ideo-col-name axis-${a}`}>
            <Soft>
              <Chip id={a} title="" />
            </Soft>
            {capitalize(a)}
          </h3>
          <Soft block>
            <div class="ideo-col-score">{filler(i * 5, 3)}</div>
            <p>{filler(3 + i * 7, 8)}</p>
          </Soft>
        </div>
      ))}
    </div>
  );
}

/** Earth Tech's tracks: the names the card is about; a card about one track keeps its emblem too. */
function TracksPiece({ tracks }: { tracks: ShowsView['tracks'] }) {
  const alone = tracks.filter((t) => t.sharp).length === 1;
  return (
    <div class="et-view">
      {tracks.map((t, i) => (
        <div key={t.id} class="et-row" style={{ '--cat': trackColor(t.id) }}>
          <div class="et-label">
            <span class={`et-emblem${t.sharp && alone ? '' : ' cardpic-soft'}`}>
              <EmblemDisc id={t.id} size={34} />
            </span>
            <span class={`et-name${t.sharp ? '' : ' cardpic-soft'}`}>{t.name}</span>
          </div>
          <div class="cardpic-soft cardpic-chain">
            {[0, 1, 2, 3].map((k) => (
              <span key={k} class="et-emblem">
                <EmblemDisc id={k <= (i + 1) % 3 ? t.id : 'lock'} tone={t.id} size={34} />
              </span>
            ))}
          </div>
        </div>
      ))}
    </div>
  );
}
