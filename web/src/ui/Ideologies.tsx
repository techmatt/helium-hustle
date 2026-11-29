// The Ideologies panel: one card an axis, its rank, modifier and progress to the next rank.
// Shows what the view has.

import { capitalize, num, signed } from '../format';
import type { Store } from '../store';
import { Bar, modText } from './common';
import { emblemArt } from './cardArt';
import { Chip } from './icons';

export function Ideologies({ s }: { s: Store }) {
  const v = s.view;
  return (
    <div class="panel" data-panel="ideologies">
      <h2>Ideologies</h2>
      <p class="muted">
        Fund commands push one axis up and the other two down; using an axis's boredom tool nudges it up a little.
        Each whole rank raises the axis's modifier ×m (1.1 a rank): its tagged buildings cost ÷m and its boredom
        tool works ×m. Rank 5 is a major rank: Humanist gets its own change there.
        Rank 5 on any axis completes Friends in High Places and opens that faction's global project.
        Scores carry into the next run, fading over the years away.
      </p>
      {v.ideology.map((a) => {
        const lo = Number(a.rank_score);
        const hi = Number(a.next_rank_score);
        const sc = Math.abs(Number(a.score));
        // Below rank 1 either way the rank is 0: the score's sign says which way it heads.
        const down = Number(a.score) < 0;
        // Each axis a bold card (117): its emblem fills the left edge (a 160 px slot: the
        // axis's painted emblem, 119, or its chip with none), its name centered in its color,
        // a large rank numeral, and a full-width rank bar.
        const emblem = emblemArt(a.axis);
        return (
          <div class={`axis axis-tone-${a.axis}`} key={a.axis} data-axis={a.axis}>
            <div class="axis-emblem" data-testid={`axis-emblem-${a.axis}`}>
              {emblem ? (
                <img class="axis-emblem-art" src={emblem} alt={capitalize(a.axis)} title={capitalize(a.axis)} />
              ) : (
                <Chip id={a.axis} title={capitalize(a.axis)} size={112} />
              )}
            </div>
            <div class="axis-body">
              <h3 class={`axis-name axis-${a.axis}`}>{capitalize(a.axis)}</h3>
              <div class="axis-rank">
                <span class="axis-rank-label">Rank</span>
                <span class={`axis-rank-num axis-${a.axis}`}>{signed(a.rank)}</span>
                <span class="axis-mod" data-testid={`axis-mod-${a.axis}`} title="This axis's modifier now: its tagged buildings cost ÷ this, its boredom tool works × this">
                  {modText(a.modifier)}
                </span>
              </div>
              <Bar
                frac={(sc - lo) / (hi - lo)}
                tone={down ? 'red' : 'green'}
                label={`score ${signed(a.score)} · next rank at ${down ? '−' : ''}${num(a.next_rank_score)}`}
              />
              <div class="axis-best muted">Career best rank: {v.career.max_ideology_ranks[a.axis] ?? 0}</div>
            </div>
          </div>
        );
      })}
    </div>
  );
}
