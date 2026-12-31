#!/usr/bin/env python3
"""analyze.py DIR: DIR/block-*/ of measure.py's files into one report. Arms a and b are Perry; with one build in both (A/A), their
difference is the noise of the method."""
import collections, glob, json, math, os, statistics as st, sys
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__))); from groups import group, plain
blocks = sorted(glob.glob(sys.argv[1] + "/block-*"))
data = {}
for b in blocks:
    for f in glob.glob(b + "/*.json"): data[os.path.basename(b), os.path.basename(f)[:-5]] = json.load(open(f))
if not blocks or not data: sys.exit("::error::nothing was measured")
arms = json.load(open(glob.glob(sys.argv[1] + "/*/arms.json")[0])); AA = arms["a"] == arms["b"]
rows = lambda phase: [dict(r, block=b) for (b, p), d in sorted(data.items()) if p == phase for r in d["rows"]]
T = {1: 12.71, 2: 4.30, 3: 3.18, 4: 2.78, 5: 2.57, 6: 2.45, 7: 2.36, 8: 2.31, 9: 2.26, 10: 2.23, 11: 2.20, 12: 2.18, 13: 2.16, 14: 2.14}
def table(head, lines): print("\n| " + " | ".join(head) + " |\n|" + "---|" * len(head)); [print("| " + " | ".join(map(str, l)) + " |") for l in lines]; print()
def num(x): return "-" if x is None else f"{x:,.0f}" if abs(x) >= 100 else f"{x:.1f}" if abs(x) >= 10 else f"{x:.2f}" if abs(x) >= 1 else f"{x:.3f}"
med = lambda xs: st.median(xs) if xs else None
def pick(rs, load, arm, key): return [r[key] for r in rs if r["load"] == load and r["arm"] == arm and r.get(key) is not None]
def spread(xs): return num(med(xs)) + (f" ({num(min(xs))} to {num(max(xs))})" if len(xs) > 1 else "") if xs else "-"

print(f"# Baseline\n\nPerry a: `{arms['a']}`, Perry b: `{arms['b']}`" + (" (the same build twice, A/A)" if AA else "") + f"; Node {arms['node']}.\n\n## Machines")
table(["runner", "CPU", "cores", "L3 MB", "image", "server / load / db CPUs", "steal s"], [[os.path.basename(b), (h := data.get((os.path.basename(b), "hw-info"), {})).get("cpu_model"), h.get("cores"), (h.get("l3_bytes") or 0) >> 20, f"{h.get('image')} {h.get('image_version')}", " / ".join(data.get((os.path.basename(b), "time"), {}).get(k, "?") for k in ("server_cpus", "load_cpu", "db_cpu")), num(sum(r.get("steal_s", 0) for r in data.get((os.path.basename(b), "time"), {"rows": []})["rows"]))] for b in blocks])

time, mem, count, prof, check = (rows(p) for p in ("time", "memory", "count", "profile", "check"))
loads = list(dict.fromkeys(l for (b, p), d in data.items() if p in ("time", "check") for l in d.get("loads", [])))
order = ["http-fixed", "http-json", "http-web", "next-api", "next-db", "next-page", "react", "pg-select1", "pg-1-row", "pg-100-rows", "pg-1000-rows", "wire-100-rows", "wire-1000-rows"]; loads.sort(key=order.index)
for r in time: r["cpu_ms"] = r["user_ms"] + r["sys_ms"] if "user_ms" in r else None

print("## Answers and errors")
table(["row", "arm", "answers", "different from Node", "failed requests", "failed runs"], [[l, arm, sum(pick(check, l, arm, "answers")), sum(pick(check, l, arm, "different")), sum(pick(time, l, arm, "bad")), sum(1 for r in time + mem + count + prof + check if r["load"] == l and r["arm"] == arm and r.get("error"))] for l in loads for arm in ("node", "a", "b")])

print("## CPU time of one request or operation, ms (median over all rounds; ratio: median of the runners' ratios, with their range)")
lines = []
for l in loads:
    n, p = (lambda k: pick(time, l, "node", k)), (lambda k: pick(time, l, "a", k) + (pick(time, l, "b", k) if AA else []))
    ratios = []
    for b in {r["block"] for r in time}:
        here = [r for r in time if r["block"] == b]; x, y = pick(here, l, "node", "cpu_ms"), pick(here, l, "a", "cpu_ms") + (pick(here, l, "b", "cpu_ms") if AA else [])
        if x and y: ratios.append(med(y) / med(x))
    lines.append([l, num(med(n("user_ms"))), num(med(n("sys_ms"))), spread(n("cpu_ms")), num(med(p("user_ms"))), num(med(p("sys_ms"))), spread(p("cpu_ms")), spread(ratios), num((med(p("cpu_ms")) or 0) - (med(n("cpu_ms")) or 0))])
table(["row", "Node user", "Node system", "Node CPU", "Perry user", "Perry system", "Perry CPU", "Perry / Node", "Perry - Node, ms"], lines)

print("## Requests a second and latency at 10 connections (rows react and wire: one at a time)")
table(["row", "Node req/s", "Perry req/s", "Node p50 / p99 ms", "p99 / p50", "Perry p50 / p99 ms", "p99 / p50"], [[l, num(med(n("rps"))), num(med(p("rps"))), f"{num(med(n('p50')))} / {num(med(n('p99')))}", num(med(n("p99")) / med(n("p50"))), f"{num(med(p('p50')))} / {num(med(p('p99')))}", num(med(p("p99")) / med(p("p50")))] for l in loads for n, p in [((lambda k: pick(time, l, "node", k)), (lambda k: pick(time, l, "a", k) + (pick(time, l, "b", k) if AA else [])))] if n("rps") and p("rps")])

print("## Resident memory, MB")
table(["row", "Node idle", "peak", "30 s after", "Perry idle", "peak", "30 s after"], [[l] + [spread(pick(mem, l, "node", k)) for k in ("idle_mb", "peak_mb", "after30_mb")] + [spread(pick(mem, l, "a", k) + (pick(mem, l, "b", k) if AA else [])) for k in ("idle_mb", "peak_mb", "after30_mb")] for l in loads])

print("## Instructions of one request or operation, thousands")
print("\n`perf stat` counts the real load, user and kernel; Callgrind counts user instructions of a short run, for Node with its compiler and before the last optimizations.")
k = lambda xs: spread([x / 1000 for x in xs])
table(["row", "how", "Node user", "Perry a user", "Perry b user", "Perry / Node", "Node kernel", "Perry kernel"], [[l, how, k(u("node")), k(u("a")), k(u("b")), num(med(u("a")) / med(u("node"))) if u("node") and u("a") else "-", k(pick(c, l, "node", "kernel_instructions")), k(pick(c, l, "a", "kernel_instructions"))] for how in ("perf stat", "callgrind") for c in [[r for r in count if r.get("how") == how]] for l in loads for u in [lambda arm: pick(c, l, arm, "user_instructions")] if u("node") or u("a")])

print("## " + ("Noise: Perry b against Perry a, the same build" if AA else "Perry b against Perry a"))
print("\nPairs of one round on one runner. 'Smallest change': the distance of the mean from zero plus half of its 95 % interval; a smaller difference of two builds is not shown by one run of this workflow.")
lines = []
for l in loads:
    cells = [l]
    for key in ("cpu_ms", "rps", "p50", "p99"):
        at = {(r["block"], r["round"], r["arm"]): r[key] for r in time if r["load"] == l and r.get(key)}
        d = [math.log(v / at[b, r, "a"]) for (b, r, arm), v in at.items() if arm == "b" and (b, r, "a") in at]
        if len(d) < 3: cells += ["-", "-"]; continue
        half = T.get(len(d) - 1, 2.0) * st.stdev(d) / math.sqrt(len(d)); cells += [f"{100 * st.mean(d):+.1f} ± {100 * half:.1f}", f"{100 * (abs(st.mean(d)) + half):.1f}"]
    c = [math.log(pick(count, l, "b", "user_instructions")[-1] / pick(count, l, "a", "user_instructions")[-1])] if pick(count, l, "a", "user_instructions") and pick(count, l, "b", "user_instructions") else None
    lines.append(cells + [f"{100 * c[0]:+.2f}" if c else "-"])
table(["row", "CPU time b/a, %", "smallest change, %", "req/s, %", "smallest", "p50, %", "smallest", "p99, %", "smallest", "instructions b/a, %"], lines)

print("## Profile: CPU time by the function that ran, µs of one request or operation")
total = collections.Counter()
for l in loads:
    got = {r["arm"]: r for r in prof if r["load"] == l and r.get("functions")}
    if "a" not in got: continue
    cpu = {arm: 1000 * (med(pick(time, l, arm, "cpu_ms")) or got[arm]["cpu_ms"]) for arm in got}
    g = {arm: collections.Counter() for arm in got}
    for arm, r in got.items():
        for f, n in r["functions"].items(): g[arm][group(f, arm == "node" or arms["a"] == arms["node"])] += n * cpu[arm] / r["samples"]
    names = sorted(set().union(*g.values()), key=lambda x: -(g["a"][x] - g.get("node", {}).get(x, 0)))
    print(f"\n### {l}: " + ", ".join(f"{arm} {cpu[arm]:,.1f} µs, {got[arm]['samples']} samples" for arm in got))
    table(["group", "Perry a", "share", "share b", "Node", "Perry - Node", "part of the gap"], [[x, num(g["a"][x]), f"{100 * g['a'][x] / cpu['a']:.1f} %", f"{100 * g['b'][x] / cpu['b']:.1f} %" if "b" in g else "-", num(g["node"][x]) if "node" in g else "-", num(g["a"][x] - g["node"][x]) if "node" in g else "-", f"{100 * (g['a'][x] - g['node'][x]) / (cpu['a'] - cpu['node']):.0f} %" if "node" in g and cpu["a"] != cpu["node"] else "-"] for x in names])
    for arm in ("a", "node"):
        if arm in got: print(f"Top functions, {arm}: " + "; ".join(f"`{plain(f.split(chr(9), 1)[1])[-90:]}` {100 * n / got[arm]['samples']:.1f} %" for f, n in list(got[arm]["functions"].items())[:25]) + "\n")
skipped = [(b, p, d["skipped"]) for (b, p), d in data.items() if isinstance(d, dict) and d.get("skipped")]
if skipped: print("## Left out for lack of time\n"); [print(f"- {b} {p}: {', '.join(s)}") for b, p, s in skipped]
