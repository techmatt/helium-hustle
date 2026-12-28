// The developer switch (372, Matt: what he sees in the Menu's Settings is only what he asked
// for or needs for play). `?dev` in the page's URL shows Settings' Developer section and the
// developer-only New game from… checkpoints, and a battle's `result` code (528); without it they are not drawn. The page's
// browser scripts open it with `?dev` (web/scripts/cdp.mjs, `pageUrl`), so their checks
// still reach those tools. A display switch only: nothing in the game reads it.

export const DEV = typeof location !== 'undefined' && new URLSearchParams(location.search).has('dev');
