#!/usr/bin/env python3
"""analyze.py DIR: one folder per runner with hw-info.json and its results. Percent, fix against
base; minus is less work. Nothing is compared between two runners. Exits 1 without HW_INFO."""
import glob, json, math, os, statistics as st, sys
T = {2: 12.71, 3: 4.30, 4: 3.18, 5: 2.78, 6: 2.57, 7: 2.45, 8: 2.36}  # two-sided 95 %, by number of runners
pct = lambda x: 100 * (math.exp(x) - 1)
blocks = []
for d in sorted(p for p in glob.glob(sys.argv[1] + "/*") if os.path.isdir(p)):
    if not os.path.exists(d + "/hw-info.json"): sys.exit(f"::error::{d} has no HW_INFO: no result of it may be used")
    blocks.append((os.path.basename(d), json.load(open(d + "/hw-info.json")), {os.path.basename(f)[7:-5]: json.load(open(f)) for f in sorted(glob.glob(d + "/result-*.json"))}))
if not blocks: sys.exit("::error::no runner measured anything")
print("| runner | CPU | arch | cores | image | results |\n|---|---|---|---|---|---|")
for n, hw, r in blocks: print(f"| {n} | {hw['cpu_model']} | {hw['arch']} | {hw['cores']} | {hw['image']} {hw['image_version']} | {' '.join(r) or 'NONE'} |")
print("\n## Instructions, collector of idle time off; medians of three\n\n| runner | facts | load | base | fix | change % | without the collector % | counts of one arm differ by %, whole / without |\n|---|---|---|---|---|---|---|---|")
for n, hw, rs in blocks:
    for name, r in rs.items():
        if r["what"] == "count" and "spread" in r:
            rows = [(l, {a: [x[l] for x in r["instructions"][a]] for a in r["arms"]}) for l in r["loads"]]
        elif r["what"] == "chain": rows = list(r["instructions"].items())
        else: continue
        for l, x in rows:
            b, f = ([st.median(v[0] for v in x[a]) for a in ("base", "fix")], [st.median(v[0] - v[1] for v in x[a]) for a in ("base", "fix")])
            s = [max(max(g) / min(g) - 1 for g in ([v[0] - i * v[1] for v in x[a]] for a in x)) for i in (0, 1)]
            print(f"| {n} | {name} | {l} | {b[0]:,.0f} | {b[1]:,.0f} | {100 * (b[1] / b[0] - 1):+.2f} | {100 * (f[1] / f[0] - 1):+.2f} | {100 * s[0]:.3f} / {100 * s[1]:.3f}{'' if s[1] <= 0.001 else ' NOT STEADY'} |")
print("\n## CPU time, normal setting; median of the pairs of each runner, %\n")
for facts in ("off", "on"):
    mine = [(n, hw, rs["time-" + facts]) for n, hw, rs in blocks if "time-" + facts in rs]
    if not mine: continue
    print(f"\n### facts {facts}\n\n| load | " + " | ".join(f"{n}, {hw['cpu_model']}" for n, hw, _ in mine) + " | Linux runners, mean (95 %) |\n|---|" + "---|" * (len(mine) + 1))
    for l in ("item", "api", "page", "file"):
        e = [(hw, st.median(math.log(x[l] / y[l]) for x, y in zip(r["cpu"]["fix"], r["cpu"]["base"]))) if l in r["loads"] else (hw, None) for _, hw, r in mine]
        lin = [x for hw, x in e if x is not None and hw["os"] == "Linux"]
        half = T.get(len(lin), 1.96) * st.stdev(lin) / math.sqrt(len(lin)) if len(lin) > 1 else math.inf
        print(f"| {l} | " + " | ".join("-" if x is None else f"{pct(x):+.1f}" for _, x in e) + " | " + (f"{pct(st.mean(lin)):+.1f} ({pct(st.mean(lin) - half):+.1f} to {pct(st.mean(lin) + half):+.1f})" if len(lin) > 1 else "-") + " |")
    print("\nCPU us a request, base / fix / Node:\n")
    for n, hw, r in mine: print(f"- {n}: " + "; ".join(f"{l} " + " / ".join(f"{1e6 * st.median(x[l] for x in r['cpu'][a]):,.0f}" for a in ("base", "fix", "node")) for l in r["loads"]))
