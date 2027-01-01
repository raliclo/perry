"""recheck.py CANDIDATES OUT REPEATS SECONDS: each candidate alone, several times, with its whole output."""
import json, shutil, sys, tempfile, time
from pathlib import Path
from lib import P, ROOT, context
cand, out, repeats, limit = json.loads(Path(sys.argv[1]).read_text(encoding="utf-8")), Path(sys.argv[2]), int(sys.argv[3]), float(sys.argv[4])
out.mkdir(parents=True, exist_ok=True)
paths = {P.case_id(ROOT, p): p for s in ("language", "node-suite") for _, p in P.select(ROOT, [s])}
cases = [(r["id"], paths[r["id"]]) for r in cand["candidates"] if r["id"] in paths]
scratch = Path(tempfile.mkdtemp())
ctx = context(scratch, 1)
companions = P.start_companions(ROOT, P.plan_cases(cases, "fast")[4]) if cases else []
start, rows = time.monotonic(), {}
for cid, path in cases:
    runs = []
    built = P.precompile(ctx, cid, path)
    for n in range(repeats):
        if time.monotonic() - start > limit: break
        status, detail = P.run_case(ctx, cid, path, built, keep=True)
        runs.append([status, detail[:600], ctx["times"].get(cid, {})])
        if built and (n == 0 or status != "pass"):
            for name in ("node", "perry", "compile"):
                f = built[0] / name
                if f.is_file():
                    data = f.read_bytes()
                    (out / f"{cid.replace('/', '__')}.{n}.{name}.txt").write_bytes(data[:20000] + (b"\n...\n" + data[-20000:] if len(data) > 40000 else data[20000:]))
        if status in ("compile_fail", "skipped"): break
    if built: shutil.rmtree(built[0], ignore_errors=True)
    rows[cid] = runs
    print(cid, " ".join(r[0] for r in runs) or "NOT REACHED", "|", next((r[1][:200] for r in runs if r[0] != "pass"), ""), flush=True)
for c in companions: c.kill()
(out / "recheck.json").write_text(json.dumps(rows, indent=1), encoding="utf-8")
print(len(cases), "of", len(cand["candidates"]), "candidates exist in this checkout")
