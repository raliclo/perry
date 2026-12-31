#!/usr/bin/env python3
"""analyze.py DIR: one folder per runner with hw-info.json and result.json. Every runner is a block."""
import glob, json, math, os, statistics as st, sys
T = {2: 12.71, 3: 4.30, 4: 3.18, 5: 2.78, 6: 2.57, 7: 2.45, 8: 2.36, 9: 2.31}
B = []
for d in sorted(glob.glob(sys.argv[1] + "/*")):
    if not os.path.exists(d + "/hw-info.json"): sys.exit(f"::error::{d} has no HW_INFO")
    if not os.path.exists(d + "/result.json"): print(f"::warning::{d} measured nothing"); continue
    B.append((os.path.basename(d), json.load(open(d + "/hw-info.json")), json.load(open(d + "/result.json"))))
if not B: sys.exit("::error::no runner measured anything")
print("## Runners\n\n| runner | CPU | arch | cores | L3 MB | image |\n|---|---|---|---|---|---|")
for n, h, _ in B: print(f"| {n} | {h['cpu_model']} | {h['arch']} | {h['cores']} | {(h['l3_bytes'] or 0) >> 20} | {h['image']} {h['image_version']} |")
pct = lambda x: 100 * (math.exp(x) - 1)
arms = sorted({p.split("/")[0] for p in B[0][2]["readArgs"]["instructions"]}, key=lambda x: (x != "base", x))
for f in ("on", "off"):
    for arch in sorted({h["arch"] for _, h, r in B if r["readArgs"]["instructions"]["base/on"]}):
        rs = [r for _, h, r in B if h["arch"] == arch and r["readArgs"]["instructions"]["base/on"]]
        print(f"\n## Instructions of one operation, {arch}, facts {f} (median of {len(rs)} runners)\n\n| kind | " + " | ".join(arms) + " | last / base | base again |\n|" + "---|" * (len(arms) + 3))
        for k in rs[0]:
            v = [st.median(r[k]["instructions"][f"{a}/{f}"] for r in rs) for a in arms]
            print(f"| {k} | " + " | ".join(f"{x:,.0f}" for x in v) + f" | {100 * (v[-1] / v[0] - 1):+.1f} % | {100 * (st.median(r[k]['again']['base/' + f] for r in rs) / v[0] - 1):+.1f} % |")
    print(f"\n## CPU time against base, facts {f} (mean over runners, 95 % interval), and against Node\n\n| kind | " + " | ".join(arms[1:]) + " | base / Node | last / Node |\n|" + "---|" * (len(arms) + 2))
    for k in B[0][2]:
        m = lambda r, p: math.log(max(st.median(r[k]["cpu"][p]), 1e-10))
        c = []
        for a in arms[1:]:
            d = [m(r, f"{a}/{f}") - m(r, f"base/{f}") for _, _, r in B]; h = T.get(len(d), 1.96) * st.stdev(d) / math.sqrt(len(d)) if len(d) > 1 else 9
            c.append(f"{pct(st.mean(d)):+.0f} % ({pct(st.mean(d) - h):+.0f} to {pct(st.mean(d) + h):+.0f})")
        x = [math.exp(st.mean(m(r, f"{a}/{f}") - m(r, "node") for _, _, r in B)) for a in (arms[0], arms[-1])]
        print(f"| {k} | " + " | ".join(c) + f" | {x[0]:.2f} | {x[1]:.2f} |")
    print("\nBy CPU model, last arm against base, CPU time %:\n")
    for mod in sorted({(h["cpu_model"], h["arch"]) for _, h, _ in B}):
        print(f"- {mod[0]} ({mod[1]}): " + ", ".join(f"{k} {pct(st.mean(math.log(max(st.median(r[k]['cpu'][arms[-1] + '/' + f]), 1e-10) / max(st.median(r[k]['cpu']['base/' + f]), 1e-10)) for _, h, r in B if (h['cpu_model'], h['arch']) == mod)):+.0f}" for k in B[0][2]))
