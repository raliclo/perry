#!/usr/bin/env python3
"""units.py count|time PROGRAM SOURCE OUT.json [--rounds R] [--seed S]

One block of the experiment on the unit programs of unit.mjs. A figure is the
difference of two run lengths over the units between them. count: callgrind
instructions (and those of the collector's own functions), every treatment,
none four times. time: CPU time in rounds, random order, Node beside it."""
import argparse, itertools, json, os, random, re, resource, subprocess, sys

FACTORS = ["viewcall", "sharedname", "spreadcall"]
ALL = ",".join(FACTORS)
MODES = {  # units of the short count, more of the long one, units timed
    "plain": (4000, 40000, 6000000), "set": (4000, 20000, 3000000), "sub": (4000, 20000, 2000000), "subsplit": (4000, 20000, 2000000), "bufindex": (4000, 20000, 2000000),
    "buftext": (4000, 20000, 2000000), "shared": (4000, 20000, 4000000), "text": (4000, 40000, 6000000), "spread": (4000, 20000, 3000000),
}
ap = argparse.ArgumentParser()
ap.add_argument("what", choices=("count", "time")); ap.add_argument("program"); ap.add_argument("source"); ap.add_argument("out"); ap.add_argument("--rounds", type=int, default=10); ap.add_argument("--seed", type=int, default=1)
a = ap.parse_args()
program, node = [os.path.abspath(a.program)], ["node", os.path.abspath(a.source)]
treatments = [",".join(f for f, on in zip(FACTORS, bits) if on) for bits in itertools.product((0, 1), repeat=3)] if a.what == "count" else ["", ALL]
rng = random.Random(f"{a.seed} {a.what}")
COLLECTOR = re.compile(r"perry_runtime::gc::|13perry_runtime2gc")


def run(cmd, treatment, mode, n, **more):
    e = {**os.environ, "PERRY_DOE": treatment, **more}
    p = subprocess.run(cmd + [mode, str(n)], env=e, capture_output=True, text=True, timeout=1800)
    if p.returncode: sys.exit(f"::error::{mode} {treatment!r} ends with {p.returncode}: {p.stderr[-800:]}")
    return p


def cpu(cmd, treatment, mode, n):
    b = resource.getrusage(resource.RUSAGE_CHILDREN); run(cmd, treatment, mode, n); e = resource.getrusage(resource.RUSAGE_CHILDREN)
    return e.ru_utime + e.ru_stime - b.ru_utime - b.ru_stime


def total(treatment, mode, n):
    out = os.path.abspath(a.out) + ".callgrind"
    p = run(["valgrind", "--tool=callgrind", f"--callgrind-out-file={out}"] + program, treatment, mode, n, PERRY_GC_IDLE_RECLAIM="0")
    table = subprocess.run(["callgrind_annotate", "--threshold=100", "--auto=no", out], capture_output=True, text=True, check=True).stdout; os.remove(out)
    rows = [(int(k.replace(",", "")), f) for k, f in re.findall(r"^\s*([\d,]+) \([^)]*\)\s+(\S.*)$", table, re.M) if "PROGRAM TOTALS" not in f]
    if len(rows) < 500: sys.exit(f"::error::the program has no function names: {len(rows)} rows")
    return int(re.search(r"Collected : (\d+)", p.stderr)[1]), sum(k for k, f in rows if COLLECTOR.search(f))


def count(treatment, mode):
    short, more, _ = MODES[mode]
    return [(y - x) / more for x, y in zip(total(treatment, mode, short), total(treatment, mode, short + more))]


bad = 0
for mode, (short, _, _) in MODES.items():
    want = run(node, "", mode, short).stdout
    for t in treatments:
        if run(program, t, mode, short).stdout != want: print(f"::error::{mode} differs from Node with {t or '(none)'}"); bad = 1
result = {"what": a.what, "kind": "units", "seed": a.seed, "loads": [], "treatments": treatments}
if a.what == "count":
    result |= {"spread": {}, "repeats": {}, "instructions": {t: {} for t in treatments}}
    for mode in MODES:
        four = [count("", mode) for _ in range(4)]; result["repeats"][mode] = four
        result["spread"][mode] = max(x[0] for x in four) / min(x[0] for x in four) - 1
        result["instructions"][""][mode] = sorted(four)[1]
        for t in rng.sample(treatments[1:], len(treatments) - 1): result["instructions"][t][mode] = count(t, mode)
        result["loads"].append(mode); print(mode, {t or "(none)": round(x[mode][0]) for t, x in result["instructions"].items()}, flush=True)
else:
    result |= {"loads": list(MODES), "cpu": {t: [] for t in treatments}, "node_cpu": []}
    for _ in range(a.rounds):
        rows = {t: {} for t in treatments}; rows["node"] = {}
        for mode, (short, _, n) in MODES.items():
            for t in rng.sample(treatments + ["node"], len(treatments) + 1):
                cmd, sw = (node, "") if t == "node" else (program, t)
                rows[t][mode] = (cpu(cmd, sw, mode, n) - cpu(cmd, sw, mode, short)) / (n - short)
        result["node_cpu"].append(rows.pop("node"))
        for t in treatments: result["cpu"][t].append(rows[t])
json.dump(result, open(a.out, "w"), indent=1)
sys.exit(bad)
