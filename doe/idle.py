#!/usr/bin/env python3
"""idle.py PROGRAM OUTDIR REFRESHES: the server that is idle for seconds, all masks side by side, three of each; resident memory every 2 s."""
import collections, json, os, re, subprocess, sys, time
prog, out, n = sys.argv[1:4]; os.makedirs(out, exist_ok=True)
ARMS = {**{a: {"PERRY_DOE_IDLE_MINOR": m} for a, m in {"base": "15", "note": "14", "tune": "13", "both": "12", "full": "8", "all": "0"}.items()}, "traced": {"PERRY_DOE_IDLE_MINOR": "15", "PERRY_GC_PROMOTE_IN_PLACE": "0"}}
runs = []
for v in range(3):
    for series in ("12", "20"):
        for arm, env in ARMS.items():
            log = f"{out}/{arm}-{series}-{v}.log"; runs.append([arm, series, v, log, subprocess.Popen([prog, n, "3600", series, "6"], stdout=open(log, "w"), stderr=subprocess.STDOUT, env={**os.environ, **env, "PERRY_GC_LOG": "1"}), 0.0, []])
            time.sleep(0.13)
end = time.time() + 2400
while any(r[4].poll() is None for r in runs):
    if time.time() > end: [r[4].kill() for r in runs if r[4].poll() is None]
    for r in runs:
        try: m = re.search(r"VmRSS:\s+(\d+)", open(f"/proc/{r[4].pid}/status").read())
        except OSError: m = None
        if m: r[6].append(int(m[1]) / 1024)
    time.sleep(2)
rows = []
for arm, series, v, log, p, _, rss in runs:
    text = open(log).read(); kinds = collections.Counter(re.findall(r"kind=(\w+) trigger=(\w+)", text)); old = [0] + [int(x) for x in re.findall(r"kind=\w+ .*? old=(\d+)", text)]
    freed = [int(x) for x in re.findall(r"kind=minor .*? freed=(\d+)", text)]
    rows.append(dict(arm=arm, series=series, run=v, status=p.returncode, rss_max=max(rss), rss_median=sorted(rss)[len(rss) // 2], rss_end=rss[-1], old_max=max(old) / 1048576, rests=text.count("\nrest "), jumps=sum(1 for a, b in zip(old, old[1:]) if b - a > 2 << 20), largest_free=max(freed or [0]) / 1048576, kinds={"/".join(k): c for k, c in kinds.items()}, last=[l for l in text.splitlines() if l.startswith("rest")][-1]))
for r in rows: print(json.dumps(r))
json.dump(rows, open(out + "/idle.json", "w"), indent=1); sys.exit(any(r["status"] for r in rows))
