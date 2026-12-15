"""Run a list of hh-sim jobs, N at a time at below-normal priority, each writing one file.

    python jobs.py JOBFILE [-j 6]

JOBFILE: one job a line, `OUTPATH<TAB>arg arg ...` (the hh-sim arguments, the exe first). A job
whose OUTPATH exists is skipped; stdout goes to OUTPATH (via a .tmp, renamed when it ends well).
A `{out}` in the arguments is replaced by OUTPATH (for `--save`, which writes the file itself:
then stdout goes to OUTPATH + '.log'). Prints a line a job and `ALL DONE` last.
"""
import concurrent.futures as cf
import os
import subprocess
import sys


def main():
    a = sys.argv[1:]
    jobs = 6
    if '-j' in a:
        i = a.index('-j')
        jobs = int(a[i + 1])
        del a[i:i + 2]
    tasks = []
    for line in open(a[0], encoding='utf-8'):
        line = line.rstrip('\n')
        if not line.strip() or line.startswith('#'):
            continue
        out, args = line.split('\t', 1)
        if os.path.exists(out):
            continue
        tasks.append((out, args.split(' ')))

    def run(t):
        out, args = t
        os.makedirs(os.path.dirname(out) or '.', exist_ok=True)
        saves = any('{out}' in x for x in args)
        args = [x.replace('{out}', out) for x in args]
        args[0] = os.path.abspath(args[0])
        try:
            r = subprocess.run(args, capture_output=True, text=True, encoding='utf-8', errors='replace',
                               creationflags=0x00004000)  # BELOW_NORMAL_PRIORITY_CLASS
        except OSError as e:
            return f'FAIL {out}: {e}'
        if r.returncode != 0:
            return f'FAIL {out}: {r.stderr[-300:]}'
        dest = out + '.log' if saves else out
        with open(dest + '.tmp', 'w', encoding='utf-8', newline='\n') as f:
            f.write(r.stdout)
        os.replace(dest + '.tmp', dest)
        return f'ok {out}'

    print(f'{len(tasks)} jobs', flush=True)
    with cf.ThreadPoolExecutor(jobs) as ex:
        for msg in ex.map(run, tasks):
            print(msg, flush=True)
    print('ALL DONE', flush=True)


if __name__ == '__main__':
    main()
