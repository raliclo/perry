#!/usr/bin/env python3
"""count.py base=PROGRAM fix=PROGRAM: callgrind instructions for one operation of unit.cjs, base against fix."""
import os, re, subprocess, sys
arms = dict(a.split("=", 1) for a in sys.argv[1:])
KINDS = "pair rest forof spread entries env envmiss strings newbase newderived newdefault newrest newarguments newimplicit never".split()
def total(program, kind, n):
    e = {**os.environ, "DOE_SET": "a value of the environment", "PERRY_GC_IDLE_RECLAIM": "0"}
    p = subprocess.run(["valgrind", "--tool=callgrind", "--callgrind-out-file=/dev/null", program, kind, str(n)], env=e, capture_output=True, text=True)
    m = re.search(r"Collected : (\d+)", p.stderr)
    if p.returncode or not m: sys.exit(f"::error::{program} {kind}: {p.stderr[-600:]}")
    return int(m[1])
print("| kind | base | fix | change |\n|---|---|---|---|")
for k in KINDS:
    b, f = ((total(p, k, 22000) - total(p, k, 2000)) / 20000 for p in (arms["base"], arms["fix"]))
    print(f"| {k} | {b:,.0f} | {f:,.0f} | {100 * (f / b - 1):+.1f} % |", flush=True)
