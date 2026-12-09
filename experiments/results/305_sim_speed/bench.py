"""bench.py ROUNDS NAME=EXE[,NAME=EXE...] -- ARGS...: runs each exe on ARGS, interleaved,
ROUNDS times, from the repo root, at below-normal priority. Prints each run's wall seconds
and whether its stdout (minus timing lines) equals the first exe's. Saves each stdout to
out/305_sim_speed/bench/<NAME>.txt."""
import hashlib, os, re, subprocess, sys, time

rounds = int(sys.argv[1])
exes = [(n, os.path.abspath(e)) for n, e in (x.split("=", 1) for x in sys.argv[2].split(","))]
args = sys.argv[sys.argv.index("--") + 1:]
os.makedirs("out/305_sim_speed/bench", exist_ok=True)
# timing words in the output: "12.3s", "wall", ticks per second lines
TIMING = re.compile(r"(\d+\.\d+s\b|\d+(\.\d+)? s\b|ticks/s|ticks a second|wall|elapsed|µs|us/)")


def norm(out):
    return "\n".join(TIMING.sub("<t>", ln) for ln in out.splitlines())


ref = None
times = {n: [] for n, _ in exes}
for k in range(rounds):
    for name, exe in exes:
        t = time.perf_counter()
        p = subprocess.run([exe, *args], capture_output=True, text=True, encoding="utf-8", errors="replace",
                           creationflags=0x00004000)  # BELOW_NORMAL_PRIORITY_CLASS
        dt = time.perf_counter() - t
        times[name].append(dt)
        out = norm(p.stdout)
        h = hashlib.sha1(out.encode()).hexdigest()[:10]
        if ref is None:
            ref = h
        open(f"out/305_sim_speed/bench/{name}.txt", "w", encoding="utf-8").write(p.stdout + p.stderr[-3000:])
        print(f"round {k} {name:>8} {dt:7.2f} s  out {h} {'same' if h == ref else 'DIFFERS'} rc {p.returncode}", flush=True)
for name, v in times.items():
    print(f"{name:>8}: min {min(v):.2f} s, mean {sum(v) / len(v):.2f} s over {len(v)}")
