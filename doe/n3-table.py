#!/usr/bin/env python3
"""n3-table.py LOG...: growth of the RSS over the warm floor, in KiB, of each run (ARM-N.log)."""
import re, sys
print("| run | ended | warm KiB | highest, 1 socket | highest, 64 sockets | mean of the first / last 10 checkpoints, 1 | the same, 64 | over 4096 |\n|---|---|---|---|---|---|---|---|")
for f in sys.argv[1:]:
    t = open(f, errors="replace").read(); w = re.search(r"N3 warm rss_kib=(\d+)", t); rows = re.findall(r"N3T (\d+) (\d+) (-?\d+)", t)
    end = re.search(r"test result: (\w+)", t); c = {k: [int(r[2]) for r in rows if r[0] == k] for k in ("1", "64")}
    if not w or not c["1"] or not c["64"]: print(f"| {f} | {end and end[1]} | no numbers |"); continue
    m = lambda x: f"{sum(x[:10]) / len(x[:10]):.0f} / {sum(x[-10:]) / len(x[-10:]):.0f}"
    top = max(c["1"] + c["64"]); print(f"| {f.split('/')[-1][:-4]} | {end and end[1]} | {w[1]} | {max(c['1'])} | {max(c['64'])} | {m(c['1'])} | {m(c['64'])} | {'yes' if top >= 4096 else ''} |")
