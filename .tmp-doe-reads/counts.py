#!/usr/bin/env python3
"""counts.py ART OUT.json PROGRAMS TREATMENT...: instructions per request on this machine, from callgrind.

A treatment is NAME=LEG or NAME=LEG:SWITCHES (the value of PERRY_DOE_READS, joined by +); the first is the base.
Difference of two run lengths, two repeats in opposite order, the idle collector off.
Every answer is compared with Node's first. The collector's own functions are counted apart.
"""
import http.client, json, os, re, signal, subprocess, sys, time, zlib
ART, OUT, KINDS, PORT = os.path.abspath(sys.argv[1]), sys.argv[2], sys.argv[3].split(","), 4700
T = {}
for a in sys.argv[4:]:
    n, v = a.split("=", 1); leg, _, sw = v.partition(":"); T[n] = (leg, sw.replace("+", ","))
BASE = next(iter(T))
PROGRAMS = {
    "http": {"http": ("/a/#", 100, 2000)},
    "next": {"page": ("/item/#", 20, 60), "api": ("/api/echo?q=#", 30, 400), "static": ("/", 30, 400)},
}
COLLECTOR = re.compile(r"perry_runtime::gc::|13perry_runtime2gc")
APPS = os.path.join(os.environ["RUNNER_TEMP"], "apps")
bad, result = False, {"treatments": T, "paths": {}, "unit": {}}
def fail(text):
    global bad
    bad = True; print("::error::" + text, flush=True)
def requests(path, n):
    c, crc = http.client.HTTPConnection("127.0.0.1", PORT, timeout=300), 0
    for i in range(n):
        c.request("GET", path.replace("#", str(i % 97)), headers={"accept": "text/html"})
        r = c.getresponse(); body = r.read()
        if r.status != 200: raise RuntimeError(f"status {r.status} at request {i} of {path}")
        head = sorted((k.lower(), v) for k, v in r.getheaders() if k.lower() not in ("date", "x-request-id"))
        crc = zlib.crc32(repr(head).encode() + re.sub(rb'"[A-Za-z0-9_-]{21,22}"', b'"KEY"', body), crc)
    c.close(); return crc
def session(cmd, folder, loads, switches=""):
    env = {**os.environ, "NODE_ENV": "production", "HOSTNAME": "127.0.0.1", "PORT": str(PORT), "PERRY_GC_IDLE_RECLAIM": "0", "PERRY_DOE_READS": switches}
    log = os.path.join(os.environ["RUNNER_TEMP"], "stderr.txt"); text = lambda: open(log, errors="replace").read()  # a file: a full pipe would stop the server
    p = subprocess.Popen(cmd, cwd=folder, env=env, stdout=subprocess.DEVNULL, stderr=open(log, "w"))
    end = time.time() + 900
    while True:
        try: requests(loads[0][0].replace("#", "0"), 1); break
        except OSError:
            if p.poll() is not None or time.time() > end:
                p.kill(); raise RuntimeError(f"{cmd[-1]} does not answer: {text()[-800:]}")
            time.sleep(0.2)
    try: crcs = [requests(path, n) for path, n in loads]
    finally: p.send_signal(signal.SIGTERM)
    try: p.wait(300)
    except subprocess.TimeoutExpired: p.kill(); p.wait()
    return crcs, text()
def instructions(leg, switches, kind, more):
    out = os.path.join(ART, "callgrind.out"); prog = program(leg, kind)
    loads = [(path, warm + (n if load == more else 0)) for load, (path, warm, n) in PROGRAMS[kind].items()]
    text = session(["valgrind", "--tool=callgrind", f"--callgrind-out-file={out}", prog], os.path.dirname(prog), loads, switches)[1]
    m = re.search(r"Collected : (\d+)", text)
    if not m: raise RuntimeError(f"no instruction count: {text[-800:]}")
    table = subprocess.run(["callgrind_annotate", "--threshold=100", "--auto=no", out], capture_output=True, text=True, check=True).stdout
    os.remove(out)
    rows = [(int(n.replace(",", "")), f) for n, f in re.findall(r"^\s*([\d,]+) \([^)]*\)\s+(\S.*)$", table, re.M) if "PROGRAM TOTALS" not in f]
    if len(rows) < 1000: raise RuntimeError(f"the program has no function names: {len(rows)} rows")
    return int(m[1]), sum(n for n, f in rows if COLLECTOR.search(f))
def program(leg, kind):
    if os.path.islink(APPS): os.unlink(APPS)
    os.symlink(f"{ART}/{leg}", APPS)
    return f"{APPS}/next/server-perry" if kind == "next" else f"{APPS}/small/{kind}"
for kind in (k for k in KINDS if k in PROGRAMS):
    loads = PROGRAMS[kind]
    try:
        script = f"{ART}/{T[BASE][0]}/next/server.js" if kind == "next" else f"{ART}/{T[BASE][0]}/small/{kind}.ts"
        short = [(path, 100) for path, _, _ in loads.values()]
        want = session(["node", "--no-warnings", "--experimental-strip-types", script], os.path.dirname(script), short)[0]
        for t, (leg, sw) in T.items():
            prog = program(leg, kind); got = session([prog], os.path.dirname(prog), short, sw)[0]
            for load, a, b in zip(loads, want, got):
                if a != b: fail(f"{kind}/{load} answers unlike Node: {t}")
        per = {load: {t: [] for t in T} for load in loads}
        for repeat in (0, 1):
            for t in list(T) if repeat == 0 else list(T)[::-1]:
                leg, sw = T[t]; start = instructions(leg, sw, kind, None)
                for load, (_, _, n) in loads.items():
                    end = instructions(leg, sw, kind, load)
                    per[load][t].append([(x - y) / n for x, y in zip(end, start)])
        for load, c in per.items():
            result["paths"][load] = c
            total = lambda t: sum(x[0] for x in c[t]) / 2
            own = lambda t: sum(x[0] - x[1] for x in c[t]) / 2
            for t in T:
                spread = 100 * abs(c[t][0][0] / c[t][1][0] - 1)
                print(f"COUNT {load} {t} {total(t):.0f} change {100 * (total(t) / total(BASE) - 1):+.2f} % without the collector {100 * (own(t) / own(BASE) - 1):+.2f} % repeats differ by {spread:.2f} %", flush=True)
    except (RuntimeError, OSError, http.client.HTTPException, subprocess.CalledProcessError) as error:
        fail(f"{kind}: {error}")
def one(cmd, sw, grind=True):
    pre = ["valgrind", "--tool=callgrind", "--callgrind-out-file=/dev/null"] if grind else []
    r = subprocess.run(pre + cmd, capture_output=True, text=True, timeout=1800, env={**os.environ, "PERRY_DOE_READS": sw, "PERRY_GC_IDLE_RECLAIM": "0"})
    if r.returncode: raise RuntimeError(f"{cmd} exit {r.returncode}: {r.stderr[-400:]}")
    m = re.search(r"Collected : (\d+)", r.stderr)
    return r.stdout, int(m[1]) if m else 0
if "unit" in KINDS:
    small = f"{ART}/{T[BASE][0]}/small"
    node = lambda *a: subprocess.run(["node", "--no-warnings", "--experimental-strip-types", *a], capture_output=True, text=True, check=True).stdout
    want = node(f"{small}/unit.ts", "all"); cases = [("unit", l.split()[0], 1000, 3000) for l in want.splitlines()] + [("plain", "p", 100, 300)]
    for t, (leg, sw) in T.items():
        got = one([f"{ART}/{leg}/small/unit", "all"], sw, False)[0]
        if got != want: fail(f"unit answers unlike Node: {t}\n{got}")
    for prog, case, a, b in cases:
        row = {}
        for t, (leg, sw) in T.items():
            try: row[t] = (one([f"{ART}/{leg}/small/{prog}", case, str(b)], sw)[1] - one([f"{ART}/{leg}/small/{prog}", case, str(a)], sw)[1]) / (b - a)
            except (RuntimeError, subprocess.TimeoutExpired) as e: fail(str(e)); row[t] = None
        result["unit"][f"{prog}/{case}"] = row; print("UNIT", prog, case, " ".join(f"{t}={v if v is None else round(v)}" for t, v in row.items()), flush=True)
json.dump(result, open(OUT, "w"), indent=1); sys.exit(bad)
