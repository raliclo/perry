#!/usr/bin/env python3
"""measure.py PHASE APPS OUT.json [--rounds R] [--seed S] [--shard K] [--minutes M] [--only LOAD,...] [--node-only]

One phase of the baseline on this machine (Linux). APPS/a and APPS/b hold the programs of the two Perry arms;
Node runs the same sources from APPS/a. --node-only puts Node into all three arms: a test of this script without Perry.

check    the answers of both Perry arms against Node's
time     CPU time, requests a second and latency; every round runs every arm of every load once, in random order
memory   resident memory idle, at its peak, and 30 s after the load
count    instructions: perf stat where the machine has counters, else Callgrind (difference of two run lengths)
profile  perf record by CPU time; samples by function
hold     resident memory idle, at its peak, at the end of the load, 60 s and 10 min after it
idle     a small service and the Next sample with one request every 4 s, all arms side by side, read every 10 s
stall    the longest times without any answer at 10 connections; runs without the collector's log, and runs with it
rows     kit/rows.ts: 140 times 10,000 rows, each time dropped; peak memory

Arms: node; a, the old collector (edc011326f5); b, the new one (d43aaf0f40b). Variants of the same programs by environment: VARIANTS.

The measured process has a whole physical core for itself, the load program another CPU, the database (PGCPU) the last.
"""
import argparse, collections, concurrent.futures, http.client, json, os, queue, random, re, shutil, signal, subprocess, sys, time

ap = argparse.ArgumentParser()
ap.add_argument("phase", choices=["check", "time", "memory", "count", "profile", "hold", "idle", "stall", "rows"]); ap.add_argument("apps"); ap.add_argument("out")
ap.add_argument("--rounds", type=int, default=5); ap.add_argument("--seed", type=int, default=1); ap.add_argument("--shard", type=int, default=0)
ap.add_argument("--minutes", type=float, default=60); ap.add_argument("--only", default=""); ap.add_argument("--node-only", action="store_true"); ap.add_argument("--scale", type=float, default=1)
a = ap.parse_args()

# load: shard, program, MODE or KIND, path, timed operations, Callgrind (warm-up, counted) for Perry and for Node
S, P = "server", "program"
LOADS = {
    "http-fixed":     (1, S, "server", "fixed", "/", 80000, (300, 2000), (3000, 1500)),
    "http-json":      (1, S, "server", "json", "/api/echo?q=#", 50000, (300, 20000), (3000, 1500)),
    "small":          (1, S, "small", "", "/list?q=#", 50000, (300, 20000), (3000, 1500)),
    "http-web":       (2, S, "server", "web", "/api/echo?q=#", 40000, (300, 8000), (3000, 1500)),
    "next-api":       (1, S, "next", "", "/api/echo?q=#", 6000, (30, 1500), (600, 300)),
    "next-db":        (2, S, "next", "", "/api/db?q=#", 5000, (30, 1500), (600, 300)),
    "next-page":      (3, S, "next", "", "/item/#", 2000, (30, 250), (400, 150)),
    "react":          (3, P, "react", "page", "", 3000, (30, 1000), (500, 200)),
    "pg-select1":     (2, P, "pg", "one", "", 40000, (300, 15000), (3000, 1500)),
    "pg-1-row":       (2, P, "pg", "rows1", "", 25000, (300, 1500), (3000, 1500)),
    "pg-100-rows":    (3, P, "pg", "rows100", "", 4000, (50, 1000), (600, 200)),
    "pg-1000-rows":   (3, P, "pg", "rows1000", "", 500, (10, 120), (100, 40)),
    "wire-100-rows":  (1, P, "pgwire", "100", "", 5000, (50, 400), (1000, 300)),
    "wire-1000-rows": (2, P, "pgwire", "1000", "", 600, (10, 80), (150, 50)),
}
ARMS = os.environ.get("ARMS", "node a b").split()
VARIANTS = {
    "a482": {"PERRY_GC_HEAP_LIMIT": "482"}, "b482": {"PERRY_GC_HEAP_LIMIT": "482"},     # the budget that both collectors take on a machine with 964 MB
    "b1": {"PHEAP_YOUNG": "1"}, "b4": {"PHEAP_YOUNG": "4"}, "b8": {"PHEAP_YOUNG": "8"},                                                       # new: always the smallest young window, 2 MB
    "a64": {"PERRY_GC_SCAVENGE_NURSERY_MB": "64"}, "b64": {"PHEAP_YOUNG": "32"},        # controls: both collect less often (64 MB between two young collections)
}
loads = [l for l in LOADS if (not a.only or l in a.only.split(",")) and (not a.shard or LOADS[l][0] == a.shard)]
rng, began = random.Random(f"{a.seed} {a.phase}"), time.time()
TICK = os.sysconf("SC_CLK_TCK")


def cpus():
    text = open("/sys/devices/system/cpu/cpu0/topology/thread_siblings_list").read().strip()
    mine = sorted({c for part in text.split(",") for c in range(int(part.split("-")[0]), int(part.split("-")[-1]) + 1)})
    rest = [c for c in range(os.cpu_count()) if c not in mine]
    if len(mine) == 1 and len(rest) > 2: mine.append(rest.pop(0))       # no SMT: two cores, as many CPUs as with SMT
    if len(rest) < 2: sys.exit("::error::too few CPUs to keep server, load and database apart")
    return ",".join(map(str, mine)), str(rest[0]), str(rest[-1])


SERVER, CLIENT, PGCPU = cpus()
result = {"phase": a.phase, "server_cpus": SERVER, "load_cpu": CLIENT, "db_cpu": PGCPU, "seed": a.seed, "loads": loads, "rows": [], "skipped": []}
def save(): json.dump(result, open(a.out, "w"), indent=1)
def late(what):
    if time.time() - began < a.minutes * 60: return False
    result["skipped"].append(what); print(f"::warning::{a.phase}: no time left for {what}"); return True


def command(arm, load):
    """The command line and the folder of one arm."""
    _, kind, prog, mode, *_ = LOADS[load]
    home = os.path.abspath(os.path.join(a.apps, "a" if arm == "node" or a.node_only else arm[0])); js = arm == "node" or a.node_only
    if prog == "next": cwd = home + "/next"; return (["node", "server.js"] if js else [cwd + "/server-perry"]), cwd
    return (["node", f"{prog}.cjs"] if js else [f"{home}/{prog}"]) + ([mode] if kind == P else []), home


def launch(arm, load, args=(), tool=(), port=4700, cpu=SERVER, node_flags=(), out=None, errors=None, **more):
    cmd, cwd = command(arm, load)
    if cmd[0] == "node": cmd = [shutil.which("node"), *node_flags, *cmd[1:]]
    env = {**os.environ, "NODE_ENV": "production", "HOSTNAME": "127.0.0.1", "PORT": str(port), "MODE": LOADS[load][3], "TZ": "UTC", "WIRE": cwd + "/wire", **VARIANTS.get(arm, {}), **more}
    p = subprocess.Popen(["taskset", "-c", cpu, *tool, *cmd, *map(str, args)], cwd=cwd, env=env, stdout=out or subprocess.PIPE if LOADS[load][1] == P else subprocess.DEVNULL, stderr=errors or open(f"/tmp/err-{port}", "w"), text=True)
    if LOADS[load][1] == S: ready(p, port, LOADS[load][4].replace("#", "0"), 900 if tool else 60)
    return p


def get(port, path, timeout=60):
    c = http.client.HTTPConnection("127.0.0.1", port, timeout=timeout); c.request("GET", path, headers={"Accept": "text/html"})
    r = c.getresponse(); body = r.read(); c.close(); return r.status, r.getheaders(), body


def ready(p, port, path, patience):
    end = time.time() + patience
    while True:
        try:
            status, _, body = get(port, path, patience)
            if status != 200: fail(p, port, f"answers {status}: {body[:300]}")
            return
        except OSError:
            if p.poll() is not None or time.time() > end: fail(p, port, "does not answer")
            time.sleep(0.05)


class Failed(Exception): pass
def fail(p, port, why):
    p.kill(); p.wait(); raise Failed(f"{' '.join(p.args)[-200:]} {why}; stderr: {open(f'/tmp/err-{port}').read()[-1500:]}")


def stop(p):
    if p.poll() is None: p.send_signal(signal.SIGTERM)
    try: p.wait(timeout=60)
    except subprocess.TimeoutExpired: p.kill(); p.wait()


def cpu(p):
    f = open(f"/proc/{p.pid}/stat").read().rsplit(")", 1)[1].split(); return int(f[11]) / TICK, int(f[12]) / TICK
def memory(p):
    t = open(f"/proc/{p.pid}/status").read(); return [int(re.search(rf"{k}:\s+(\d+) kB", t)[1]) / 1024 for k in ("VmRSS", "VmHWM")]
def steal(): return int(open("/proc/stat").readline().split()[8]) / TICK


def parts(p):
    t = open(f"/proc/{p.pid}/status").read(); return {k: int(m[1]) / 1024 for k in ("RssAnon", "RssFile", "VmSwap", "VmHWM", "VmRSS") if (m := re.search(rf"{k}:\s+(\d+) kB", t))} | {"threads": int(re.search(r"Threads:\s+(\d+)", t)[1])}


def gaps(rows):
    """Times without any answer, from h2load's log: every one of 4 ms or more as (start in s since 1970, ms)."""
    done = sorted(s + t for s, _, t in rows); return [(x / 1e6, (y - x) / 1000) for x, y in zip(done, done[1:]) if y - x >= 4000]


def drive(load, n, port=4700, conns=10, want_gaps=False):
    """n requests over keep-alive connections: requests a second, p50 and p99 in ms, and how many failed."""
    path = LOADS[load][4]; uris, log = f"/tmp/uris-{load}-{port}", f"/tmp/log-{port}"
    with open(uris, "w") as f: f.writelines(f"http://127.0.0.1:{port}{path.replace('#', str(i))}\n" for i in range(97 if "#" in path else 1))
    if os.path.exists(log): os.remove(log)
    r = subprocess.run(["taskset", "-c", CLIENT, "h2load", "--h1", "-n", str(n), "-c", str(min(conns, n)), "-t", "1", "-H", "accept: text/html", "-i", uris, f"--log-file={log}"], capture_output=True, text=True, timeout=1500)
    rows = [tuple(map(int, l.split())) for l in open(log)] if os.path.exists(log) else []
    good = sorted(t for _, status, t in rows if status == 200)
    if not good: raise Failed(f"no answer at all: {r.stdout[-500:]} {r.stderr[-500:]}")
    span = (max(s + t for s, _, t in rows) - min(s for s, _, _ in rows)) / 1e6
    return {"rps": len(good) / span, "p50": good[len(good) // 2] / 1000, "p99": good[int(len(good) * 0.99)] / 1000, "bad": n - len(good), **({"p999": good[int(len(good) * 0.999)] / 1000, "max": good[-1] / 1000, "span_s": span, "gaps": gaps(rows)} if want_gaps else {})}


def until(p, word, port=4700):
    for line in p.stdout:
        if line.strip() == word: return
    raise Failed(f"{' '.join(p.args)[-200:]} ended before '{word}' ({p.wait()}): {open(f'/tmp/err-{port}').read()[-800:]}")


def one(arm, load, n, port=4700, around=None, **more):
    """One measured run of n operations. around(p) starts a tool at the start of the measured part and returns the function that ends it."""
    warm = n        # as long as the measured part, so that little of Node's compiling is left in it
    if LOADS[load][1] == S:
        p = launch(arm, load, port=port, **more); drive(load, warm, port)
        end = around(p) if around else None; u, s = cpu(p); got = drive(load, n, port); u2, s2 = cpu(p)
    else:
        p = launch(arm, load, (n, warm), port=port, **({"PAUSE": "1"} if around else {}), **more); until(p, "start")
        end = around(p) if around else None; u, s = cpu(p); until(p, "stop"); u2, s2 = cpu(p); got = json.loads(p.stdout.readline())
        got = {"rps": n / got["ms"] * 1000, "p50": got["p50"], "p99": got["p99"], "bad": 0}
    if end: end()
    return p, {"load": load, "arm": arm, "n": n, "user_ms": (u2 - u) * 1000 / n, "sys_ms": (s2 - s) * 1000 / n, **got}


def size(load): return max(20, int(LOADS[load][5] * a.scale))


def record(what, f):
    """Runs f; a failure is a row of its own, and the rest goes on."""
    try: row = f()
    except (Failed, OSError, ValueError, subprocess.SubprocessError) as e: row = {**what, "error": str(e)[:2500]}; print(f"::error::{what}: {str(e)[:1500]}")
    if row: result["rows"].append({**what, **row}); save()


def check():
    def answers(arm, load):
        if LOADS[load][1] == P:
            # Into a file: a program that exits loses what a pipe has not taken yet.
            with open("/tmp/answers", "w") as f: p = launch(arm, load, (1, 1), out=f, CHECK="1"); p.wait(timeout=300)
            text = open("/tmp/answers").read()
            if p.returncode: raise Failed(f"exit {p.returncode}: {open('/tmp/err-4700').read()[-800:]}")
            if len(text.splitlines()) != 5: raise Failed(f"{len(text.splitlines())} answers instead of 5")
            return text.splitlines()
        p, out = launch(arm, load), []
        for i in range(97):
            status, head, body = get(4700, LOADS[load][4].replace("#", str(i)))
            # The same fields in any order; React gives every request its own random key.
            out.append(f"{status} {sorted((k.lower(), v) for k, v in head if k.lower() not in ('date', 'x-request-id'))} " + re.sub(r"-[0-9a-f]{16}\.(js|css)", r"-HASH.\1", re.sub(r'"[A-Za-z0-9_-]{21,22}"', '"KEY"', body.decode())))
        stop(p); return out
    for l in loads:
        want = answers("node", l)
        for arm in ARMS[1:]:
            def f():
                got = answers(arm, l); bad = [i for i in range(max(len(got), len(want))) if got[i:i + 1] != want[i:i + 1]]
                if bad: x, y = (want + [""])[bad[0]], (got + [""])[bad[0]]; k = next((k for k, (c, d) in enumerate(zip(x, y)) if c != d), min(len(x), len(y))); print(f"::error::{l} {arm}: answer {bad[0]} differs\n  node  {x[max(0, k - 80):k + 200]}\n  perry {y[max(0, k - 80):k + 200]}")
                return {"answers": len(want), "bytes": sum(map(len, want)) // len(want), "different": len(bad)}
            record({"load": l, "arm": arm}, f)


def timing():
    for r in range(a.rounds):
        for l in rng.sample(loads, len(loads)):
            if late(f"round {r} of {l}"): continue
            for arm in rng.sample(ARMS, len(ARMS)):
                def f():
                    s = steal(); p, row = one(arm, l, size(l)); stop(p); return {**row, "round": r, "steal_s": steal() - s}
                record({"load": l, "arm": arm, "round": r}, f)


def memories():
    # The three processes of a round wait their 30 s side by side; only one at a time has work.
    for r in range(a.rounds):
        for l in rng.sample(loads, len(loads)):
            if late(f"round {r} of {l}"): continue
            held = []
            for port, arm in enumerate(rng.sample(ARMS, 3), 4700):
                def f():
                    n = size(l)
                    if LOADS[l][1] == S: p = launch(arm, l, port=port); time.sleep(2); idle = memory(p)[0]; drive(l, n + n // 3, port)
                    else: p = launch(arm, l, (n, n // 3), port=port, HOLD="90"); until(p, "ready"); time.sleep(1.5); idle = memory(p)[0]; until(p, "stop")
                    held.append((p, time.time(), {"load": l, "arm": arm, "round": r, "idle_mb": idle, "end_mb": memory(p)[0]}))
                record({"load": l, "arm": arm, "round": r}, f)
            for p, t, row in held:
                time.sleep(max(0, t + 30 - time.time()))
                record(row, lambda: dict(zip(("after30_mb", "peak_mb"), memory(p)))); p.kill(); p.wait()


def counters():
    r = subprocess.run(["perf", "stat", "-x,", "-e", "instructions:u,instructions:k", "true"], capture_output=True, text=True); return r.returncode == 0 and re.match(r"\d", r.stderr.strip()) is not None


def counting():
    result["counters"] = counters(); print("hardware counters:", result["counters"])
    if result["counters"]:
        for l in [l for l in LOADS if not a.only or l in a.only.split(",")]:       # every load: this is cheap and rare
            for arm in ARMS * 2:
                def around(p):
                    s = subprocess.Popen(["perf", "stat", "-x,", "-e", "instructions:u,instructions:k", "-p", str(p.pid)], stderr=subprocess.PIPE, text=True); time.sleep(0.3)
                    def end(): s.send_signal(signal.SIGINT); found.extend(int(x) for x in re.findall(r"^(\d+),", s.communicate()[1], re.M))
                    return end
                def f():
                    found.clear(); p, row = one(arm, l, size(l), around=around); stop(p); return {"how": "perf stat", "user_instructions": found[0] / row["n"], "kernel_instructions": found[1] / row["n"]}
                found = []; record({"load": l, "arm": arm}, f)
    # Callgrind counts do not depend on the load of the machine: three at a time.
    ports = queue.SimpleQueue()
    for port in (4700, 4701, 4702): ports.put(port)
    def job(l, arm):
        if late(f"Callgrind of {l} {arm}"): return
        warm, n = LOADS[l][7 if arm == "node" or a.node_only else 6]; port = ports.get()
        def run(count):
            tool, more = ("valgrind", "--tool=callgrind", "--callgrind-out-file=/dev/null"), dict(port=port, cpu=f"0-{os.cpu_count() - 1}", PERRY_GC_IDLE_RECLAIM="0")
            if LOADS[l][1] == S:
                p = launch(arm, l, tool=tool, **more); drive(l, warm, port, conns=1)
                if count: drive(l, count, port, conns=1)
                stop(p)
            else: p = launch(arm, l, (count or 1, warm), tool=tool, **more); p.communicate(timeout=1500)
            text = open(f"/tmp/err-{port}").read(); m = re.search(r"Collected : (\d+)", text)
            if not m: raise Failed(f"no count: {text[-800:]}")
            return int(m[1])
        def f(): t = time.time(); low = run(0); high = run(n); return {"how": "callgrind", "user_instructions": (high - low) / (n - (LOADS[l][1] == P)), "warm": warm, "counted": n, "took_s": round(time.time() - t)}
        try: record({"load": l, "arm": arm}, f)
        finally: ports.put(port)
    with concurrent.futures.ThreadPoolExecutor(3) as pool: list(pool.map(lambda x: job(*x), [(l, arm) for l in loads for arm in ARMS if arm != "node"]))


def profiling():
    for l in loads:
        for arm in ARMS:
            if late(f"profile of {l} {arm}"): continue
            def around(p):
                r = subprocess.Popen(["perf", "record", "-q", "-e", "cpu-clock", "-F", "1999", "-p", str(p.pid), "-o", "/tmp/perf.data"], stderr=subprocess.DEVNULL); time.sleep(0.5)
                def end(): r.send_signal(signal.SIGINT); r.wait()
                return end
            def f():
                p, row = one(arm, l, size(l), around=around, node_flags=("--perf-basic-prof",))
                text = subprocess.run(["perf", "script", "-i", "/tmp/perf.data", "-F", "ip,sym,dso", "--no-inline"], capture_output=True, text=True, errors="replace").stdout; stop(p)
                c = collections.Counter()
                for line in text.splitlines():
                    m = re.match(r"\s*[0-9a-f]+\s+(.*?)\s+\((.*)\)\s*$", line)
                    if m: c[f"{os.path.basename(m[2])}\t{m[1]}"] += 1
                if not c: raise Failed(f"no samples: {text[:300]}")
                return {"cpu_ms": row["user_ms"] + row["sys_ms"], "samples": sum(c.values()), "functions": dict(c.most_common())}
            record({"load": l, "arm": arm}, f)


def holding():
    for r in range(a.rounds):
        held = []
        for i, (l, arm) in enumerate(x for l in rng.sample(loads, len(loads)) for x in [(l, arm) for arm in rng.sample(ARMS, len(ARMS))]):
            if late(f"round {r} of {l} {arm}"): continue
            port = 4800 + i
            def f():
                n = size(l)
                if LOADS[l][1] == S: p = launch(arm, l, port=port); time.sleep(2); idle = parts(p); drive(l, n, port); drive(l, n, port)
                else: p = launch(arm, l, (n, n), port=port, HOLD="900"); until(p, "ready", port); time.sleep(1.5); idle = parts(p); until(p, "stop", port)
                held.append((p, time.time(), {"load": l, "arm": arm, "round": r, "idle": idle, "end": parts(p), "cpu_end": sum(cpu(p))}))
            record({"load": l, "arm": arm, "round": r, "error_only": True}, lambda: f())
        for at, key in ((60 * a.scale, "after60"), (600 * a.scale, "after600")):
            for p, t, row in held:
                time.sleep(max(0, t + at - time.time()))
                try: row[key] = parts(p); row["cpu_" + key] = sum(cpu(p))
                except (OSError, TypeError) as e: row["error"] = f"ended before {key}: {e}"
        for p, _, row in held: result["rows"].append(row); p.kill(); p.wait()
        save()


def idling():
    """Three copies of each arm and start (at once idle, or after a burst of requests), side by side: nearly no CPU is used, so they do not disturb each other."""
    procs, port, end = [], 4900, 1200 * a.scale
    plan = [(l, start, arm) for l, arms in (("small", ARMS), ("next-api", [x for x in ARMS if x in ("node", "a", "b")])) for start in ("quiet", "burst") for arm in arms for _ in range(3)]
    for l, start, arm in rng.sample(plan, len(plan)):
        port += 1
        def f():
            p = launch(arm, l, port=port)
            if start == "burst": drive(l, int((20000 if l == "small" else 1500) * max(a.scale, 0.01)), port)
            procs.append((p, port, LOADS[l][4], {"load": l, "start": start, "arm": arm, "first": parts(p), "at": [], "answers": 0, "bad": 0}))
        record({"load": l, "arm": arm, "start": start}, f)
    begin = time.time(); cpu0 = {port: sum(cpu(p)) for p, port, *_ in procs}; n = 0; seen = 0
    while (now := time.time() - begin) < end:
        turn = now // 4
        for k, (p, port, path, row) in enumerate(procs):
            time.sleep(max(0, begin + turn * 4 + 3.9 * k / len(procs) - time.time()))
            try: t = time.time(); status, _, body = get(port, path.replace("#", str(n % 97)), 30); row["answers"] += 1; row["bad"] += status != 200; row["slowest_ms"] = max(row.get("slowest_ms", 0), (time.time() - t) * 1000)
            except OSError as e: row["bad"] += 1; row["last_error"] = str(e)
        n += 1
        if time.time() - begin >= seen: seen += 10; [row["at"].append([round(time.time() - begin), *(round(parts(p)[k], 1) for k in ("VmRSS", "RssAnon"))]) for p, _, _, row in procs if p.poll() is None]
        time.sleep(max(0, begin + (turn + 1) * 4 - time.time()))
    for p, port, _, row in procs:
        try: row.update(last=parts(p), cpu_s=sum(cpu(p)) - cpu0[port])
        except (OSError, TypeError) as e: row["error"] = f"ended early: {e}"
        result["rows"].append(row); stop(p)


def stalls():
    """One run: a warm-up, about 15 s at 10 connections, then 15 s with one request every 250 ms. 'log' runs write the collector's log with the time of each line."""
    os.makedirs("results/gclog", exist_ok=True)
    amount = {"small": 300000, "http-json": 300000, "http-web": 90000, "next-api": 9000, "next-db": 8000, "next-page": 2000}
    plan = [(l, arm, log) for l in loads for arm, log in [(x, False) for x in ARMS] + [(x, True) for x in os.environ.get("LOG_ARMS", "a b a64 b64").split()]]
    for r in range(a.rounds):
        for l, arm, log in rng.sample(plan, len(plan)):
            if late(f"round {r} of {l} {arm} {log}"): continue
            def f():
                n, name = max(40, int(amount[l] * a.scale)), f"results/gclog/{l}-{arm}-{r}.log"; stamp = None
                if log:
                    stamp = subprocess.Popen(["taskset", "-c", PGCPU, "python3", "-I", "doe/stamp.py", name], stdin=subprocess.PIPE)
                    p = launch(arm, l, errors=stamp.stdin, PERRY_GC_LOG="1", PHEAP_CMARK_LOG="1"); stamp.stdin.close()
                else: p = launch(arm, l)
                drive(l, n // 3, 4700); t0 = time.time(); u = sum(cpu(p)); got = drive(l, n, 4700, want_gaps=True); u = sum(cpu(p)) - u; t1 = time.time(); probes = []
                while time.time() < t1 + 15 * a.scale:
                    t = time.time(); get(4700, LOADS[l][4].replace("#", "1")); probes.append([round(t, 4), round((time.time() - t) * 1000, 2)]); time.sleep(0.25)
                size_mb = parts(p); stop(p)
                if stamp: stamp.wait(timeout=20)
                return {**got, "begin": t0, "end": t1, "busy_s": u, "probes": probes, "memory": size_mb}
            record({"load": l, "arm": arm, "log": log, "round": r}, f)


def rowsets():
    for r in range(a.rounds):
        for mode, arm in rng.sample([(m, x) for m in ("wrap", "flat") for x in ARMS], 2 * len(ARMS)):
            js = arm == "node" or a.node_only; home = os.path.abspath(os.path.join(a.apps, "a" if js else arm[0]))
            def f():
                t = time.time(); p = subprocess.run(["taskset", "-c", SERVER, "/usr/bin/time", "-f", "TIME %M %U %S", *(["node", home + "/rows.ts"] if js else [home + "/rows"])], capture_output=True, text=True, timeout=600, env={**os.environ, **VARIANTS.get(arm, {}), "MODE": mode})
                m = re.search(r"TIME (\d+) ([\d.]+) ([\d.]+)", p.stderr)
                if p.returncode or not m: raise Failed(f"exit {p.returncode}: {p.stderr[-500:]}")
                return {"text": p.stdout.strip(), "peak_mb": int(m[1]) / 1024, "cpu_s": float(m[2]) + float(m[3]), "took_s": time.time() - t}
            record({"load": "rows-" + mode, "arm": arm, "round": r}, f)


{"hold": holding, "idle": idling, "stall": stalls, "rows": rowsets, "check": check, "time": timing, "memory": memories, "count": counting, "profile": profiling}[a.phase]()
save()
bad = [r for r in result["rows"] if r.get("error") or r.get("different") or r.get("bad")]
print(f"{a.phase}: {len(result['rows'])} rows, {len(bad)} bad, {len(result['skipped'])} skipped, {(time.time() - began) / 60:.1f} minutes")
for r in bad: print("  bad:", r["load"], r["arm"], str(r.get("error") or r.get("different") or r.get("bad"))[:300])
sys.exit(1 if bad else 0)
