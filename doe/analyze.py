#!/usr/bin/env python3
"""analyze.py DIR: DIR holds one folder per runner with hw-info.json and the
result files of run.py. Effects are in percent, from logarithms; minus is less
work. Every runner is a block. Exits 1 when a runner has no HW_INFO."""
import glob, itertools, json, math, os, statistics as st, sys

T = {2: 12.71, 3: 4.30, 4: 3.18, 5: 2.78, 6: 2.57, 7: 2.45, 8: 2.36, 9: 2.31}  # two-sided 95 %, by number of blocks
blocks = []
for d in sorted(p for p in glob.glob(sys.argv[1] + "/*") if os.path.isdir(p)):
    results = [json.load(open(f)) for f in sorted(glob.glob(d + "/result-*.json"))]
    hw = d + "/hw-info.json"
    if not os.path.exists(hw): sys.exit(f"::error::{d} has no HW_INFO: no result of it may be used")
    if not results: print(f"::warning::{d} measured nothing"); continue
    blocks.append((os.path.basename(d), json.load(open(hw)), results))
if not blocks: sys.exit("::error::no runner measured anything")
print("## Runners\n\n| runner | CPU | system | cores | L3 MB | image |\n|---|---|---|---|---|---|")
for name, hw, _ in blocks: print(f"| {name} | {hw['cpu_model']} | {hw['os']} {hw['arch']} | {hw['cores']} | {(hw['l3_bytes'] or 0) >> 20} | {hw['image']} {hw['image_version']} |")
pct = lambda x: 100 * (math.exp(x) - 1)
on = lambda r: set(filter(None, r["treatment"].split(",")))
empty = lambda r: next(x for x in r["rows"] if not x["treatment"])


def effects(result, value):
    """Main effects of the log of value(row), and interactions halved, the usual convention."""
    sets, y, out = [on(r) for r in result["rows"]], [math.log(value(r)) for r in result["rows"]], {}
    for k in (1, 2):
        for c in itertools.combinations(result["factors"], k):
            sign = [math.prod(1 if f in s else -1 for f in c) for s in sets]
            out[" x ".join(c)] = sum(s * v for s, v in zip(sign, y)) / (len(y) / 2)
    return out


def interval(v):
    m = st.mean(v)
    if len(v) < 2: return f"{pct(m):+.1f} (one runner)", m, math.inf
    h = T.get(len(v), 1.96) * st.stdev(v) / math.sqrt(len(v)); return f"{pct(m):+.1f} ({pct(m - h):+.1f} to {pct(m + h):+.1f})", m, h


STEADY = 0.001  # four counts of one treatment; above it the effect is taken without the collector
verdict = {}
for kind, load in sorted({(r["kind"], l) for _, _, rs in blocks for r in rs for l in r["loads"]}):
    print(f"\n## {kind} / {load}")
    for system in sorted({hw["os"] + " " + hw["arch"] for _, hw, _ in blocks}):
        mine = [(n, hw, r) for n, hw, rs in blocks if hw["os"] + " " + hw["arch"] == system for r in rs if r["kind"] == kind and load in r["loads"]]
        if not mine: continue
        print(f"\n### {system}\n")
        for n, hw, r in mine:
            med = lambda rows: st.median(x[load] for x in rows); b = empty(r); i, sp = b["instructions"][load], r["spread"].get(load)
            print(f"- {n} ({hw['cpu_model']}): {i[0] if i else 0:,.0f} instructions" + (f", {i[1]:,.0f} without the collector (four counts differ by {100 * sp[0]:.3f} % and {100 * sp[1]:.3f} %; effects {'of all' if sp[0] <= STEADY else 'WITHOUT the collector'}{'' if sp[1] <= STEADY else ', NOT STEADY'})" if i else "") + f"; CPU {med(b['cpu']) * 1e6:,.1f} us, Node {med(r['node_cpu']) * 1e6:,.1f}; wall {med(b['wall']) * 1e6:,.1f} us, Node {med(r['node_wall']) * 1e6:,.1f}")
        calls = {}
        if load in mine[0][2]["rows"][0]["calls"]:
            names = sorted({k for _, _, r in mine for x in r["rows"] for k in x["calls"][load]})
            print("\nSystem calls a request, mean over the runners:\n\n| arm | " + " | ".join(names) + " |\n|" + "---|" * (len(names) + 1))
            for x in mine[0][2]["rows"]:
                v = [st.mean(next(y for y in r["rows"] if y["treatment"] == x["treatment"])["calls"][load].get(k, 0) for _, _, r in mine) for k in names]
                calls[x["treatment"]] = sum(v); print(f"| {x['treatment'] or '(none)'} | " + " | ".join(f"{y:.3f}" for y in v) + " |")
        counted = [r for _, _, r in mine if all(x["instructions"][load] for x in r["rows"])]
        ins = [effects(r, lambda x: x["instructions"][load][r["spread"][load][0] > STEADY]) for r in counted]
        cpu, wall = ([effects(r, lambda x: st.median(c[load] for c in x[k])) for _, _, r in mine] for k in ("cpu", "wall"))
        print("\n| effect | instructions %, each runner | CPU time % (95 % over runners) | wall time % |\n|---|---|---|---|")
        for e in cpu[0]:
            tc, m, h = interval([x[e] for x in cpu]); tw, mw, hw_ = interval([x[e] for x in wall])
            print(f"| {e} | " + (", ".join(f"{pct(x[e]):+.2f}" for x in ins) or "no counter") + f" | {tc} | {tw} |")
            if " x " not in e:
                fewer = calls and calls[e] < calls[""] - 0.05
                verdict.setdefault(e, []).append((f"{system} {kind}/{load}", st.median(x[e] for x in ins) if ins else None, fewer, m - h > 0, mw + hw_ < 0))
print("\n## Verdict\n\nWins: fewer system calls, or at least 0.5 % fewer instructions. Loses: more than 0.2 % more instructions, or CPU time wholly above zero.\n")
for e, rows in verdict.items():
    print(f"- {e}: wins on " + (", ".join(w + (" (calls)" if f else "") + (" (wall time too)" if q else "") for w, i, f, s, q in rows if (f or i is not None and pct(i) <= -0.5) and not s) or "nothing") + "; loses on " + (", ".join(w for w, i, f, s, q in rows if s or i is not None and pct(i) > 0.2) or "nothing"))
