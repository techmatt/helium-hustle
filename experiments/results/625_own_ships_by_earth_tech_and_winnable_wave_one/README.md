# 625: ships follow Earth Tech, and timeline 1's first wave can be won

A snapshot on revision 280 (commit 1463a39e), not a calibration: nothing was tuned from it. Seeds 8879-8974, 96 careers a
tier, each `timelines --timelines 2 --player TIER --ideology nationalist --json`, read by `read.py`. Means; the standard
error of a strength is about 1.

| Tier | Timeline | Strength at the arrival | Own ships' part | Earth's yards alone | Added by launches and projects | Own ships | Against wave 1 (mean, best) | Careers by waves won |
|---|---|---|---|---|---|---|---|---|
| Casual | 1 | 91 | 5 | 61 | 25 | 0.5 | 0.50, 0.77 | none 96 |
| Casual | 2 | 122 | 11 | 69 | 42 | 1.3 | 0.71, 1.00 | none 96 |
| Medium | 1 | 132 | 30 | 61 | 41 | 3.2 | 0.76, 0.98 | none 96 |
| Medium | 2 | 178 | 48 | 68 | 63 | 5.3 | 1.09, 1.36 | none 39, one 55, two 2 |
| Skilled | 1 | 135 | 36 | 60 | 40 | 3.8 | 0.78, 1.05 | none 95, one 1 |
| Skilled | 2 | 205 | 72 | 67 | 67 | 7.7 | 1.26, 1.61 | none 8, one 56, two 29, three 3 |

- **Wave 1 falls in timeline 1** in 1 of 96 skilled careers, and in no medium or casual one. The bar is under 1 in 20.
- **The first ship class opens in timeline 1** in 2165 or 2166 in every tier (2163.9 to 2167.5), about 35 years before
  the arrival. It is the Hornet in all but 2 skilled careers, where the Cutter came first.
- Every medium and skilled career finishes a ship of its own in timeline 1; 42 of 96 casual ones do.

`check.mjs` is the browser check of the done-when list (its header says how to run it).
