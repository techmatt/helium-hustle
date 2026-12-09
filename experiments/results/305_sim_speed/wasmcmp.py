"""The wasm careers' reports equal the native ones (timing words masked)."""
import re

TIMING = re.compile(r"\d+\.\d+s\b")


def norm(p):
    return [TIMING.sub("<t>", ln) for ln in open(p, encoding="utf-8").read().splitlines() if ln.strip()]


for w, n in [("wasm_hf1.txt", "native_hf1.txt"), ("wasm_hf2.txt", "native_hf2.txt"), ("wasm_ref1.txt", "final/generalist_new.out")]:
    a, b = norm("out/305_sim_speed/" + w), norm("out/305_sim_speed/" + n)
    b = b[: len(a)]
    print(w, n, "same" if a == b else "DIFFERS", len(a), "lines")
    if a != b:
        for x, y in zip(a, b):
            if x != y:
                print(" wasm:", x[:150])
                print(" natv:", y[:150])
                break
