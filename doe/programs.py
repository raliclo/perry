#!/usr/bin/env python3
"""programs.py time|count DIR OUT.json SHARD/OF: whole runs of the allocation-heavy programs, one build, six masks.
time: 7 rounds in random order, user+system time, peak RSS, collections, output against base. count: Callgrind, once per mask."""
import concurrent.futures, glob, json, os, random, re, subprocess, sys, tempfile, time
phase, home, out, shard = sys.argv[1:5]; k, of = map(int, shard.split("/"))
MASK = {"base": "15", "note": "14", "tune": "13", "both": "12", "full": "8", "all": "0"}
names = sorted(os.path.basename(f)[:-3] for f in glob.glob(home + "/*.ts") if os.path.exists(f[:-3])); names = names[k - 1::of]
def size(n):
    m = re.search(r"^// sizes: \d+ (\d+)", open(f"{home}/{n}.ts").read(), re.M); return [m[1]] if m else []
def plain(t): return re.sub(r"(?m)^.*(\bms\b|ms:|rss|heap|MB|[Mm]emory|elapsed|time).*$", "", t)
rows, began = [], time.time()
def run(n, arm, tool=(), **env):
    with tempfile.TemporaryFile("w+") as o, tempfile.TemporaryFile("w+") as e:
        p = subprocess.Popen([*tool, f"{home}/{n}", *size(n)], cwd=home, stdout=o, stderr=e, env={**os.environ, "TZ": "UTC", "PERRY_DOE_IDLE_MINOR": MASK[arm], **env})
        _, status, u = os.wait4(p.pid, 0); p.returncode = status; o.seek(0); e.seek(0); return status, o.read(), e.read(), u
if phase == "time":
    base = {}
    for r in range(-1, 7):
        for n in names:
            for arm in ["base", *random.Random(n).sample(["note", "tune", "both", "full", "all"], 5)] if r < 0 else random.sample(list(MASK), 6):
                status, o, e, u = run(n, arm, **({"PERRY_GC_LOG": "1"} if r < 0 else {})); row = dict(program=n, arm=arm, round=r, status=status, cpu_ms=(u.ru_utime + u.ru_stime) * 1000, rss_mb=u.ru_maxrss / 1024)
                if r < 0:
                    base.setdefault(n, plain(o)); row["same"] = plain(o) == base[n]
                    for kind in ("minor", "full"): row[kind] = len(re.findall(rf"kind={kind} ", e))
                rows.append(row)
else:
    def job(x):
        n, arm = x
        if time.time() - began > 100 * 60: return dict(program=n, arm=arm, late=True)
        status, o, e, u = run(n, arm, ("valgrind", "--tool=callgrind", "--callgrind-out-file=/dev/null", "--main-stacksize=67108864"), PERRY_GC_IDLE_RECLAIM="0"); m = re.search(r"Collected : (\d+)", e)
        return dict(program=n, arm=arm, status=status, instructions=int(m[1]) if m else None, error=None if m else e[-500:])
    with concurrent.futures.ThreadPoolExecutor(4) as pool: rows = list(pool.map(job, [(n, arm) for n in names for arm in MASK]))
json.dump(rows, open(out, "w"), indent=1); bad = [r for r in rows if r.get("status") or r.get("same") is False or r.get("error") or r.get("late")]; print(len(rows), "rows,", len(bad), "bad"); [print(b) for b in bad]
