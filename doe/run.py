#!/usr/bin/env python3
"""run.py count|time OUT.json --arm NAME=PROGRAM ... --node CMD --cwd DIR [--rounds R] [--seed S]

One block of the experiment: the same small Next app compiled by each arm, on
this machine. The arms are the first program (the base) and the change.

count: instructions from callgrind (Linux), as the difference of two run
lengths, so start-up is not in them, and apart those of the collector's own
functions. The collector of idle time is off, because it starts by the clock.
Every arm is counted REPEATS times; a load is steady when the counts of each
arm differ by no more than 0.1 % without the collector.
time: CPU time of the process with the normal setting, in rounds; each round
runs every arm and Node once in a new random order.
Every arm's answer is compared with Node's before anything is measured;
a load that differs is left out and turns the job red.
"""
import argparse, http.client, json, os, platform, random, re, signal, subprocess, sys, time, zlib

REPEATS = 3
LOADS = {  # path, warm-up, counted and timed units
    "item": ("/item/#", 20, 3000, 300), "api": ("/api/echo?q=#", 30, 3000, 600), "page": ("/", 30, 3000, 600), "file": ("/robots.txt", 30, 3000, 1000),
}
ap = argparse.ArgumentParser()
ap.add_argument("what", choices=("count", "time")); ap.add_argument("out"); ap.add_argument("--arm", action="append", required=True); ap.add_argument("--cwd", required=True)
ap.add_argument("--rounds", type=int, default=25); ap.add_argument("--seed", type=int, default=1); ap.add_argument("--node", required=True); ap.add_argument("--port", type=int, default=4700)
a = ap.parse_args()
PROGRAM = {n: [os.path.abspath(p)] for n, p in (x.split("=", 1) for x in a.arm)}
treatments = list(PROGRAM)
rng = random.Random(f"{a.seed} {a.what}")
FIRST = next(iter(LOADS))
MAC = platform.system() == "Darwin"
cwd = os.path.abspath(a.cwd)


def env(treatment, **more):
    e = {**os.environ, "NODE_ENV": "production", "HOSTNAME": "127.0.0.1", "PORT": str(a.port), "NC": "1", **more}
    return e


def server(cmd, treatment, patience, **more):
    p = subprocess.Popen(cmd, cwd=cwd, env=env(treatment, **more), stdout=subprocess.DEVNULL, stderr=subprocess.PIPE, text=True)
    end = time.time() + patience
    while True:
        try:
            c = http.client.HTTPConnection("127.0.0.1", a.port, timeout=patience); c.request("GET", LOADS[FIRST][0].replace("#", "0")); c.getresponse().read(); c.close(); return p
        except OSError:
            if p.poll() is not None or time.time() > end:
                p.kill(); sys.exit(f"::error::{cmd} {treatment!r} does not answer: {p.communicate()[1][-800:]}")
            time.sleep(0.1)


def requests(path, n):
    """n requests on one connection; the CRC of status, headers and body of all answers."""
    c, crc = http.client.HTTPConnection("127.0.0.1", a.port, timeout=300), 0
    for i in range(n):
        c.request("GET", path.replace("#", str(i % 97)), headers={"accept": "text/html", "accept-encoding": "identity"})
        r = c.getresponse(); body = r.read()
        if r.status != 200: sys.exit(f"::error::status {r.status} at request {i}")
        head = sorted((k.lower(), v) for k, v in r.getheaders() if k.lower() not in ("date", "x-request-id"))
        # React gives every request its own random key.
        text = re.sub(rb'"[A-Za-z0-9_-]{21,22}"', b'"KEY"', body)
        crc = zlib.crc32(repr(head).encode() + text, crc)
    c.close(); return crc


def stop(p):
    p.send_signal(signal.SIGTERM)
    try: return p.communicate(timeout=300)[1]
    except subprocess.TimeoutExpired: p.kill(); return p.communicate()[1]


def cpu(p):
    if MAC:
        h = subprocess.run(["ps", "-o", "time=", "-p", str(p.pid)], capture_output=True, text=True).stdout.strip().split(":")
        return sum(float(x) * 60 ** i for i, x in enumerate(reversed(h)))
    f = open(f"/proc/{p.pid}/stat").read().rsplit(")", 1)[1].split(); return (int(f[11]) + int(f[12])) / os.sysconf("SC_CLK_TCK")


COLLECTOR = re.compile(r"perry_runtime::gc::|13perry_runtime2gc")


def instructions(cmd, treatment, more=None):
    """Instructions of a whole process, all and those of the collector's own
    functions: every load's warm-up, and the counted units of the load `more`."""
    units = {l: LOADS[l][1] + (LOADS[l][2] if l == more else 0) for l in LOADS}
    out = os.path.abspath(a.out) + ".callgrind"
    p = server(["valgrind", "--tool=callgrind", f"--callgrind-out-file={out}"] + cmd, treatment, 900, PERRY_GC_IDLE_RECLAIM="0")
    for l in LOADS: requests(LOADS[l][0], units[l])
    text = stop(p)
    m = re.search(r"Collected : (\d+)", text)
    if not m: sys.exit(f"::error::no instruction count: {text[-800:]}")
    table = subprocess.run(["callgrind_annotate", "--threshold=100", "--auto=no", out], capture_output=True, text=True, check=True).stdout
    os.remove(out)
    rows = [(int(n.replace(",", "")), f) for n, f in re.findall(r"^\s*([\d,]+) \([^)]*\)\s+(\S.*)$", table, re.M) if "PROGRAM TOTALS" not in f]
    if len(rows) < 1000: sys.exit(f"::error::the program has no function names: {len(rows)} rows")
    return int(m[1]), sum(n for n, f in rows if COLLECTOR.search(f))


def per_unit(cmd, treatment, counted):
    base = instructions(cmd, treatment)
    out = {l: [(x - b) / LOADS[l][2] for x, b in zip(instructions(cmd, treatment, l), base)] for l in counted}
    print(treatment or "(none)", out, flush=True); return out


def answer(cmd, treatment):
    p = server(cmd, treatment, 120); crcs = {l: requests(LOADS[l][0], 100) for l in LOADS}; stop(p); return crcs


def timing(cmd, treatment):
    """CPU seconds of one unit of each load."""
    p, out = server(cmd, treatment, 120), {}
    for l, (path, _, _, n) in LOADS.items(): requests(path, n // 3); t = cpu(p); requests(path, n); out[l] = (cpu(p) - t) / n
    stop(p); return out


node = a.node.split()
want = answer(node, None)
wrong = {}
for t in treatments:
    got = answer(PROGRAM[t], t)
    for l in LOADS:
        if got[l] != want[l]: wrong.setdefault(l, []).append(t)
for l, by in wrong.items(): print(f"::error::{l} differs from Node with {'; '.join(by)}", flush=True)
LOADS = {l: v for l, v in LOADS.items() if l not in wrong}
if not LOADS: sys.exit(1)
print(f"{' '.join(LOADS)}: {len(treatments)} arms answer as Node", flush=True)
result = {"what": a.what, "seed": a.seed, "arms": treatments, "loads": list(LOADS)}
if a.what == "time":
    rows = {t: [] for t in treatments + ["node"]}
    for _ in range(a.rounds):
        for t in rng.sample(list(rows), len(rows)): rows[t].append(timing(node if t == "node" else PROGRAM[t], t))
    result["cpu"] = rows
else:
    rows = {t: [] for t in treatments}
    for _ in range(REPEATS):
        for t in rng.sample(treatments, len(treatments)): rows[t].append(per_unit(PROGRAM[t], t, LOADS))
        json.dump(result | {"instructions": rows}, open(a.out, "w"), indent=1)
    result["instructions"] = rows
    # Steady is judged without the collector: on x64 the number of collections differs from run to run.
    spread = lambda values: max(values) / min(values) - 1
    result["spread"] = {l: max(spread([x[l][0] - x[l][1] for x in rows[t]]) for t in rows) for l in LOADS}
    result["spread_whole"] = {l: max(spread([x[l][0] for x in rows[t]]) for t in rows) for l in LOADS}
    for l, x in result["spread"].items():
        if x > 0.001: print(f"::error::{l}: the counts of one arm differ by {100 * x:.2f} %", flush=True); wrong[l] = 1
json.dump(result, open(a.out, "w"), indent=1)
sys.exit(bool(wrong))
