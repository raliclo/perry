#!/usr/bin/env python3
"""measure.py OUT.json ARM=DIR...: instructions per operation of each arm's
programs (ops, http) and of Node: the difference of two run lengths, so
start-up is not in it. DIR `node:FOLDER` runs the sources with Node. Linux
counts with callgrind, macOS with the processor's counter (least of three).
The CPU time of the issue's program follows, in rounds of random order."""
import http.client, json, os, platform, random, re, resource, statistics, subprocess, sys, tempfile

MAC = platform.system() == "Darwin"
OPS = "class new newon newon2 newonclosure emit0 emit1 emit3 onoff onoff2 once count".split()
KINDS = ("plain", "sub", "deep")
# below: a written constructor below a class without one; written: one in each class
MORE = [(op, kind) for op in ("new", "newonclosure") for kind in ("below", "written")]
out, arms = sys.argv[1], dict(a.split("=", 1) for a in sys.argv[2:])


def program(where, name):
    if where.startswith("node:"):
        return ["node", "--experimental-strip-types", f"{where[5:]}/{name}." + ("ts" if name == "ops" else "mjs")]
    return [f"{where}/{name}"]


def client(port, n):
    c = http.client.HTTPConnection("127.0.0.1", port, timeout=300)
    for i in range(n):
        c.request("GET", f"/{i % 89}"); r = c.getresponse()
        assert r.status == 200 and r.read() == f"ok /{i % 89}".encode()
    c.close()


def count(cmd, requests=0):
    """Instructions of one run."""
    log = tempfile.mktemp()
    full = ["/usr/bin/time", "-l", "-o", log, *cmd] if MAC else ["valgrind", "--tool=callgrind", "--callgrind-out-file=" + log, *cmd]
    env = {**os.environ, "NODE_NO_WARNINGS": "1"}
    p = subprocess.Popen(full, stdout=subprocess.PIPE, stderr=subprocess.PIPE, text=True, env=env)
    if requests: client(int(p.stdout.readline()), requests)
    _, err = p.communicate(timeout=1200)
    assert p.returncode == 0, (cmd, err[-600:])
    text = open(log).read(); os.unlink(log)
    return int(re.search(r"(\d+)\s+instructions retired", text)[1] if MAC else re.search(r"^(?:summary|totals): (\d+)", text, re.M)[1])


def per(cmd, a, b, http=False):
    def one(n): return min(count([*cmd, str(n)], n if http else 0) for _ in range(3 if MAC else 1))
    return (one(b) - one(a)) / (b - a)


def cpu(cmd):
    before = resource.getrusage(resource.RUSAGE_CHILDREN)
    subprocess.run(cmd, check=True, stdout=subprocess.DEVNULL, env={**os.environ, "NODE_NO_WARNINGS": "1"})
    after = resource.getrusage(resource.RUSAGE_CHILDREN)
    return after.ru_utime + after.ru_stime - before.ru_utime - before.ru_stime


res = {"counts": {}, "cpu": {}, "failed": []}
for arm, where in arms.items():
    node = where.startswith("node:")
    if node and not MAC: continue  # callgrind does not run V8's code well
    got = res["counts"][arm] = {}
    a, b = (200000, 1200000) if node else (20000, 120000) if MAC else (2000, 12000)
    for op, kind in [(op, kind) for op in OPS for kind in KINDS] + MORE:
        got[f"{op}/{kind}"] = per([*program(where, "ops"), kind, op], a, b)
    try: got["http"] = per(program(where, "http"), 500, 3500 if MAC else 1500, True)
    except Exception as e: res["failed"].append(f"{arm} http {e!r}"[:300])
    print(arm, {k: round(v) for k, v in got.items()}, flush=True)
rng = random.Random(1)
for kind, op in (("plain", "newonclosure"), ("sub", "newonclosure"), ("deep", "newonclosure"), ("below", "newonclosure"), ("written", "newonclosure"), ("sub", "emit1"), ("sub", "onoff")):
    t = {arm: [] for arm in arms}; n = 1000000 if op == "emit1" else 200000
    for _ in range(15):
        order = list(arms); rng.shuffle(order)
        for arm in order: t[arm].append(cpu([*program(arms[arm], "ops"), kind, op, str(n)]) * 1e9 / n)
    res["cpu"][f"{op}/{kind}"] = {arm: statistics.median(v) for arm, v in t.items()}
json.dump(res, open(out, "w"), indent=1)
print(json.dumps(res["cpu"], indent=1), res["failed"])
sys.exit(bool(res["failed"]))
