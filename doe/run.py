#!/usr/bin/env python3
"""run.py OUT.json --arms DIR --node SCRIPT [--rounds R] [--seed S]
One block: DIR/<arm>/unit-on and unit-off are one program built by each arm, with
the whole-program facts on and off. Counts are instructions (callgrind, or the
CPU counter of macOS), as the difference of two lengths. Time is CPU time, in
rounds; each round runs every arm once, in a new random order.
計數為兩種長度之差；時間為 CPU 時間，每輪以隨機順序執行每個版本一次。"""
import argparse, json, os, platform, random, re, resource, subprocess, sys

KINDS = ["readArgs", "readStrict", "readNamed", "readIndirect", "readLoop", "escapeArgs", "bumpPriv", "bumpPub", "loopPriv", "loopPub", "getPriv", "getPub", "incPrivOp", "incPubOp", "callPrivOp", "callPubOp", "accPriv", "accPub", "hasPriv", "newPriv", "newPub", "newPrivF", "newPubF", "never"]
ap = argparse.ArgumentParser()
ap.add_argument("out"); ap.add_argument("--arms", required=True); ap.add_argument("--node", required=True); ap.add_argument("--rounds", type=int, default=10); ap.add_argument("--seed", type=int, default=1)
a = ap.parse_args()
MAC = platform.system() == "Darwin"
rng = random.Random(a.seed)
progs = {f"{arm}/{f}": [os.path.join(os.path.abspath(a.arms), arm, "unit-" + f)] for arm in sorted(os.listdir(a.arms)) for f in ("on", "off")}
progs["node"] = ["node", os.path.abspath(a.node)]
spent = lambda: (lambda r: r.ru_utime + r.ru_stime)(resource.getrusage(resource.RUSAGE_CHILDREN))


def run(cmd, kind, n, tool=()):
    t = spent(); p = subprocess.run([*tool, *cmd, kind, str(n)], capture_output=True, text=True, timeout=1800)
    if p.returncode: sys.exit(f"::error::{cmd} {kind} {n}: {p.returncode} {p.stderr[-800:]}")
    return p.stdout, p.stderr, spent() - t


def count(cmd, kind):
    tool, pat = (["/usr/bin/time", "-l"], r"(\d+)\s+instructions retired") if MAC else (["valgrind", "--tool=callgrind", "--callgrind-out-file=/dev/null"], r"Collected : (\d+)")
    low, high = (20000, 120000) if MAC else (2000, 12000)
    best = []
    for n in (low, high):
        c = [int(m[1]) for _ in range(3 if MAC else 1) if (m := re.search(pat, run(cmd, kind, n, tool)[1]))]
        if not c or not min(c): return None  # a hosted Mac may have no counter
        best.append(min(c))
    return (best[1] - best[0]) / (high - low)


bad, out = 0, {k: {"instructions": {}, "again": {}, "cpu": {p: [] for p in progs}} for k in KINDS}
for k in KINDS:
    want = run(progs["node"], k, 5000)[0]
    for name, cmd in progs.items():
        if run(cmd, k, 5000)[0] != want: print(f"::error::{name} {k} differs from Node", flush=True); bad = 1
arms = [p for p in progs if p != "node"]
for k in KINDS:
    for p in rng.sample(arms, len(arms)): out[k]["instructions"][p] = count(progs[p], k)
    for p in ("base/on", "base/off"): out[k]["again"][p] = count(progs[p], k)
    if not MAC and None in out[k]["instructions"].values(): sys.exit(f"::error::no instruction count for {k}")
    print(k, {p: v and round(v) for p, v in out[k]["instructions"].items()}, flush=True)
size = lambda k: 200000 if k.startswith("newPriv") or k == "escapeArgs" else 3000000
for _ in range(a.rounds):
    for k in rng.sample(KINDS, len(KINDS)):
        for p in rng.sample(list(progs), len(progs)): out[k]["cpu"][p].append((run(progs[p], k, size(k))[2] - run(progs[p], k, 1)[2]) / size(k))
json.dump(out, open(a.out, "w"), indent=1)
sys.exit(bad)
