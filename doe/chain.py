#!/usr/bin/env python3
"""chain.py OUT.json NAME=PROGRAM ...: callgrind instructions of one unit of the
stream programs of unit.mjs, the difference of two run lengths, three times."""
import json, os, re, subprocess, sys
MODES = {"plain": (2000, 20000), "one": (300, 1200), "pipe": (200, 600), "iter": (200, 600), "rd": (300, 1200), "chain": (100, 200)}
COLLECTOR = re.compile(r"perry_runtime::gc::|13perry_runtime2gc")
out, arms = os.path.abspath(sys.argv[1]), dict(x.split("=", 1) for x in sys.argv[2:])


def total(program, mode, n):
    p = subprocess.run(["valgrind", "--tool=callgrind", f"--callgrind-out-file={out}.cg", program, mode, str(n)], env={**os.environ, "PERRY_GC_IDLE_RECLAIM": "0"}, capture_output=True, text=True, timeout=3600)
    if p.returncode: sys.exit(f"::error::{mode}: {p.stderr[-800:]}")
    table = subprocess.run(["callgrind_annotate", "--threshold=100", "--auto=no", out + ".cg"], capture_output=True, text=True, check=True).stdout; os.remove(out + ".cg")
    rows = [(int(k.replace(",", "")), f) for k, f in re.findall(r"^\s*([\d,]+) \([^)]*\)\s+(\S.*)$", table, re.M) if "PROGRAM TOTALS" not in f]
    if len(rows) < 500: sys.exit("::error::the program has no function names")
    return int(re.search(r"Collected : (\d+)", p.stderr)[1]), sum(k for k, f in rows if COLLECTOR.search(f))


result = {m: {a: [[(y - x) / more for x, y in zip(total(p, m, short), total(p, m, short + more))] for _ in range(3)] for a, p in arms.items()} for m, (short, more) in MODES.items()}
json.dump({"what": "chain", "instructions": result}, open(out, "w"), indent=1)
