"""candidates.py REPORTS_DIR OS OUT: cases worse with the new collector, from the shard reports and logs."""
import json, re, sys
from pathlib import Path
base, osname, out = Path(sys.argv[1]), sys.argv[2], Path(sys.argv[3])
def arm(name):
    res, detail, files = {}, {}, 0
    for d in sorted(base.glob(f"parity-{osname}-{name}-*")):
        for f in d.glob("*.json"):
            files += 1
            for r in json.loads(f.read_text(encoding="utf-8"))["results"]:
                res[r["id"]] = r["status"]
        for f in d.glob("*.log"):
            for line in f.read_text(encoding="utf-8", errors="replace").splitlines():
                m = re.match(r"\[\d+/\d+\] (\w+)\s+(\S+)(?: \((.*))?", line)
                if m: detail[m[2]] = (m[3] or "")[:400]
    return res, detail, files
old, od, nf_old = arm("old"); new, nd, nf_new = arm("new")
rows = []
for cid, s in sorted(new.items()):
    o = old.get(cid, "absent")
    if s in ("pass", "skipped", "node_fail"): continue
    if o in ("pass", "absent", "node_fail", "skipped") or (s == "crash" and o != "crash"):
        rows.append({"id": cid, "new": s, "old": o, "new_detail": nd.get(cid, ""), "old_detail": od.get(cid, "")})
count = lambda r: {s: sum(v == s for v in r.values()) for s in sorted(set(r.values()))}
both = old.keys() & new.keys()
fixed = sorted(c for c in both if new[c] == "pass" and old[c] not in ("pass", "node_fail", "skipped"))
summary = {"os": osname, "reports": [nf_old, nf_new], "cases": [len(old), len(new), len(both)],
           "old": count(old), "new": count(new), "candidates": rows, "only_red_old": fixed}
out.write_text(json.dumps(summary, indent=1), encoding="utf-8")
print(json.dumps({k: v for k, v in summary.items() if k not in ("candidates", "only_red_old")}))
print(len(rows), "candidates,", len(fixed), "red only with the old collector")
for r in rows: print(f"{r['old']:>10} -> {r['new']:<12} {r['id']} ({r['new_detail'][:160]})")
if not nf_old or not nf_new or not both: sys.exit("no reports")
