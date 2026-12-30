#!/usr/bin/env python3
"""analyze.py DIR: DIR holds one folder per runner with hw-info.json and the
result files. Effects are in percent; minus is less work. Every runner is a
block, and nothing is compared between two of them. Exits 1 when a runner has
no HW_INFO."""
import glob, json, math, os, statistics as st, sys

T = {2: 12.71, 3: 4.30, 4: 3.18, 5: 2.78, 6: 2.57, 7: 2.45, 8: 2.36}  # two-sided 95 %, by number of blocks
F = ["streambirth", "chunkdirect", "listenerslot"]; ALL = ",".join(F)
key = lambda s: ",".join(f for f in F if f in s)
SETS = [{f for i, f in enumerate(F) if k >> i & 1} for k in range(8)]
blocks = []
for d in sorted(p for p in glob.glob(sys.argv[1] + "/*") if os.path.isdir(p)):
    hw = d + "/hw-info.json"
    if not os.path.exists(hw): sys.exit(f"::error::{d} has no HW_INFO: no result of it may be used")
    results = [json.load(open(f)) for f in sorted(glob.glob(d + "/result-*.json"))]
    if not results: print(f"::warning::{d} measured nothing")
    blocks.append((os.path.basename(d), json.load(open(hw)), results))
if not blocks: sys.exit("::error::no runner measured anything")
print("## Runners\n\n| runner | CPU | arch | cores | L3 MB | image |\n|---|---|---|---|---|---|")
for n, hw, _ in blocks: print(f"| {n} | {hw['cpu_model']} | {hw['arch']} | {hw['cores']} | {(hw['l3_bytes'] or 0) >> 20} | {hw['image']} {hw['image_version']} |")
pct = lambda x: 100 * (math.exp(x) - 1)
of = lambda what: [(n, hw, r) for n, hw, rs in blocks for r in rs if r["what"] == what]
label = lambda r: r["kind"] + (f", compress {r['compress']}" if r["kind"] == "gz" else "")
won = {}

print("\n## Instructions, collector of idle time off\n\nIn brackets: without the collector's own functions.")
for n, hw, r in of("count"):
    L = r["loads"]; got = r["instructions"]
    print(f"\n### {label(r)}, {n} ({hw['arch']})\n")
    if r["kind"] != "units" and L:
        got[""] = {l: [st.median(x[l][i] for x in r["repeats"]) for i in (0, 1)] for l in L}
    for l, s in r["spread"].items(): print(f"- {l}: four counts differ by {100 * s:.3f} % without the collector" + ("" if s <= 0.001 else ": NOT STEADY") + f", by {100 * r.get('spread_whole', r['spread'])[l]:.3f} % with it" + ("" if r.get("spread_whole", r["spread"])[l] <= 0.001 else ": judged WITHOUT the collector"))
    if not L: continue
    line = lambda text, f: print(f"| {text} | " + " | ".join(f(l) for l in L) + " |")
    print(); line("", str); print("|---|" + "---|" * len(L))
    line("instructions a unit, nothing on", lambda l: f"{got[''][l][0]:,.0f}")
    line("of them in the collector", lambda l: f"{100 * got[''][l][1] / got[''][l][0]:.1f} %")
    log = lambda s, l, i: math.log(got[key(s)][l][0] - i * got[key(s)][l][1])
    line("all three", lambda l: f"{pct(log(set(F), l, 0) - log(set(), l, 0)):+.2f} ({pct(log(set(F), l, 1) - log(set(), l, 1)):+.2f})")
    if len(got) < 8: continue
    for f in F:
        def main(l):
            d = [[log(s | {f}, l, i) - log(s, l, i) for s in SETS if f not in s] for i in (0, 1)]
            if r["spread"][l] <= 0.001: won.setdefault(f, {}).setdefault((r["kind"], l), {})[hw["arch"]] = pct(st.mean(d[0 if r.get("spread_whole", r["spread"])[l] <= 0.001 else 1]))
            return f"{pct(st.mean(d[0])):+.2f} ({pct(st.mean(d[1])):+.2f}), pairs {pct(min(d[0])):+.2f} to {pct(max(d[0])):+.2f}"
        line(f, main)

print("\n## CPU time, normal setting, median of the pairs of each runner")
timed = of("time")
for kind, l in sorted({(label(r), l) for _, _, r in timed for l in r["loads"]}):
    mine = [(n, hw, r) for n, hw, r in timed if label(r) == kind and l in r["loads"]]
    print(f"\n### {kind} / {l}\n")
    for n, hw, r in mine: print(f"- {n}: nothing on {1e6 * st.median(x[l] for x in r['cpu']['']):,.2f} us, Node {1e6 * st.median(x[l] for x in r['node_cpu']):,.2f} us")
    e = [st.median(math.log(x[l] / y[l]) for x, y in zip(r["cpu"][ALL], r["cpu"][""])) for _, _, r in mine]
    half = T.get(len(e), 1.96) * st.stdev(e) / math.sqrt(len(e)) if len(e) > 1 else math.inf
    span = f" ({pct(st.mean(e) - half):+.1f} to {pct(st.mean(e) + half):+.1f})" if len(e) > 1 else " (one runner)"
    print("\n| | " + " | ".join(f"{n}, {hw['cpu_model']}" for n, hw, _ in mine) + " | mean, 95 % interval |\n|---|" + "---|" * (len(mine) + 1))
    print("| all three | " + " | ".join(f"{pct(x):+.1f}" for x in e) + f" | {pct(st.mean(e)):+.1f}{span} |")

print("\n## Next app, client takes gzip: `compress: false` against `true`, nothing on, same runner\n")
for n, hw, rs in blocks:
    pair = {(r["what"], r["compress"]): r for r in rs if r["kind"] == "gz"}
    for what in ("count", "time"):
        if (what, "0") not in pair or (what, "1") not in pair: continue
        off, on = pair[what, "0"], pair[what, "1"]
        for l in sorted(set(off["loads"]) & set(on["loads"])):
            if what == "count":
                x, y = (st.median(v[l][0] for v in r["repeats"]) for r in (off, on)); print(f"- {n} {l}: Perry {y:,.0f} to {x:,.0f} instructions a request ({100 * (x / y - 1):+.1f} %)")
            else:
                for who, rows in (("Perry", lambda r: r["cpu"][""]), ("Node", lambda r: r["node_cpu"])):
                    x, y = (1e6 * st.median(v[l] for v in rows(r)) for r in (off, on)); print(f"- {n} {l}: {who} {y:,.0f} to {x:,.0f} us CPU a request ({100 * (x / y - 1):+.1f} %)")

print("\n## Verdict by instructions\n\nA factor wins with at least 0.5 % fewer on one path of the Next app on both architectures, and nowhere more than 0.2 % more. Parity and the CPU time of the sum are judged apart.\n")
for f in F:
    paths = won.get(f, {}); nxt = {l: x for (k, l), x in paths.items() if k == "next"}
    whole = len(nxt) == 4 and all(len(x) == 2 for x in paths.values())
    both = [l for l, x in nxt.items() if len(x) == 2 and max(x.values()) <= -0.5]
    worse = [f"{k}/{l}" for (k, l), x in paths.items() if max(x.values()) > 0.2]
    print(f"- {f}: " + ("" if whole else "not every path has a steady count on both architectures; ") + ("wins on " + ", ".join(both) if both and not worse else "does not win") + (f"; more work on {', '.join(worse)}" if worse else ""))
