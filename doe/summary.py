#!/usr/bin/env python3
"""summary.py DIR: every result of one run of the experiment, change against base."""
import collections, glob, json, statistics as st, sys
d = sys.argv[1]; A = ["note", "tune", "both", "full", "all"]; load = lambda p: [r for f in sorted(glob.glob(f"{d}/**/{p}", recursive=True)) for r in json.load(open(f))]
print("## Idle server: MB (median of 3, highest)")
g = collections.defaultdict(list)
for r in load("idle.json"): g[r["series"], r["arm"]].append(r)
for (s, a), rs in sorted(g.items()): print(s, f"{a:7}", *(f"{k} {st.median(x[k] for x in rs):.1f}/{max(x[k] for x in rs):.1f}" for k in ("rss_max", "rss_median", "rss_end", "old_max", "jumps", "largest_free", "rests")), rs[0]["kinds"])
print("\n## Programs: instructions, percent against base")
c = {(r["program"], r["arm"]): r.get("instructions") for r in load("pcount*.json")}
for n in sorted({n for n, _ in c}):
    if c.get((n, "base")): print(f"{n:34} {c[n, 'base'] / 1e6:10.0f} M", *(f"{a} {100 * (c[n, a] / c[n, 'base'] - 1):+7.2f}" if c.get((n, a)) else f"{a} -" for a in A))
print("\n## Programs: median CPU time and peak RSS, percent against base; minors+fulls")
t = collections.defaultdict(list); k = {}
for r in load("ptime*.json"):
    if r["round"] >= 0: t[r["program"], r["arm"]].append(r)
    else: k[r["program"], r["arm"]] = f"{r['minor']}+{r['full']}" + ("" if r["same"] else " OUTPUT DIFFERS")
for n in sorted({n for n, _ in t}):
    m = {a: [st.median(r[key] for r in t[n, a]) for key in ("cpu_ms", "rss_mb")] for a in ["base", *A]}
    print(f"{n:34} {m['base'][0]:7.0f} ms {m['base'][1]:6.0f} MB", *(f"{a} {100 * (m[a][0] / m['base'][0] - 1):+6.1f} {100 * (m[a][1] / m['base'][1] - 1):+6.1f}" for a in A), "| " + " ".join(k.get((n, a), "?") for a in ["base", *A]))
print("\n## Servers and database clients: user instructions of one operation, and CPU ms, percent against base")
for name, key in (("count.json", "user_instructions"), ("time.json", "user_ms")):
    v = collections.defaultdict(list)
    for f in glob.glob(f"{d}/**/{name}", recursive=True):
        for r in json.load(open(f))["rows"]:
            if r.get(key) and r.get("how", "callgrind") == "callgrind": v[r["load"], r["arm"]].append(r[key])
    for l in sorted({l for l, _ in v}):
        if v.get((l, "base")): b = st.median(v[l, "base"]); print(f"{name[:5]} {l:16} {b:12.3f}", *(f"{a} {100 * (st.median(v[l, a]) / b - 1):+6.2f}" for a in A if v.get((l, a))))
