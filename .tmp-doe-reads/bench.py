#!/usr/bin/env python3
"""bench.py ART OUT.json LEG ROUNDS: CPU time per request of every set of switches, in random order, on this runner (one block).

CPU of all threads from /proc (nanoseconds), each round a new process per treatment; every answer compared with Node's.
"""
import glob, itertools, json, os, random, resource, statistics, subprocess, sys, time
ART, OUTFILE, LEG, ROUNDS = sys.argv[1], sys.argv[2], sys.argv[3], int(sys.argv[4])
SETS = ["off"] + ["+".join(c) for n in (1, 2, 3) for c in itertools.combinations(("absent", "getters", "proxy"), n)]
sys.argv = ["counts.py", ART, "/dev/null", "none"] + [f"{s}={LEG}:{s}" for s in SETS]
exec(open(os.path.join(os.path.dirname(os.path.abspath(__file__)), "counts.py")).read().split("for kind in (k for k")[0])
N = {"page": (100, 300), "api": (300, 1500), "static": (300, 1500), "http": (500, 6000)}
def cpu(pid): return sum(int(open(f).read().split()[0]) for f in glob.glob(f"/proc/{pid}/task/*/schedstat"))
def start(cmd, folder, switches):
    env = {**os.environ, "NODE_ENV": "production", "HOSTNAME": "127.0.0.1", "PORT": str(PORT), "PERRY_DOE_READS": switches}
    p = subprocess.Popen(cmd, cwd=folder, env=env, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
    for _ in range(600):
        try: requests("/a/0" if "http" in cmd[-1] else "/", 1); return p
        except OSError: time.sleep(0.1)
    p.kill(); raise RuntimeError("no answer")
def stop(p): p.terminate(); p.wait(30)
rows, want = [], {}
for kind, loads in PROGRAMS.items():
    script = f"{ART}/{LEG}/next/server.js" if kind == "next" else f"{ART}/{LEG}/small/{kind}.ts"
    p = start(["node", "--no-warnings", "--experimental-strip-types", script], os.path.dirname(script), "")
    for load, (path, _, _) in loads.items(): want[load] = requests(path, 100)
    stop(p)
random.seed(int.from_bytes(os.urandom(4), "little"))
for r in range(ROUNDS):
    for kind, loads in PROGRAMS.items():
        for t in random.sample(SETS, len(SETS)):
            prog = program(LEG, kind); p = start([prog], os.path.dirname(prog), T[t][1])
            for load, (path, _, _) in loads.items():
                if requests(path, 100) != want[load]: fail(f"{load} answers unlike Node: {t}")
                warm, n = N[load]; requests(path, warm); a = cpu(p.pid); requests(path, n); rows.append([r, load, t, (cpu(p.pid) - a) / n / 1000])
            stop(p)
        for case in ("urlPathname", "reqHeaders", "missClass", "missMap", "missPromise", "proxyNoTrap", "data") if kind == "http" else ():
            for t in random.sample(SETS, len(SETS)):
                cmd = [f"{ART}/{LEG}/small/unit", case]; env = {**os.environ, "PERRY_DOE_READS": T[t][1]}
                def used(n):
                    a = resource.getrusage(resource.RUSAGE_CHILDREN); subprocess.run(cmd + [str(n)], env=env, stdout=subprocess.DEVNULL, check=True); b = resource.getrusage(resource.RUSAGE_CHILDREN)
                    return b.ru_utime + b.ru_stime - a.ru_utime - a.ru_stime
                rows.append([r, "unit/" + case, t, (used(3000000) - used(200000)) / 2.8])
import math
def summary():
    out = {}
    for load in dict.fromkeys(x[1] for x in rows):
        per = {}
        for r, l, t, v in rows:
            if l == load: per.setdefault(r, {})[t] = math.log(max(v, 1e-9))
        res = {}
        for f in ("absent", "getters", "proxy"):
            d = [statistics.mean(v[t] for t in SETS if f in t) - statistics.mean(v[t] for t in SETS if f not in t) for v in per.values()]
            boot = sorted(statistics.mean(random.choices(d, k=len(d))) for _ in range(2000))
            res[f] = [100 * (math.exp(x) - 1) for x in (statistics.mean(d), boot[50], boot[1949])]
        d = [v[SETS[-1]] - v["off"] for v in per.values()]; boot = sorted(statistics.mean(random.choices(d, k=len(d))) for _ in range(2000))
        res["all"] = [100 * (math.exp(x) - 1) for x in (statistics.mean(d), boot[50], boot[1949])]
        out[load] = res; base = statistics.median(math.exp(v["off"]) for v in per.values())
        print("TIME", load, f"off {base:.3f} us", " ".join(f"{f} {a:+.2f} % ({lo:+.2f} to {hi:+.2f})" for f, (a, lo, hi) in res.items()), flush=True)
    return out
json.dump({"rows": rows, "effects": summary()}, open(OUTFILE, "w")); sys.exit(bad)
