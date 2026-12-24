#!/usr/bin/env python3
"""run.py count|time KIND PROGRAM OUT.json [--facts on|off] [--rounds R] [--seed S] [--node CMD]

One block of the experiment: every treatment of PERRY_DOE on one program on
this machine. KIND: a server on PORT.

count: instructions from callgrind (Linux), as the difference of two run
lengths, so start-up is not in them, and apart those of the collector's own
functions. The collector of idle time is off, because it starts by the clock.
The base treatment is counted four times first: a load whose counts differ by
more than 0.1 % is not counted further.
time: CPU time of the process with the normal setting, in rounds; each round
runs every treatment once in a new random order.
Every treatment's answer is compared with Node's before anything is measured;
a load that differs is left out and turns the job red.
"""
import argparse, http.client, itertools, json, os, platform, random, re, signal, subprocess, sys, time, zlib

# BASE won in round two and is on wherever something else is tried.
BASE, NEW = ["httpbase", "streamwire"], ["fetchowner", "streamstate", "strloop"]
FACTORS = BASE + ["readstream"] + NEW
name = lambda on: ",".join(f for f in FACTORS if f in on)
ALL = name(FACTORS)
KINDS = {  # per load: path, warm-up, counted and timed units
    "http": {"headers": ("/a/#", 100, 1000, 4000)},
    "pipe": {"file": ("/x/#", 100, 1000, 3000)},
    "send": {"file": ("/x/#", 100, 1000, 3000)},
    "next": {"item": ("/item/#", 20, 60, 300), "api": ("/api/echo?q=#", 30, 200, 600), "page": ("/", 30, 200, 600), "file": ("/robots.txt", 30, 300, 1000)},
}
ap = argparse.ArgumentParser()
ap.add_argument("what", choices=("count", "time")); ap.add_argument("kind", choices=KINDS); ap.add_argument("program"); ap.add_argument("out"); ap.add_argument("--facts", default="off")
ap.add_argument("--rounds", type=int, default=10); ap.add_argument("--seed", type=int, default=1); ap.add_argument("--node", required=True); ap.add_argument("--port", type=int, default=4700)
ap.add_argument("--only", help="count this load alone; the warm-up of the others stays"); ap.add_argument("--times", type=int, default=1, help="so many times the counted units")
a = ap.parse_args()
LOADS = KINDS[a.kind]
if a.what == "time": treatments = ["", name(BASE), ALL]
elif a.kind == "next": treatments = [name(BASE + [f for f, on in zip(NEW, bits) if on]) for bits in itertools.product((0, 1), repeat=len(NEW))] + ["", ALL]
else: treatments = ["", name(BASE), name(BASE + ["readstream"])]
rng = random.Random(f"{a.seed} {a.what} {a.kind} {a.facts}")
FIRST = next(iter(LOADS))
MAC = platform.system() == "Darwin"
cwd = os.path.dirname(os.path.abspath(a.program))


def env(treatment, **more):
    e = {**os.environ, "NODE_ENV": "production", "HOSTNAME": "127.0.0.1", "PORT": str(a.port), "MODE": a.kind, **more}
    e.pop("PERRY_DOE", None)
    if treatment is not None: e["PERRY_DOE"] = treatment
    return e


def server(cmd, treatment, patience, **more):
    p = subprocess.Popen(cmd, cwd=cwd, env=env(treatment, **more), stdout=subprocess.DEVNULL, stderr=subprocess.PIPE, text=True)
    end = time.time() + patience
    while True:
        try:
            c = http.client.HTTPConnection("127.0.0.1", a.port, timeout=patience); c.request("GET", KINDS[a.kind][FIRST][0].replace("#", "0")); c.getresponse().read(); c.close(); return p
        except OSError:
            if p.poll() is not None or time.time() > end:
                p.kill(); sys.exit(f"::error::{cmd} {treatment!r} does not answer: {p.communicate()[1][-800:]}")
            time.sleep(0.1)


def requests(path, n):
    """n requests on one connection; the CRC of status, headers and body of all answers."""
    c, crc = http.client.HTTPConnection("127.0.0.1", a.port, timeout=300), 0
    for i in range(n):
        c.request("GET", path.replace("#", str(i % 97)), headers={"accept": "text/html"})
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
    units = {l: LOADS[l][1] + (LOADS[l][2] * a.times if l == more else 0) for l in LOADS}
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
    out = {l: [(x - b) / LOADS[l][2] / a.times for x, b in zip(instructions(cmd, treatment, l), base)] for l in counted}
    print(treatment or "(none)", out, flush=True); return out


def answer(cmd, treatment):
    p = server(cmd, treatment, 120); crcs = {l: requests(LOADS[l][0], 100) for l in LOADS}; stop(p); return crcs


def timing(cmd, treatment):
    """CPU seconds of one unit of each load."""
    p, out = server(cmd, treatment, 120), {}
    for l, (path, _, _, n) in LOADS.items(): requests(path, n // 3); t = cpu(p); requests(path, n); out[l] = (cpu(p) - t) / n
    stop(p); return out


program, node = [os.path.abspath(a.program)], a.node.split()
want = answer(node, None)
wrong = {}
for t in treatments:
    got = answer(program, t)
    for l in LOADS:
        if got[l] != want[l]: wrong.setdefault(l, []).append(t or "(none)")
# A load whose answer differs from Node's is not measured, and the job is red.
for l, by in wrong.items(): print(f"::error::{a.kind}/{l} differs from Node with {'; '.join(by)}", flush=True)
LOADS = {l: v for l, v in LOADS.items() if l not in wrong}
if not LOADS: sys.exit(1)
print(f"{a.kind}/{' '.join(LOADS)}: {len(treatments)} treatments answer as Node", flush=True)
result = {"what": a.what, "kind": a.kind, "facts": a.facts, "seed": a.seed, "treatments": treatments}
if a.what == "time":
    rows, node_cpu = {t: [] for t in treatments}, []
    for _ in range(a.rounds):
        for t in rng.sample(treatments, len(treatments)): rows[t].append(timing(program, t))
        node_cpu.append(timing(node, None))
    result |= {"loads": list(LOADS), "cpu": rows, "node_cpu": node_cpu}
else:
    counted = [l for l in LOADS if a.only in (None, l)]
    if not counted: sys.exit(f"::error::{a.only} is not to be counted")
    repeats = [per_unit(program, name(BASE), counted) for _ in range(4)]
    spread = {l: max(x[l][0] for x in repeats) / min(x[l][0] for x in repeats) - 1 for l in counted}
    result |= {"times": a.times, "repeats": repeats, "spread": spread}
    unsteady = [l for l in counted if spread[l] > 0.001]
    for l in unsteady: print(f"::error::{a.kind}/{l}: four counts of one treatment differ by {100 * spread[l]:.2f} %, not counted further", flush=True)
    # Its warm-up stays, so that the other loads are counted as before.
    wrong.update(dict.fromkeys(unsteady)); steady = [l for l in counted if l not in unsteady]
    others = [t for t in treatments if t != name(BASE)]
    result |= {"loads": steady, "instructions": {t: per_unit(program, t, steady) for t in rng.sample(others, len(others))} if steady else {}}
json.dump(result, open(a.out, "w"), indent=1)
sys.exit(bool(wrong))
