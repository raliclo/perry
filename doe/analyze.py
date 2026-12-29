#!/usr/bin/env python3
"""analyze.py DIR: one folder per runner with hw-info.json and result.json.
Percent, minus is less work. Compares inside a runner only. Exits 1 when a
runner has no HW_INFO."""
import glob, json, math, os, statistics as st, sys

T = {1: 12.71, 2: 4.30, 3: 3.18, 4: 2.78, 5: 2.57, 6: 2.45, 7: 2.36, 8: 2.31, 9: 2.26, 10: 2.23}
t95 = lambda df: T.get(df, 2.13 if df < 20 else 2.05 if df < 40 else 1.98)
blocks = []
for d in sorted(p for p in glob.glob(sys.argv[1] + "/*") if os.path.isdir(p)):
    if not os.path.exists(d + "/hw-info.json"): sys.exit(f"::error::{d} has no HW_INFO: no result of it may be used")
    if not os.path.exists(d + "/result.json"): print(f"::warning::{d} measured nothing"); continue
    blocks.append((os.path.basename(d), json.load(open(d + "/hw-info.json")), json.load(open(d + "/result.json"))))
if not blocks: sys.exit("::error::no runner measured anything")
print("## Runners\n\n| runner | CPU | arch | cores | L3 MB | image | measures |\n|---|---|---|---|---|---|---|")
for n, hw, r in blocks: print(f"| {n} | {hw['cpu_model']} | {hw['arch']} | {hw['cores']} | {(hw['l3_bytes'] or 0) >> 20} | {hw['image']} {hw['image_version']} | {'counters' if r['counts'] else 'time'} |")
MODES = [["https", "none"], ["https", "both"], ["tls", "none"], ["tls", "both"]]
PATHS = ["full12", "full13", "resumed", "requests"]
FACTORS = ["", "sni,keep", "alpn", "sni,alpn,keep"]  # as shipped
ARMS = FACTORS + ["sni", "sni,alpn"]
pct = lambda x: f"{100 * (math.exp(x) - 1):+.2f}"


def factorial(y):
    """Main effects and interaction of the logs y[setting]."""
    e = lambda signs: sum(s * y[f] for s, f in zip(signs, FACTORS)) / 2
    return {"sni": e((-1, 1, -1, 1)), "alpn": e((-1, -1, 1, 1)), "sni x alpn": e((1, -1, -1, 1)),
            "keep": (y["sni,keep"] - y["sni"] + y["sni,alpn,keep"] - y["sni,alpn"]) / 2}


for unit in ("instructions", "calls"):
    print(f"\n## {'Instructions' if unit == 'instructions' else 'System calls'} of the server per unit\n\n`noise` is main counted twice. The last columns are effects in the changed build.\n")
    print("| runner | server | path | main | noise % | off against main % | both against main % | sni % | alpn % | sni x alpn % | keep % |\n|---|---|---|---|---|---|---|---|---|---|---|")
    for n, hw, r in blocks:
        for mode in MODES:
            for path in PATHS:
                rows = [c for c in r["counts"] if c["mode"] == mode and c["path"] == path]
                if not rows: continue
                v = {(c["arm"], c["again"]): math.log(max(c[unit], 1e-9)) for c in rows}
                main = (v["main", 0] + v["main", 1]) / 2; y = {f: v["doe:" + f, 0] for f in ARMS}; y[""] = (y[""] + v["doe:", 1]) / 2
                e = factorial(y)
                print(f"| {n} {hw['arch']} | {' '.join(mode)} | {path} | {math.exp(main):,.1f} | {pct(v['main', 1] - v['main', 0])} | {pct(y[''] - main)} | {pct(y['sni,alpn,keep'] - main)} | {pct(e['sni'])} | {pct(e['alpn'])} | {pct(e['sni x alpn'])} | {pct(e['keep'])} |")

timed = [(n, hw, r) for n, hw, r in blocks if r["times"]]
print("\n## CPU time of the server per unit\n\nMean of the paired rounds with the 95 % interval. All runners of an architecture together, then each CPU model.\n")
print("| architecture | server | path | main us | node us | off against main % | both against main % | sni % | alpn % | sni x alpn % | keep % |\n|---|---|---|---|---|---|---|---|---|---|---|")
groups = sorted({hw["arch"] for _, hw, _ in timed}) + sorted({f"{hw['arch']} {hw['cpu_model']}" for _, hw, _ in timed})
for g in groups:
    mine = [r for _, hw, r in timed if g in (hw["arch"], f"{hw['arch']} {hw['cpu_model']}")]
    for mode in MODES:
        for path in PATHS + ["peak"]:
            cols, mains, nodes = {}, [], []
            for r in mine:
                rounds = {}
                for x in r["times"]:
                    if x["mode"] == mode and x["path"] == path: rounds.setdefault(x["round"], {})[x["arm"]] = x["ns"]
                for x in rounds.values():
                    y = {f: math.log(x["doe:" + f]) for f in ARMS}; m = math.log(x["main"])
                    mains.append(x["main"]); nodes.append(x["node"])
                    for k, val in {"off": y[""] - m, "both": y["sni,alpn,keep"] - m, **factorial(y)}.items(): cols.setdefault(k, []).append(val)
            if not cols: continue
            def cell(xs):
                h = t95(len(xs) - 1) * st.stdev(xs) / math.sqrt(len(xs)) if len(xs) > 1 else 0
                return f"{pct(st.mean(xs))} ({pct(st.mean(xs) - h)} to {pct(st.mean(xs) + h)})"
            scale = 1 << 20 if path == "peak" else 1000
            print(f"| {g} | {' '.join(mode)} | {'peak MB' if path == 'peak' else path} | {st.median(mains) / scale:,.1f} | {st.median(nodes) / scale:,.1f} | " + " | ".join(cell(cols[k]) for k in ("off", "both", "sni", "alpn", "sni x alpn", "keep")) + " |")
print("\n## Runner by runner: a server without callbacks, off against main, CPU time %\n\n| runner | CPU | server | " + " | ".join(PATHS) + " |\n|---|---|---|" + "---|" * len(PATHS))
for n, hw, r in timed:
    for mode in MODES[::2]:
        out = []
        for path in PATHS:
            by = {}
            for x in r["times"]:
                if x["mode"] == mode and x["path"] == path: by.setdefault(x["round"], {})[x["arm"]] = x["ns"]
            out.append(pct(st.median(math.log(b["doe:"] / b["main"]) for b in by.values())))
        print(f"| {n} | {hw['cpu_model']} | {' '.join(mode)} | " + " | ".join(out) + " |")
