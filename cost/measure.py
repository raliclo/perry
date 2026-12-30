#!/usr/bin/env python3
"""measure.py OUT.json ARM=PROGRAM...: instructions per `new`, the difference of two run lengths under callgrind."""
import json, os, re, subprocess, sys, tempfile
arms = dict(a.split("=", 1) for a in sys.argv[2:])
def count(prog, kind, n):
    log = tempfile.mktemp()
    subprocess.run(["valgrind", "--tool=callgrind", "--callgrind-out-file=" + log, prog, kind, str(n)], check=True, capture_output=True, timeout=1200)
    text = open(log).read(); os.unlink(log)
    return int(re.search(r"^(?:summary|totals): (\d+)", text, re.M)[1])
kinds = subprocess.run([next(iter(arms.values())), "list"], check=True, capture_output=True, text=True).stdout.split("\n")[:-1]
assert len(kinds) == 13, kinds
res = {"size": {a: os.path.getsize(p) for a, p in arms.items()}, "counts": {}}
print("| | " + " | ".join(arms) + " | change |\n|---|" + "---|" * (len(arms) + 1))
for k in kinds:
    v = [(count(p, k, 12000) - count(p, k, 2000)) / 10000 for p in arms.values()]
    res["counts"][k] = v; print(f"| {k} | " + " | ".join(f"{x:,.0f}" for x in v) + f" | {(v[-1] / v[0] - 1) * 100:+.1f}% |", flush=True)
print("program size", res["size"]); json.dump(res, open(sys.argv[1], "w"), indent=1)
