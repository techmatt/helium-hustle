"""Copies one start's entry out of a strategies file into its own file, for the write-up
(206's audit: a search a later item may replay commits its found JSON, not only its read).

    python experiments/results/207_telescope_10k_warm_start/keep_found.py SRC KEY DEST

DEST is a strategies file holding that one start, readable by `hh-sim strategy read new
--file DEST --key KEY` and `strategy show DEST`.
"""

import json
import sys


def main():
    if len(sys.argv) != 4:
        print(__doc__)
        sys.exit(1)
    src, key, dest = sys.argv[1:]
    data = json.load(open(src, encoding="utf-8"))
    out = {"note": data.get("note", ""), "starts": {key: data["starts"][key]}}
    with open(dest, "w", encoding="utf-8", newline="\n") as f:
        json.dump(out, f, indent=1)
        f.write("\n")
    print(f"{dest}: [{key}] rules revision {out['starts'][key].get('rules_revision')}")


if __name__ == "__main__":
    main()
