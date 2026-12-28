#!/usr/bin/env python3
"""analyze.py DIR...: one directory per runner (hw-info.json, compile.jsonl, rounds.jsonl, count.jsonl).
Effect of a factor = mean difference of log(metric) between on and off, per round; interval over rounds (t, 95 %)."""
import collections, glob, itertools, json, math, os, statistics as st, sys
TQ = {4: 2.776, 9: 2.262, 11: 2.201, 14: 2.145, 19: 2.093, 23: 2.069, 29: 2.045, 35: 2.030, 39: 2.023, 47: 2.012, 59: 2.001}
tq = lambda df: next((v for k, v in sorted(TQ.items()) if k >= df), 1.96) if df > 4 else 2.776
F = "NRDFC"; groups = collections.defaultdict(list)
def load(p): return [json.loads(l) for l in open(p)] if os.path.exists(p) else []
def cpu(o):
    if isinstance(o, dict):
        for k, v in o.items():
            if isinstance(v, str) and ("cpu" in k.lower() or "model" in k.lower() or "brand" in k.lower()) and any(x in v for x in ("Intel", "AMD", "Apple", "EPYC", "Xeon")): return v
            r = cpu(v)
            if r: return r
    if isinstance(o, list):
        for v in o:
            r = cpu(v)
            if r: return r
for d in sys.argv[1:]:
    h = d + "/hw-info.json"
    if not os.path.exists(h) or not cpu(json.load(open(h))): sys.exit(f"STOP: no hardware record in {d}")
    groups[cpu(json.load(open(h)))].append(d)
print("CPU models:"); [print(f"  {m}: {len(ds)} runner(s) {[os.path.basename(x.rstrip('/')) for x in ds]}") for m, ds in groups.items()]
def effects(rows, metric):
    by = collections.defaultdict(dict)
    for r in rows:
        if r["t"] != "node" and r["t"] and r.get(metric): by[r["block"]][r["t"]] = math.log(r[metric])
    full = [b for b in by.values() if len(b) == 16]; out = {}
    names = list(F) + ["".join(p) for p in itertools.combinations(F, 2)]
    for x in names:
        s = lambda t: math.prod(1 if c in t else -1 for c in x)
        v = [sum(s(t) * y for t, y in b.items()) / 8 for b in full]
        if v:
            m = st.mean(v); ci = tq(len(v) - 1) * st.stdev(v) / math.sqrt(len(v)) if len(v) > 1 else float("nan")
            out[x] = ((math.exp(m) - 1) * 100, ci * 100, len(v))
    return out
for m, ds in groups.items():
    print(f"\n=== {m}")
    rows, cnt, comp = [], [], []
    for d in ds:
        for r in load(d + "/rounds.jsonl"): r["block"] = (d, r["round"]); rows.append(r)
        c = collections.defaultdict(dict)
        for r in load(d + "/count.jsonl"): c[r["t"], r["src"], r["case"]][r["n"]] = r["instr"]
        for (t, s, v), q in c.items():
            if len(q) == 2:
                a, b = sorted(q); cnt.append({"t": t, "src": s, "case": v, "block": d, "instr": (q[b] - q[a]) / (b - a)})
            elif q: cnt.append({"t": t, "src": s, "case": v, "block": d, "instr": list(q.values())[0]})
        for r in load(d + "/compile.jsonl"): r["block"] = d; comp.append(r)
    wrong = sum(1 for r in rows if r["rc"]); print("runs", len(rows), "failed", wrong)
    for s, v in sorted({(r["src"], r["case"]) for r in rows}):
        sel = [r for r in rows if (r["src"], r["case"]) == (s, v)]; csel = [r for r in cnt if (r["src"], r["case"]) == (s, v)]
        for metric, data in (("instr", csel or sel), ("ms", sel), ("cycles", sel), ("rss", sel), ("peak", sel)):
            e = effects(data, metric)
            if not e: continue
            med = lambda t: st.median([r[metric] for r in data if r["t"] == t and r.get(metric)] or [float("nan")])
            top = " ".join(f"{x} {a:+.1f}±{c:.1f}" for x, (a, c, _) in e.items() if len(x) == 1)
            inter = " ".join(f"{x} {a:+.1f}±{c:.1f}" for x, (a, c, _) in e.items() if len(x) == 2 and abs(a) > max(1, 0 if c != c else c))
            print(f"{s}/{v:9} {metric:6} node {med('node'):.4g} base {med(''):.4g} all {med('NRDFC'):.4g} | {top} | {inter} | blocks {e['N'][2]}")
    print("-- size bytes and compile seconds against the base")
    for s in sorted({r["src"] for r in comp}):
        q = lambda c, k: st.median([r[k] for r in comp if r["src"] == s and r["comp"] == c])
        print(s, " ".join(f"{c}:{q(c, 'size') - q('0', 'size'):+d}B/{(q(c, 'secs') / q('0', 'secs') - 1) * 100:+.1f}%" for c in ("N", "R", "D", "NRD") if any(r["comp"] == c for r in comp)))
