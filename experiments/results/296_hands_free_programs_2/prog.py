"""prog.py LOG: a compact line per run-end from a --trace log (the two-space run lines)."""
import re
import sys

for line in open(sys.argv[1], encoding="utf-8", errors="replace"):
    if not re.match(r"^  t\d+ run \d+ day", line):
        continue
    def g(p):
        m = re.search(p, line)
        return m.group(1) if m else "?"
    print(
        g(r"^  (t\d+ run \d+ day \d+)"), "cal", g(r"calendar day (\d+)"), "earned", g(r"earned (\d+)"),
        "ET", g(r"ET made (\d+)"), g(r"rows (in\d+\+sp\d+)"), "N", g(r"N rank (\d+)"), "alert", g(r"alert (\d+)"),
        "launch", g(r"launches (\d+)"), "ships", g(r"ships (\d+)"), "PG", g(r"proving_grounds (\d+)"),
        "panels", g(r"solar_panel (\d+)"), "talents", g(r"talents (\d+)"), g(r"(\(forced\))"),
    )
