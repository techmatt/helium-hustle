// A verb whose target names several things (420: `focus industry, society`; the view's
// `multi`). The line's `target` holds their values with a comma between, in the choices'
// own order, as the engine writes it. Pure, for the unit checks.

const SEP = ',';

/** The values a multi target names (none for an empty one). */
export function multiValues(target: string | null | undefined): string[] {
  return target ? target.split(SEP).filter((x) => x !== '') : [];
}

/** (424) Names as a sentence lists them: "A", "A and B", "A, B and C". */
export function listed(names: string[]): string {
  return names.length < 2 ? names.join('') : `${names.slice(0, -1).join(', ')} and ${names[names.length - 1]}`;
}

/** `target` with `value` switched on or off: the named values in `order` (one the list
 * lacks stays, last), or null when that would leave none named (the line needs one). */
export function toggleMulti(order: string[], target: string | null | undefined, value: string): string | null {
  const now = multiValues(target);
  const next = now.includes(value) ? now.filter((x) => x !== value) : [...now, value];
  if (next.length === 0) return null;
  const known = order.filter((x) => next.includes(x));
  const rest = next.filter((x) => !order.includes(x));
  return [...known, ...rest].join(SEP);
}
