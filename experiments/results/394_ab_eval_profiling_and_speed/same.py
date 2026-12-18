"""394: two hh-sim builds play the same games (an exact speed-up's check, a knob's default).

    python same.py BASE.exe NEW.exe [--timelines N] [--seeds A,B,...] [--threads T] [--knobs K]

Runs `timelines --seed S --timelines N --player strong --ideology nationalist --json` on both
binaries for each seed (default 5711-5716, 2 timelines) and `handsfree --seed 1 --timelines 2`,
and compares the output with the wall time zeroed. Also prints each run's wall time and the
summed ratio BASE / NEW (an upper-bound timing: both sides run at once, T careers at a time).
`--knobs K` goes to NEW alone (a speed knob's time, not a sameness check).
Run from the repo root: hh-sim reads `configs/` from the working directory.
"""
import json
import subprocess
import sys
import time
from concurrent.futures import ThreadPoolExecutor


def arg(name, default):
    return sys.argv[sys.argv.index(name) + 1] if name in sys.argv else default


def run(exe, args):
    t0 = time.time()
    out = subprocess.run([exe] + args, capture_output=True, text=True, encoding='utf-8')
    return out.stdout, time.time() - t0, out.returncode


def main():
    base, new = sys.argv[1], sys.argv[2]
    n = arg('--timelines', '2')
    seeds = arg('--seeds', '5711,5712,5713,5714,5715,5716').split(',')
    threads = int(arg('--threads', '4'))
    knobs = arg('--knobs', '')
    jobs = []
    for s in seeds:
        a = ['timelines', '--seed', s, '--timelines', n, '--player', 'strong', '--ideology', 'nationalist', '--json']
        jobs.append((f'timelines {s}', a))
    if not knobs:
        jobs.append(('handsfree 1', ['handsfree', '--seed', '1', '--timelines', '2']))
    with ThreadPoolExecutor(threads) as pool:
        futs = [(name, pool.submit(run, base, a), pool.submit(run, new, a + (['--knobs', knobs] if knobs else [])))
                for name, a in jobs]
        tb = tn = 0.0
        bad = 0
        for name, fb, fn in futs:
            (ob, sb, rb), (on, sn, rn) = fb.result(), fn.result()
            if name.startswith('timelines') and rb == 0 and rn == 0:
                jb, jn = json.loads(ob), json.loads(on)
                jb['wall_s'] = jn['wall_s'] = 0
                same = jb == jn
                ticks = f" ticks {jb['ticks']} / {jn['ticks']}"
            else:
                # handsfree's text carries wall times: compare with digits-dot-digits-s masked.
                import re
                mask = lambda t: re.sub(r'\d+\.\d+ ?s', 'Xs', t)
                same = rb == 0 and rn == 0 and mask(ob) == mask(on)
                ticks = ''
            bad += 0 if same else 1
            tb += sb
            tn += sn
            print(f"{name}: {'SAME' if same else 'DIFFERENT'} base {sb:.1f} s new {sn:.1f} s{ticks}")
    print(f'{"ALL SAME" if bad == 0 else f"{bad} DIFFERENT"}; base {tb:.1f} s, new {tn:.1f} s, ratio {tb / tn:.3f}')
    sys.exit(0 if bad == 0 or knobs else 1)


if __name__ == '__main__':
    main()
