#!/usr/bin/env python3
"""trace.py APPDIR OUT.tsv: the slow property reads of one request of each kind of page (mean of 10, difference of two runs)."""
import collections, os, sys
sys.argv = ["counts.py", os.path.dirname(os.path.abspath(sys.argv[1])), "/dev/null", "none", f"trace={os.path.basename(os.path.abspath(sys.argv[1]))}:trace"] + sys.argv[2:]
OUTFILE = sys.argv.pop()
src = open(os.path.join(os.path.dirname(os.path.abspath(__file__)), "counts.py")).read().split("for kind in (k for k")[0]
exec(src)
rows = []
leg, sw = T["trace"]; prog = program(leg, "next"); loads = PROGRAMS["next"]
def reads(more):
    text = session([prog], os.path.dirname(prog), [(p, 30 + (10 if l == more else 0)) for l, (p, _, _) in loads.items()], sw)[1]
    return collections.Counter(l[9:] for l in text.splitlines() if l.startswith("DOE_READ "))
start = reads(None)
with open(OUTFILE, "w") as f:
    for load in loads:
        c = reads(load); c.subtract(start); total = 0
        for k, n in sorted(c.items(), key=lambda x: -x[1]):
            if n: f.write("\t".join([load, f"{n / 10:.1f}", *k.split(" ")]) + "\n"); total += n / 10
        print("READS", load, round(total, 1))
