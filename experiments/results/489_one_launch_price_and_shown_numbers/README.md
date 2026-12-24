# 489: one launch price, and shown numbers that match

`check.mjs` checks the item's done-when bars in the built game. Serve a build first:

    npm run build                                  (in web/)
    npx vite preview --port 51812 --strictPort     (in web/)
    HH_URL=http://localhost:51812/ node experiments/results/489_one_launch_price_and_shown_numbers/check.mjs [act1|act2]

- Each good, in Act 1 and Act 2: a real launch pays the Markets row's unit price times its cargo,
  and the row's shown columns multiply to that price within 0.15% (they are rounded for display).
- Sell Cloud Compute's card shows what its next run pays.
- The Retirement page's list matches the resources, buildings and amounts the next run starts with.

The two halves take about 90 seconds side by side. Every line passed at revision 199. The engine's
side of the same bars is `crates/hh-core/src/tests/shown_numbers.rs`.
