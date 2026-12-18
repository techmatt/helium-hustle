"""False-stop rate of ab's default rule: looks at 24, 36, 48 seeds, |t| >= 2.5, no true difference."""
import math
import random

random.seed(400)
N = 200000
hit = 0
for _ in range(N):
    s = s2 = 0.0
    n = 0
    stop = False
    for look in (24, 36, 48):
        while n < look:
            x = random.gauss(0, 1)
            s += x
            s2 += x * x
            n += 1
        m = s / n
        var = (s2 - n * m * m) / (n - 1)
        if abs(m / math.sqrt(var / n)) >= 2.5:
            stop = True
            break
    hit += stop
print(f"false stop rate {hit / N:.4f}")
