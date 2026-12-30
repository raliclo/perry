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
print("## Runners\n\n| runner | CPU | arch | cores | L3 MB | image |\n|---|---|---|---|---|---|")
for name, hw, _ in blocks: print(f"| {name} | {hw['cpu_model']} | {hw['arch']} | {hw['cores']} | {(hw['l3_bytes'] or 0) >> 20} | {hw['image']} {hw['image_version']} |")
pct = lambda x: 100 * (math.exp(x) - 1)


def effects(result, value):
    """Main effects of the log of value(row): the mean with the factor on minus
    the mean with it off. Interactions: how much one factor changes the effect
    of the other, halved, the usual convention."""
    on = [set(filter(None, r["treatment"].split(","))) for r in result["rows"]]
    y = [math.log(value(r)) for r in result["rows"]]
    out = {}
    for k in (1, 2):
        for c in itertools.combinations(result["factors"], k):
            sign = [math.prod(1 if f in s else -1 for f in c) for s in on]
            out[" x ".join(c)] = sum(s * v for s, v in zip(sign, y)) / (len(y) / 2)
    return out


def pairs(result, value, effect):
    """The effect once for every setting of the other factors. A whole
    collection falls into some counting runs and not into others, so the
    median of the pairs is the answer, and the mean is not."""
    have = {frozenset(filter(None, r["treatment"].split(","))): math.log(value(r)) for r in result["rows"]}
    fs = effect.split(" x ")
    if len(fs) == 1: return [v - have[s - {effect}] for s, v in have.items() if effect in s]
    f, g = fs
    return [(v - have[s - {f}] - have[s - {g}] + have[s - {f, g}]) / 2 for s, v in have.items() if f in s and g in s]


keys = sorted({(r["kind"], r["facts"], l) for _, _, rs in blocks for r in rs for l in r["loads"]})
verdict = {}
for kind, facts, load in keys:
    mine = [(n, hw, r) for n, hw, rs in blocks for r in rs if (r["kind"], r["facts"]) == (kind, facts) and load in r["loads"]]
    print(f"\n## {kind} / {load}, whole-program facts {facts}\n")
    empty = lambda r: next(x for x in r["rows"] if not x["treatment"])
    counted = [(n, hw, r, effects(r, lambda x: x["instructions"][load])) for n, hw, r in mine if empty(r)["instructions"][load]]
    timed = [(n, hw, r, effects(r, lambda x: st.median(c[load] for c in x["cpu"]))) for n, hw, r in mine]
    for n, hw, r, _ in timed:
        base, node = st.median(c[load] for c in empty(r)["cpu"]), st.median(c[load] for c in r["node_cpu"])
        count, twice = empty(r)["instructions"][load], r["again"][load]
        print(f"- {n}: {count or 0:,.0f} instructions a unit (counted twice: {pct(math.log(twice / count)) if count else 0:+.2f} %), CPU {base * 1e6:,.0f} us, Node {node * 1e6:,.0f} us")
    names = list(timed[0][3])
    print("\n| effect | " + " | ".join(f"{n} instr. %" for n, *_ in counted) + " | same sign | CPU time % (95 % interval over runners) |\n|" + "---|" * (len(counted) + 3))
    for e in names:
        c, t = [x[3][e] for x in counted], [x[3][e] for x in timed]
        noise = max((abs(math.log(r["again"][load] / empty(r)["instructions"][load])) for _, _, r, _ in counted), default=0)
        same = bool(c) and (all(v < 0 for v in c) or all(v > 0 for v in c)) and min(map(abs, c)) > noise
        half = T.get(len(t), 1.96) * st.stdev(t) / math.sqrt(len(t)) if len(t) > 1 else float("inf")
        m = st.mean(t); span = f"{pct(m):+.1f} ({pct(m - half):+.1f} to {pct(m + half):+.1f})" if len(t) > 1 else f"{pct(m):+.1f} (one runner)"
        print(f"| {e} | " + " | ".join(f"{pct(v):+.2f}" for v in c) + f" | {'yes' if same else 'no'} | {span} |")
    archs = sorted({hw["arch"] for _, hw, _, _ in counted})
    print("\nInstructions, median over the pairs, and how many pairs lie within 0.5 points of it:\n\n| effect | " + " | ".join(archs) + " |\n|" + "---|" * (len(archs) + 1))
    for e in names:
        cells, meds = [], []
        for arch in archs:
            p = [pct(v) for _, hw, r, _ in counted if hw["arch"] == arch for v in pairs(r, lambda x: x["instructions"][load], e)]
            m = st.median(p); near = sum(abs(v - m) < 0.5 for v in p)
            cells.append(f"{m:+.2f} ({near} of {len(p)})"); meds.append(m if 2 * near > len(p) else math.nan)
        print(f"| {e} | " + " | ".join(cells) + " |")
        if " x " not in e:
            t = [x[3][e] for x in timed]; slower = len(t) > 1 and st.mean(t) - T.get(len(t), 1.96) * st.stdev(t) / math.sqrt(len(t)) > 0
            verdict.setdefault(e, []).append((bool(meds) and all(m <= -0.5 for m in meds), slower, f"{kind}/{load}"))
    print("\nBy CPU model, instructions % and CPU time %:\n")
    for model in sorted({(hw["cpu_model"], hw["arch"]) for _, hw, _, _ in timed}):
        at = lambda xs, e: [x[3][e] for x in xs if (x[1]["cpu_model"], x[1]["arch"]) == model]
        print(f"- {model[0]} ({model[1]}): " + "; ".join(f"{e} {pct(st.mean(at(counted, e))) if at(counted, e) else float('nan'):+.2f} / {pct(st.mean(at(timed, e))):+.1f}" for e in names if " x " not in e))
print("\n## Winners\n\nA factor wins where the median counts at least 0.5 % fewer instructions on each architecture, more than half of the pairs agree with it, and the interval of its CPU time is not wholly above zero. Read the interactions before you combine two.\n")
for e, rows in verdict.items():
    won = [w for ok, slower, w in rows if ok and not slower]
    print(f"- {e}: " + (", ".join(won) if won else "nowhere"))
