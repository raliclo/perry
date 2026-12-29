#!/usr/bin/env python3
"""edge.py PROGRAM NODE-SCRIPT [VARIANT]: every case of edge.cjs with every treatment.
A treatment must answer as Node. Where the program without any switch already
differs from Node, the treatment must answer as the program without a switch.
每個案例在每種開關組合下都必須與 Node 相同；若關閉開關時已不同，則必須與關閉時相同。"""
import itertools, os, subprocess, sys

FACTORS = ["thenlatch", "recordlatch", "envcache"]
program, script = os.path.abspath(sys.argv[1]), sys.argv[2]


def run(cmd, treatment=None):
    e = {k: v for k, v in os.environ.items() if k != "PERRY_DOE"}; e["DOE_SET"] = "outer"
    if treatment: e["PERRY_DOE"] = treatment
    p = subprocess.run(cmd, env=e, capture_output=True, text=True, timeout=300)
    return p.stdout, p.returncode


bad = known = 0
cases = run(["node", script, "list"])[0].split()
if len(cases) < 30: sys.exit("::error::too few cases")
for case in cases:
    want, off = run(["node", script, case]), run([program, case])
    if off != want:
        known += 1; print(f"{case}: main itself differs from Node")
        for w, g in itertools.zip_longest(want[0].splitlines(), off[0].splitlines(), fillvalue=""):
            if w != g: print(f"  Node  {w[:300]}\n  Perry {g[:300]}")
        if off[1]: print("  exit", off[1])
    for binary, bits in itertools.product([program, *map(os.path.abspath, sys.argv[3:])], itertools.product((0, 1), repeat=3)):
        if binary == program and not any(bits): continue
        t = ",".join(f for f, on in zip(FACTORS, bits) if on)
        got = run([binary, case], t)
        if got != off:
            bad += 1; print(f"::error::{case} with {t or 'no switch'} of {os.path.basename(binary)} differs"); print("\n".join(f"  off {w[:300]}\n  on  {g[:300]}" for w, g in itertools.zip_longest(off[0].splitlines(), got[0].splitlines(), fillvalue="") if w != g), "exit", got[1])
print(f"{len(cases)} cases, {bad} changed by a switch, {known} already differ from Node without one")
sys.exit(bool(bad))
