"""stress.py OUT COUNT: shifted1, shifted2 and COUNT language cases, three ways, standard output against Node."""
import json, os, re, subprocess, sys, tempfile, threading, time
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path
from lib import P, ROOT, context
out, count = Path(sys.argv[1]), int(sys.argv[2])
out.mkdir(parents=True, exist_ok=True)
MODES = {"plain": {}, "everyalloc": {"PHEAP_CMARK": "0", "PHEAP_STRESS": "everyalloc", "PHEAP_POISON": "1"},
         "everyslow": {"PHEAP_CMARK": "1", "PHEAP_STRESS": "everyslow", "PHEAP_FULL_EVERY": "3", "PHEAP_YOUNG": "2", "PHEAP_POISON": "1"}}
def usable(cid, path):
    text = path.read_text(encoding="utf-8", errors="replace")
    h = P.parse_headers(text)
    return not (h["skip"] or h["env"] or h["argv"] or h["node_argv"] or h["compile_argv"] or h["rlimit"]
                or P.expected_for(ROOT, cid)[0] or P.WASM.search(text) or cid.startswith("language/webassembly"))
pool_ = [c for c in P.select(ROOT, ["language"]) if usable(*c)]
picked = [pool_[i * len(pool_) // count] for i in range(count)]
mine = [(f"shifted{i}", ROOT / "newgc-ci" / f"shifted{i}.ts") for i in (1, 2)]
print(len(pool_), "usable language cases,", len(picked), "picked at equal distance", flush=True)
scratch = Path(tempfile.mkdtemp())
ctx = context(scratch, 4)
alone = threading.Lock()
def go(cmd, env, limit, stem):
    with open(f"{stem}.out", "wb") as o, open(f"{stem}.err", "wb") as e:
        t = time.monotonic()
        p = subprocess.Popen(cmd, stdout=o, stderr=e, stdin=subprocess.DEVNULL, env={**os.environ, "NO_COLOR": "1", "FORCE_COLOR": "0", **env}, cwd=ROOT)
        try: rc = p.wait(limit)
        except subprocess.TimeoutExpired: p.kill(); p.wait(); rc = "timeout"
    return rc, round(time.monotonic() - t, 2)
text = lambda f: P.normalize_unified_output(Path(f).read_text(encoding="utf-8", errors="replace").replace("\r\n", "\n"))
def one(case):
    cid, path = case
    stem = str(out / cid.replace("/", "__"))
    row = {"id": cid}
    nrc, _ = go(["node", "--experimental-strip-types", str(path)], {}, 60, stem + ".node")
    row["node"] = nrc
    src = path.read_text(encoding="utf-8", errors="replace")
    work = Path(tempfile.mkdtemp(dir=scratch))
    prog, status, detail = P.compile_case(ctx, cid, path, src, P.parse_headers(src), path, ["compile"], work)
    if prog is None: row["compile"] = [status, detail[-500:]]; return row
    want = text(stem + ".node.out")
    for mode, env in MODES.items():
        runs = []
        for n in range(5 if cid.startswith("shifted") else 1):
            s = f"{stem}.{mode}{n or ''}"
            rc, secs = go(prog, env, 300, s)
            if rc == "timeout":
                with alone: rc, more = go(prog, env, 1500, s); secs = f"{secs}, again {more}"
            err = Path(s + ".err").read_text(encoding="utf-8", errors="replace")
            m = re.search(r"\[poison\] freed_cells=(\d+).*?youngs=(\d+).*?fulls=(\d+)", err)
            verdict = "timeout" if rc == "timeout" else "ok" if rc == nrc and text(s + ".out") == want else "exit" if rc != nrc else "output"
            runs.append({"verdict": verdict, "rc": rc, "secs": secs, "collected": [int(x) for x in m.groups()] if m else None,
                         "err": [l for l in err.splitlines() if not re.match(r"\[(poison|pheap|noroots-exit)", l)][-6:]})
        row[mode] = runs
    for f in work.iterdir():
        try: f.unlink()
        except OSError: pass
    print(cid, *(f"{m}={','.join(r['verdict'] for r in row[m])}/{row[m][0]['secs']}s/{row[m][0]['collected']}" for m in MODES), flush=True)
    return row
with ThreadPoolExecutor(4) as pool: rows = list(pool.map(one, mine + picked))
(out / "stress.json").write_text(json.dumps(rows, indent=1), encoding="utf-8")
print("node failed:", [r["id"] for r in rows if r["node"] != 0]); print("not compiled:", [r["id"] for r in rows if "compile" in r])
for m in MODES:
    runs = [(r["id"], x) for r in rows if m in r for x in r[m]]
    v = [x["verdict"] for _, x in runs]
    print(m, {k: v.count(k) for k in sorted(set(v))}, "runs without a [poison] report:", sum(x["collected"] is None for _, x in runs) if m != "plain" else "-",
          "young+full:", sum(sum(x["collected"][1:]) for _, x in runs if x["collected"]))
    for i, x in runs:
        if x["verdict"] != "ok": print("  NOT OK", m, i, x["verdict"], "rc", x["rc"], hex(x["rc"] & 0xffffffff) if isinstance(x["rc"], int) else "", x["err"])
