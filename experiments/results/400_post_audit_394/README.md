# 400: look back at 394 (Dec 18, 2026)

Two checks 394 owed, made while auditing it.

- [prof_shipped.txt](prof_shipped.txt): 305's in-process sampler
  (`experiments/results/305_sim_speed/sampler_*.txt`, built in its own target dir) on
  `timelines --seed 5711 --timelines 3 --player strong --ideology nationalist` at main
  547bce12, the shipped player (`one_view` on, `no_peek` off), 8,054 samples, with other work
  on the box. Inclusive shares: real days (`Session::advance`) 54.7%; the player's views
  24.0%, 19.9% of it the look's one view (first asked for by the watch's `before`) and 6.8%
  the day played on a copy inside a view; the player's `act` 8.7%; `note_unlocked` 7.3%;
  `timelines`' per-day reads about 11% (ship funding 3.9%, achievements 3.3%, Earth Tech
  2.3%, the fleet read 2.0%, market 0.6%). 394's write-up had given the profile of
  `one_view=1,no_peek=1` (58% / 18%) as the shipped player's.
- [looks.py](looks.py): the false-stop rate of `hh-sim ab`'s default rule (looks at 24, 36
  and 48 seeds, |t| ≥ 2.5) for a normal measure with no true difference: 3.7% over 200,000
  simulated reads. 394's text said "about 5%" without computing it.
