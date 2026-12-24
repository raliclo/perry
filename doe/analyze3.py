#!/usr/bin/env python3
"""analyze3.py DIR: DIR holds one folder per runner with hw-info.json and the
result files of run.py. Effects are in percent; minus is less work. Every
runner is a block, and nothing is compared between two of them. Exits 1 when a
runner has no HW_INFO."""
import glob, json, math, os, statistics as st, sys

T = {2: 12.71, 3: 4.30, 4: 3.18, 5: 2.78, 6: 2.57, 7: 2.45, 8: 2.36}  # two-sided 95 %, by number of blocks
BASE, NEW = "httpbase,streamwire", ["fetchowner", "streamstate", "strloop"]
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
won = {}

print("\n## Instructions, collector of idle time off")
for n, hw, r in of("count"):
    print(f"\n### {r['kind']}, {n} ({hw['arch']})\n")
    for l, s in r["spread"].items(): print(f"- {l}: four counts of `{BASE}` differ by {100 * s:.3f} %" + ("" if l in r["loads"] else ": NOT STEADY, no effect is given"))
    if not r["loads"]: continue
    got = {**r["instructions"], BASE: {l: [st.median(x[l][i] for x in r["repeats"]) for i in (0, 1)] for l in r["loads"]}}
    line = lambda text, f: print(f"| {text} | " + " | ".join(f(l) for l in r["loads"]) + " |")
    print(); line("", str); print("|---|" + "---|" * len(r["loads"]))
    line("instructions a unit, nothing on", lambda l: f"{got[''][l][0]:,.0f}")
    line("of them in the collector", lambda l: f"{100 * got[''][l][1] / got[''][l][0]:.1f} %")

    def versus(on, off):
        """All instructions, and in brackets those outside the collector."""
        def cell(l):
            (x, xg), (y, yg) = got[on][l], got[off][l]
            return f"{100 * (x / y - 1):+.2f} ({100 * ((x - xg) / (y - yg) - 1):+.2f})"
        return cell
    line("both of the base against nothing", versus(BASE, ""))
    for t in got:
        if "readstream" in t and t.count(",") == 2: line("readstream, base on", versus(t, BASE))
    if r["kind"] != "next": continue
    everything = max(got, key=len)
    line("everything against nothing", versus(everything, ""))
    line("everything against the base", versus(everything, BASE))
    key = lambda fs: ",".join([BASE] + [f for f in NEW if f in fs])
    subsets = [{f for i, f in enumerate(NEW) if k >> i & 1} for k in range(8)]
    log = lambda fs, l, i: math.log(got[key(fs)][l][0] - i * got[key(fs)][l][1])
    for f in NEW:
        def main(l):
            d = [[log(s | {f}, l, i) - log(s, l, i) for s in subsets if f not in s] for i in (0, 1)]
            won.setdefault(f, {}).setdefault(l, {})[hw["arch"]] = pct(st.mean(d[0]))
            return f"{pct(st.mean(d[0])):+.2f} ({pct(st.mean(d[1])):+.2f}), pairs {pct(min(d[0])):+.2f} to {pct(max(d[0])):+.2f}"
        line(f, main)
    for f, g in ((NEW[0], NEW[1]), (NEW[0], NEW[2]), (NEW[1], NEW[2])):
        line(f"{f} x {g}", lambda l: f"{pct(st.mean(log(s | {f, g}, l, 0) - log(s | {f}, l, 0) - log(s | {g}, l, 0) + log(s, l, 0) for s in subsets if not s & {f, g}) / 2):+.2f}")

print("\n## CPU time, normal setting, median of the pairs of each runner")
timed = of("time")
for kind, l in sorted({(r["kind"], l) for _, _, r in timed for l in r["loads"]}):
    print(f"\n### {kind} / {l}\n")
    mine = [(n, hw, r) for n, hw, r in timed if r["kind"] == kind and l in r["loads"]]
    for n, hw, r in mine: print(f"- {n}: nothing on {1e6 * st.median(x[l] for x in r['cpu']['']):,.0f} us, Node {1e6 * st.median(x[l] for x in r['node_cpu']):,.0f} us")
    everything = max(mine[0][2]["cpu"], key=len)
    print("\n| | " + " | ".join(f"{n}, {hw['cpu_model']}" for n, hw, _ in mine) + " | mean, 95 % interval over the runners |\n|---|" + "---|" * (len(mine) + 1))
    for text, on, off in (("base against nothing", BASE, ""), ("everything against the base", everything, BASE), ("everything against nothing", everything, "")):
        e = [st.median(math.log(x[l] / y[l]) for x, y in zip(r["cpu"][on], r["cpu"][off])) for _, _, r in mine]
        half = T.get(len(e), 1.96) * st.stdev(e) / math.sqrt(len(e)) if len(e) > 1 else math.inf
        span = f" ({pct(st.mean(e) - half):+.1f} to {pct(st.mean(e) + half):+.1f})" if len(e) > 1 else " (one runner)"
        print(f"| {text} | " + " | ".join(f"{pct(x):+.1f}" for x in e) + f" | {pct(st.mean(e)):+.1f}{span} |")

print("\n## Verdict by instructions\n\nA factor wins with at least 0.5 % fewer on one path of the Next app on both architectures, and on no path more than 0.2 % more. Parity and the CPU time of the sum are judged apart.\n")
for f in NEW:
    paths = won.get(f, {})
    both = [l for l, x in paths.items() if len(x) == 2 and max(x.values()) <= -0.5]
    worse = [l for l, x in paths.items() if max(x.values()) > 0.2]
    if not paths or any(len(x) < 2 for x in paths.values()) or len(paths) < 4: print(f"- {f}: not every path has a steady count on both architectures; ", end="")
    else: print(f"- {f}: ", end="")
    print(("wins on " + ", ".join(both) if both and not worse else "does not win") + (f"; more work on {', '.join(worse)}" if worse else ""))
