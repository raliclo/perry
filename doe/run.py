#!/usr/bin/env python3
"""run.py KIND PROGRAM OUT.json [--facts on|off] [--rounds R] [--seed S] [--node CMD]

One block of the experiment: every treatment of PERRY_DOE on one program on
this machine. KIND: a server on PORT.

Counts: instructions from callgrind (Linux) or the CPU counter (macOS), as the
difference of two run lengths, so start-up is not in them. Time: CPU time of
the process, in rounds; each round runs every treatment once in a new random
order. Every treatment's answer is compared with Node's before anything is
measured; a load that differs is left out and turns the job red.

KIND unit is no server: PROGRAM KIND N runs N operations of one kind.
"""
import argparse, http.client, itertools, json, os, platform, random, re, resource, signal, subprocess, sys, time, zlib

# The factors that can touch the program; each kind is a full factorial of them.
FACTORS = ["thenlatch", "recordlatch", "envcache"] + ["tlvonce"] * (platform.system() == "Darwin")  # tlvonce is another binary
KINDS = {  # per load: path, warm-up, counted and timed units
    "unit": {k: (k, 2000, 20000, 3000000) for k in ("pair", "rest", "forof", "spread", "entries", "object", "literal", "array", "fn", "instance", "number", "resolve", "env", "envmiss", "strings", "never")},
    "next": {"item": ("/item/#", 20, 60, 300), "api": ("/api/echo?q=#", 30, 200, 600), "page": ("/", 30, 200, 600), "file": ("/robots.txt", 30, 300, 1000)},
}
ap = argparse.ArgumentParser()
ap.add_argument("kind", choices=KINDS); ap.add_argument("program"); ap.add_argument("out"); ap.add_argument("--facts", default="off")
ap.add_argument("--rounds", type=int, default=10); ap.add_argument("--seed", type=int, default=1); ap.add_argument("--node", required=True); ap.add_argument("--port", type=int, default=4700)
a = ap.parse_args()
LOADS = KINDS[a.kind]
UNIT = a.kind == "unit"
treatments = [",".join(f for f, on in zip(FACTORS, bits) if on) for bits in itertools.product((0, 1), repeat=len(FACTORS))]
rng = random.Random(f"{a.seed} {a.kind} {a.facts}")
FIRST = next(iter(LOADS))
MAC = platform.system() == "Darwin"
cwd = os.path.dirname(os.path.abspath(a.program))


def env(treatment, **more):
    e = {**os.environ, "NODE_ENV": "production", "HOSTNAME": "127.0.0.1", "PORT": str(a.port), "MODE": a.kind, **more}
    e.pop("PERRY_DOE", None)
    e["DOE_SET"] = "a value of the environment"
    if treatment is not None: e["PERRY_DOE"] = ",".join(f for f in treatment.split(",") if f != "tlvonce")
    return e


def program_of(cmd, treatment):
    return [cmd[0] + "-tlvonce"] if treatment and "tlvonce" in treatment else cmd


def server(cmd, treatment, patience, **more):
    p = subprocess.Popen(program_of(cmd, treatment) if cmd == program else cmd, cwd=cwd, env=env(treatment, **more), stdout=subprocess.DEVNULL, stderr=subprocess.PIPE, text=True)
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


def instructions(cmd, treatment, more=None):
    """Instructions of a whole process: every load's warm-up, and the counted units of the load `more`."""
    units = {l: LOADS[l][1] + (LOADS[l][2] if l == more else 0) for l in LOADS}
    tool = ["/usr/bin/time", "-l"] if MAC else ["valgrind", "--tool=callgrind", "--callgrind-out-file=/dev/null"]
    if MAC: return None
    p = server(tool + cmd, treatment, 900, PERRY_GC_IDLE_RECLAIM="0")
    for l in LOADS: requests(LOADS[l][0], units[l])
    text = stop(p)
    m = re.search(r"(\d+)\s+instructions retired" if MAC else r"Collected : (\d+)", text)
    if not m: sys.exit(f"::error::no instruction count: {text[-800:]}")
    return int(m[1])


def per_unit(cmd, treatment):
    base = instructions(cmd, treatment)
    return {l: None if base is None else (instructions(cmd, treatment, l) - base) / LOADS[l][2] for l in LOADS}


def answer(cmd, treatment):
    p = server(cmd, treatment, 120); crcs = {l: requests(LOADS[l][0], 100) for l in LOADS}; stop(p); return crcs


def timing(cmd, treatment):
    """CPU seconds of one unit of each load."""
    p, out = server(cmd, treatment, 120), {}
    for l, (path, _, _, n) in LOADS.items(): requests(path, n // 3); t = cpu(p); requests(path, n); out[l] = (cpu(p) - t) / n
    stop(p); return out


def unit(cmd, treatment, load, n, tool=(), **more):
    """One run of N operations: its output, stderr and CPU seconds."""
    spent = lambda: (lambda r: r.ru_utime + r.ru_stime)(resource.getrusage(resource.RUSAGE_CHILDREN))
    t = spent(); p = subprocess.run([*tool, *program_of(cmd, treatment), load, str(n)], cwd=cwd, env=env(treatment, **more), capture_output=True, text=True, timeout=1800)
    if p.returncode: sys.exit(f"::error::{load} {treatment!r}: {p.stderr[-800:]}")
    return p.stdout, p.stderr, spent() - t


if UNIT:
    def answer(cmd, treatment): return {l: unit(cmd, treatment, l, 5000)[0] for l in LOADS}

    def per_unit(cmd, treatment):
        out = {}
        for l, (_, low, high, _) in LOADS.items():
            tool, pattern = (["/usr/bin/time", "-l"], r"(\d+)\s+instructions retired") if MAC else (["valgrind", "--tool=callgrind", "--callgrind-out-file=/dev/null"], r"Collected : (\d+)")
            if MAC: low, high = low * 20, high * 20
            found = [re.search(pattern, unit(cmd, treatment, l, n, tool, PERRY_GC_IDLE_RECLAIM="0")[1]) for n in (low, high)]
            counts = [int(m[1]) if m else 0 for m in found]
            # A hosted macOS runner may have no counter. / 代管的 macOS 執行機可能沒有計數器
            if not MAC and not all(counts): sys.exit(f"::error::no instruction count for {l}")
            out[l] = (counts[1] - counts[0]) / (high - low) if all(counts) and counts[1] > counts[0] else None
        return out

    def timing(cmd, treatment): return {l: unit(cmd, treatment, l, n)[2] / n for l, (_, _, _, n) in LOADS.items()}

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
rows = [{"treatment": t, "cpu": []} for t in treatments]
for row in rng.sample(rows, len(rows)):
    row["instructions"] = per_unit(program, row["treatment"]); print(row["treatment"] or "(none)", row["instructions"], flush=True)
# The empty treatment counted again: what a difference of nothing looks like.
again, node_cpu = per_unit(program, ""), []
for _ in range(a.rounds):
    for row in rng.sample(rows, len(rows)): row["cpu"].append(timing(program, row["treatment"]))
    node_cpu.append(timing(node, None))
json.dump({"kind": a.kind + (" on macOS" if MAC else ""), "facts": a.facts, "seed": a.seed, "factors": FACTORS, "loads": list(LOADS), "rows": rows, "again": again, "node_cpu": node_cpu}, open(a.out, "w"), indent=1)
sys.exit(bool(wrong))
