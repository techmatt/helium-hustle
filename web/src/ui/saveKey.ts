// Whether a key press is Ctrl+S (Cmd+S), the Library's save (402; Library.tsx). The letter
// decides (429): Dvorak's Ctrl+O sits on the physical S key (`code` "KeyS", `key` "o") and
// must not save. The key's place (`code`) counts only when its letter is no Latin one, so a
// Cyrillic or Greek layout's S key (`key` "ы", "σ") still saves. Unit-checked in
// scripts/unit.mjs.

export function isSaveKey(e: { key: string; code: string; ctrlKey: boolean; metaKey: boolean; altKey: boolean; shiftKey: boolean }): boolean {
  if (!(e.ctrlKey || e.metaKey) || e.altKey || e.shiftKey) return false;
  const key = e.key.toLowerCase();
  return /^[a-z]$/.test(key) ? key === 's' : e.code === 'KeyS';
}
