#!/usr/bin/env python3
"""analyze.py DIR: one folder per runner with hw-info.json and result-*.json. Every runner is a block; minus is less work."""
import glob, json, math, os, statistics as st, sys
T = {2: 12.71, 3: 4.30, 4: 3.18, 5: 2.78, 6: 2.57, 7: 2.45, 8: 2.36, 9: 2.31}
B = []
for d in sorted(p for p in glob.glob(sys.argv[1] + "/*") if os.path.isdir(p)):
    if not os.path.exists(d + "/hw-info.json"): sys.exit(f"::error::{d} has no HW_INFO")
    rs = {(r := json.load(open(f)))["kind"]: r for f in sorted(glob.glob(d + "/result-*.json"))}
    if not rs: print(f"::warning::{d} measured nothing"); continue
    B.append((os.path.basename(d), json.load(open(d + "/hw-info.json")), rs))
if not B: sys.exit("::error::no runner measured anything")
print("## Runners\n\n| runner | CPU | arch | cores | L3 MB | image |\n|---|---|---|---|---|---|")
for n, h, _ in B: print(f"| {n} | {h['cpu_model']} | {h['arch']} | {h['cores']} | {(h['l3_bytes'] or 0) >> 20} | {h['image']} {h['image_version']} |")
pct = lambda x: 100 * (math.exp(x) - 1)
def span(d):
    if len(d) < 2: return f"{pct(d[0]):+.1f} (one)"
    m, h = st.mean(d), T.get(len(d), 1.96) * st.stdev(d) / math.sqrt(len(d)); return f"{pct(m):+.1f} ({pct(m - h):+.1f} to {pct(m + h):+.1f})"
for kind in sorted({k for _, _, rs in B for k in rs}, reverse=True):
    mine = [(n, h, rs[kind]) for n, h, rs in B if kind in rs]; arms = sorted(set.intersection(*(set(r["instructions"]) for _, _, r in mine)), key=lambda x: (x != "base", x))
    for arch in sorted({h["arch"] + " " + h.get("os", "") for _, h, r in mine if r["instructions"]["base"]}):
        rs = [r for _, h, r in mine if h["arch"] + " " + h.get("os", "") == arch and r["instructions"]["base"]]
        print(f"\n## {kind}: instructions of one request, {arch} ({len(rs)} runners; median, and the range over them)\n\n| load | base | " + " | ".join(a + " %" for a in arms[1:]) + " | base again % |\n|" + "---|" * (len(arms) + 2))
        for l in rs[0]["loads"]:
            row = [f"{st.median(r['instructions']['base'][l] for r in rs):,.0f}"]
            for a in arms[1:]:
                d = sorted(100 * (r["instructions"][a][l] / r["instructions"]["base"][l] - 1) for r in rs); row.append(f"{st.median(d):+.2f} [{d[0]:+.2f}, {d[-1]:+.2f}]")
            d = sorted(100 * (r["again"][l] / r["instructions"]["base"][l] - 1) for r in rs); row.append(f"[{d[0]:+.2f}, {d[-1]:+.2f}]")
            print(f"| {l} | " + " | ".join(row) + " |")
    m = lambda r, a, l: math.log(max(st.median(c[l] for c in r["cpu"][a]), 1e-9))
    for title, some in [("all runners", mine)] + [(mod, [x for x in mine if x[1]["cpu_model"] == mod]) for mod in sorted({h["cpu_model"] for _, h, _ in mine})]:
        print(f"\n## {kind}: CPU time against base, %, {title} ({len(some)}; mean, 95 % interval)\n\n| load | base us | " + " | ".join(arms[1:]) + " | base / Node | last / Node |\n|" + "---|" * (len(arms) + 3))
        last = [a for a in arms if "+" not in a][-1]
        for l in some[0][2]["loads"]:
            rel = lambda a, b: math.exp(st.mean(m(r, a, l) - m(r, b, l) for _, _, r in some))
            print(f"| {l} | {1e6 * math.exp(st.mean(m(r, 'base', l) for _, _, r in some)):,.0f} | " + " | ".join(span([m(r, a, l) - m(r, 'base', l) for _, _, r in some]) for a in arms[1:]) + f" | {rel('base', 'node'):.2f} | {rel(last, 'node'):.2f} |")
