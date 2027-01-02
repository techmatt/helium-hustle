// Act 3's own look (665, Matt): a hexagon in its own color (`--act3`, style.css), so that neither the
// shape nor the color alone marks a thing as Act 3's. A whole Earth Tech node of Act 3's takes the
// hexagon as its socket (EarthTechNode.tsx, the engine's `act3`); `Act3Mark` is the same look small, beside the
// name of anything Act 3's that has no socket of its own.

/** A pointy-topped hexagon around 0, 0, its corners `r` away, as a path. */
export const hexagon = (r: number) =>
  `${[0, 1, 2, 3, 4, 5].map((i) => `${i ? 'L' : 'M'} ${(r * Math.sin((i * Math.PI) / 3)).toFixed(2)} ${(-r * Math.cos((i * Math.PI) / 3)).toFixed(2)}`).join(' ')} Z`;

/** The small mark, a line's text high. */
export function Act3Mark() {
  return (
    <svg class="act3-mark" viewBox="-14 -14 28 28" aria-hidden="true">
      <path d={hexagon(11.5)} />
      <circle r="4" />
    </svg>
  );
}
