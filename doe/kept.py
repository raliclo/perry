#!/usr/bin/env python3
"""kept.py DIR OUT.json: results of awaited calls. kept: how many are alive; rows: peak memory with the rows in an awaited call, and controls."""
import json, os, re, statistics as st, subprocess, sys
d, out = os.path.abspath(sys.argv[1]), sys.argv[2]; rows = []
MASK = {"base": "15", "note": "14", "tune": "13", "both": "12", "full": "8", "all": "0"}
clean = {**os.environ, "TZ": "UTC"}
for arm, mask in MASK.items():
    p = subprocess.run([d + "/kept"], env={**clean, "PERRY_DOE_IDLE_MINOR": mask}, capture_output=True, text=True); rows.append(dict(arm=arm, program="kept", status=p.returncode, text=p.stdout.strip())); print(rows[-1])
for mode in ("wrap", "flat", "late", "sync", "clear"):
    for arm in ["node", *MASK]:
        peaks, cpu = [], []
        for _ in range(3 if arm != "node" else 1):
            cmd = ["node", d + "/rows.ts"] if arm == "node" else [d + "/rows"]
            r0 = os.times(); p = subprocess.run(cmd, env={**clean, "MODE": mode, "PERRY_DOE_IDLE_MINOR": MASK.get(arm, "0")}, capture_output=True, text=True); r1 = os.times()
            m = re.search(r"peak (\d+) len (\d+)", p.stdout); peaks.append(int(m[1]) if m else -1); cpu.append(r1.children_user + r1.children_system - r0.children_user - r0.children_system)
        rows.append(dict(arm=arm, program=mode, peak_mb=peaks, len=m and m[2], cpu_s=round(st.median(cpu), 2), status=p.returncode)); print(rows[-1], flush=True)
json.dump(rows, open(out, "w"), indent=1)
