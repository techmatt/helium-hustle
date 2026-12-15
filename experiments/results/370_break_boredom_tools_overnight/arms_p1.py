"""Pass 1's job list: every checkpoint x ideology x arm, two timelines `--from` each, `--player strong`.

    python arms_p1.py EXE CKDIR OUTDIR > JOBFILE      (then jobs.py JOBFILE)

Output files: OUTDIR/<ideology>/<checkpoint>__<arm>.json. The arms (generalist knobs over the
shipped player, which since 367 buys the Abstract Theorems to Class A, Dreams as the Humanist's
tool, Dreams off-axis while a Dream pays, 277, and buys a Dome from 20% of the cap):
"""
import os
import sys

NONE = 'theorems=0,dream_tool=0,dream_any=0,cap_at=100,tool_at=100'
ARMS = {
    'base': '',
    'none': NONE,                                         # no boredom tool at all (no Domes either)
    'notheorems': 'theorems=0',
    'nodream': 'dream_tool=0,dream_any=0',
    'nodomes': 'cap_at=100',
    'domes0': 'cap_at=0',                                 # a Dome whenever nothing comes before it
    'theorize8': 'tool_at=0,tool_procs=8',                # the axis tool hard (Theorize for the Rationalist)
    'dream4': 'dream_tool=1,tool_procs=4',
    'dream8': 'dream_tool=1,tool_at=0,tool_procs=8,cap_at=0',
    'dream8x2': 'dream_tool=1,tool_at=0,tool_procs=8,cap_at=0,dream_extra=2',
    'both8': 'dream_tool=1,both=1,tool_at=0,tool_procs=8,cap_at=0',
    'theorems_only': 'dream_tool=0,dream_any=0,cap_at=100,tool_at=100',  # the Theorems alone
    'domes_only': 'theorems=0,dream_tool=0,dream_any=0,tool_at=100,cap_at=0',
}
IDEOS = ['nationalist', 'humanist', 'rationalist']


def main():
    exe, ck, out = sys.argv[1:4]
    cks = sorted(f[:-5] for f in os.listdir(ck) if f.endswith('.json'))
    for c in cks:
        for ideo in IDEOS:
            for arm, knobs in ARMS.items():
                if arm == 'both8' and ideo != 'rationalist':
                    continue
                args = f'{exe} timelines --from {ck}/{c}.json --timelines 2 --json --player strong --ideology {ideo}'
                if knobs:
                    args += f' --knobs {knobs}'
                print(f'{out}/{ideo}/{c}__{arm}.json\t{args}')


if __name__ == '__main__':
    main()
