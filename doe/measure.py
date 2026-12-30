#!/usr/bin/env python3
"""measure.py OUT.json ARM=DIR...: instructions per operation of each arm's
programs (nf: run-time texts, rx: RegExp calls) and of Node: the difference of two run lengths, so
start-up is not in it. DIR `node:FOLDER` runs the sources with Node. Linux
counts with callgrind, macOS with the processor's counter (least of three).
The CPU time of the issue's program follows, in rounds of random order."""
import json, os, platform, random, re, resource, statistics, subprocess, sys, tempfile

MAC = platform.system() == "Darwin"
OPS = {"nf": "empty loop loopv readlocal assign prop append callf global method cond ser route valid".split(),
       "rx": "test_rec test_a exec_miss exec0 exec1 exec4 exec_named exec_named4 exec_big".split()}
out, arms = sys.argv[1], dict(a.split("=", 1) for a in sys.argv[2:])


def program(where, name):
    if where.startswith("node:"): return ["node", "--experimental-strip-types", f"{where[5:]}/{name}.ts"]
    return [f"{where}/{name}"]


def count(cmd):
    """Instructions of one run."""
    log = tempfile.mktemp()
    full = ["/usr/bin/time", "-l", "-o", log, *cmd] if MAC else ["valgrind", "--tool=callgrind", "--callgrind-out-file=" + log, *cmd]
    env = {**os.environ, "NODE_NO_WARNINGS": "1"}
    p = subprocess.Popen(full, stdout=subprocess.PIPE, stderr=subprocess.PIPE, text=True, env=env)
    _, err = p.communicate(timeout=1200)
    assert p.returncode == 0, (cmd, err[-600:])
    text = open(log).read(); os.unlink(log)
    return int(re.search(r"(\d+)\s+instructions retired", text)[1] if MAC else re.search(r"^(?:summary|totals): (\d+)", text, re.M)[1])


def per(cmd, a, b):
    def one(n): return min(count([*cmd, str(n)]) for _ in range(3 if MAC else 1))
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
    for name, ops in OPS.items():
        for op in ops:
            a, b = (20000, 120000) if node else (1000, 6000)
            try: got[op] = per([*program(where, name), op], a, b)
            except Exception as e: res["failed"].append(f"{arm} {op} {e!r}"[:300])
    print(arm, {k: round(v) for k, v in got.items()}, flush=True)
rng = random.Random(1)
for name, op, n in (("nf", "ser", 20000), ("nf", "route", 20000), ("nf", "valid", 20000), ("nf", "loopv", 5000), ("rx", "test_rec", 500000), ("rx", "exec4", 200000), ("rx", "exec_named4", 200000)):
    t = {arm: [] for arm in arms}
    for _ in range(15):
        order = list(arms); rng.shuffle(order)
        for arm in order: t[arm].append(cpu([*program(arms[arm], name), op, str(n)]) * 1e9 / n)
    res["cpu"][op] = {arm: statistics.median(v) for arm, v in t.items()}
json.dump(res, open(out, "w"), indent=1)
print(json.dumps(res["cpu"], indent=1), res["failed"])
sys.exit(bool(res["failed"]))
