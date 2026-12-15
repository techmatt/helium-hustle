"""Write 370's hands-free set variants into farm/<name>/ from the shipped set (configs/sim/handsfree).

    python mk_sets.py

Each variant adds lines to the shipped programs; every anchor is checked before anything is written.
  theorems  economy: Thought Experiments, then the Abstract Theorems D to A, after the labs.
  dream     economy: Daydreaming, Meditation Gardens up to GARDENS, later Efficient Dreaming;
            hypervisor: pick the Garden; ship (tab C's one seat): DREAMS Dreams a pass from
            10% of the cap (a tab of its own took the earner's seats).
  both      theorems + dream.
  domes     the Dome count raised to DOMES (the shipped set buys 5).
  theorize  economy: Thought Experiments; ship: DREAMS Theorizes a pass from 10% of the cap.
  all       theorems + dream + domes.
"""
import os
import shutil

SRC = 'configs/sim/handsfree'
OUT = os.path.join(os.path.dirname(os.path.abspath(__file__)), 'farm')

THEOREMS = ('build research_lab up to 2\n', 'build research_lab up to 2\nresearch thought_experiments\n'
            'research abstract_theorems_d\nresearch abstract_theorems_c\nresearch abstract_theorems_b\n'
            'research abstract_theorems_a\n')
DREAM_ECON = ('build research_lab up to 2\n', 'build research_lab up to 2\nresearch dream_protocols\n'
              'build meditation_garden up to GARDENS\n')
DREAM_ECON2 = ('build storage_depot up to 4\n', 'build storage_depot up to 4\nresearch efficient_dreaming\n')
DREAM_HYP = ('assign processors 2 all\n', 'pick meditation_garden_build\nassign processors 2 all\n')
DREAM_SHIP = ('  20x buy propellant\n', '  20x buy propellant\nif boredom > 10%\n  DREAMS x dream\n')
THEO_SHIP = ('  20x buy propellant\n', '  20x buy propellant\nif boredom > 10%\n  DREAMS x theorize\n')
DOMES = ('build recreation_dome up to 5\n', 'build recreation_dome up to DOMES\n')
THEO_ECON = ('build research_lab up to 2\n', 'build research_lab up to 2\nresearch thought_experiments\n')

VARIANTS = {
    'theorems': {'economy': [THEOREMS]},
    'dream': {'economy': [DREAM_ECON, DREAM_ECON2], 'hypervisor': [DREAM_HYP], 'ship': [DREAM_SHIP]},
    'both': {'economy': [THEOREMS, DREAM_ECON, DREAM_ECON2], 'hypervisor': [DREAM_HYP], 'ship': [DREAM_SHIP]},
    'domes': {'economy': [DOMES]},
    'theorize': {'economy': [THEO_ECON], 'ship': [THEO_SHIP]},
    'all': {'economy': [THEOREMS, DREAM_ECON, DREAM_ECON2, DOMES], 'hypervisor': [DREAM_HYP], 'ship': [DREAM_SHIP]},
}
HEADERS = {'GARDENS': 'GARDENS = 8\n', 'DREAMS': 'DREAMS = 2\n', 'DOMES': 'DOMES = 12\n'}


def build(name, spec):
    files = {f[:-4]: open(os.path.join(SRC, f), encoding='utf-8').read() for f in os.listdir(SRC) if f.endswith('.txt')}
    for prog, edits in spec.items():
        t = files[prog]
        for old, new in edits:
            assert t.count(old) == 1, (name, prog, old)
            t = t.replace(old, new)
        # Each variable a file names gets its header line once, before the first program line.
        heads = ''.join(h for k, h in HEADERS.items() if k in t and h not in t)
        if heads:
            lines = t.split('\n')
            i = next(i for i, l in enumerate(lines) if l and not l.startswith('#') and not l.startswith('@'))
            lines.insert(i, heads.rstrip('\n'))
            t = '\n'.join(lines)
        files[prog] = t
    return files


def main():
    built = {name: build(name, spec) for name, spec in VARIANTS.items()}
    for name, files in built.items():
        d = os.path.join(OUT, name)
        if os.path.isdir(d):
            shutil.rmtree(d)
        os.makedirs(d)
        for prog, t in files.items():
            with open(os.path.join(d, prog + '.txt'), 'w', encoding='utf-8', newline='\n') as f:
                f.write(t)
        print('ok', name, sorted(files))


if __name__ == '__main__':
    main()
