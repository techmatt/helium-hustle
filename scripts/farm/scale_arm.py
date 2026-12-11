"""An off-branch commit with `configs/battle.json`'s `waves.swarm_scale` set, for `farm-seeds --at`.

    python scripts/farm/scale_arm.py 2.8 [BASE]   # prints the commit (BASE: HEAD by default)

`configs/battle.json` is compiled into hh-core, so a scale arm is a commit of its own. This
makes one from BASE's tree without touching the branch, the index or the working tree
(`git commit-tree`, a scratch index under `out/`). Uncommitted edits are not in it: commit a
candidate set first. Farm it with `farm-seeds --at <commit> ...` (docs/farming.md).
"""
import os
import re
import subprocess
import sys


def git(*args, inp=None, env=None):
    return subprocess.run(['git', *args], input=inp, capture_output=True, check=True, env=env).stdout


def main():
    if len(sys.argv) < 2 or sys.argv[1] in ('-h', '--help'):
        print(__doc__)
        return 1
    scale = sys.argv[1]
    base = sys.argv[2] if len(sys.argv) > 2 else 'HEAD'
    text = git('show', f'{base}:configs/battle.json').decode('utf-8')
    new, n = re.subn(r'"swarm_scale": "[0-9.]+"', f'"swarm_scale": "{scale}"', text)
    if n != 1:
        print('scale_arm: no single swarm_scale in configs/battle.json', file=sys.stderr)
        return 1
    blob = git('hash-object', '-w', '--stdin', inp=new.encode('utf-8')).decode().strip()
    os.makedirs('out', exist_ok=True)
    index = os.path.abspath(os.path.join('out', f'scale_arm.{os.getpid()}.index'))
    env = dict(os.environ, GIT_INDEX_FILE=index)
    try:
        git('read-tree', base, env=env)
        git('update-index', '--cacheinfo', f'100644,{blob},configs/battle.json', env=env)
        tree = git('write-tree', env=env).decode().strip()
    finally:
        if os.path.exists(index):
            os.remove(index)
    print(git('commit-tree', tree, '-p', base, '-m', f'scale arm {scale} (off-branch)').decode().strip())
    return 0


if __name__ == '__main__':
    sys.exit(main())
