# 234: Act 2 fixes (227's deferred rows)

Rules revision 73. Matt's calls (Dec 3) and 227's picks; findings rows 192-198 in
[docs/qa-findings.md](../../../docs/qa-findings.md).

## The debug run (`check.mjs`, 2026-12-04 3:00am)

From 2.1's new saved checkpoint, against `vite preview`; all five checks ok:

| Check | Read | Shot |
|---|---|---|
| Status bar in Act 2 | "2120, day 2" (calendar strip 2120) | `shots/01-status-bar-2120.png` |
| Funnel stepped while paused | "0.0/day" → "0.11/day" at once | `shots/02-funnel-up-paused.png` |
| First Contact after a jump | 100-day jumps, boredom held at 0: the jump stopped after 88 days, on "2160, day 1", its slides up | `shots/03-first-contact.png` |
| Arrival's eve rates | 0 of 10 rate cells "—" (they were all "—") | `shots/04-arrival-eve-rates.png` |
| Forced retirement on the eve | run summary → arrival → the fall's six slides → timeline summary | `shots/05`-`07` |

The jumps also stopped at the 2140 Forum scene (after 74 days), and on story pages and run
summaries as before.

## Notes

- **A scout wave inside a retirement's gap** still shows when the next run starts (the gap is
  years off screen): the first check run, 365-day jumps with boredom set to 0 only between
  them, retired in 2159 and showed First Contact in 2164. That is the gap's rule, not the
  chunk's; `check.mjs` holds boredom with 100-day jumps.
- **The run summary's "ended on"** still dates the run ("Run 7 ended on Year 8, day 234")
  while the status bar behind it shows the calendar ("2199, day 365"): Matt's call named the
  status bar only.
- **Sim pins moved without play changing:** `Career.invested` left the state (now
  `Timeline.invested`, empty in Act 1), so Act 1 games that Fund (author, handsoff) serialize
  differently. The golden game's fingerprint did not move.

## Script

`HH_URL=http://localhost:<port>/ node ../experiments/results/234_act2_fixes/check.mjs` from
`web/` (~2 min); output in `out/234_act2_fixes/check/`.
