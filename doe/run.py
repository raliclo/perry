#!/usr/bin/env python3
"""run.py KIND PROGRAM OUT.json [--facts on|off] [--rounds R] [--seed S] [--node CMD]

One block of the experiment: every treatment of PERRY_DOE on one program on
this machine. KIND: a server on PORT.

Counts: instructions from callgrind, as the
difference of two run lengths, so start-up is not in them. Time: CPU time of
the process, in rounds; each round runs every treatment once in a new random
order. Every treatment's answer is compared with Node's before anything is
measured; a load that differs is left out and turns the job red.

KIND plain is no server: PROGRAM KIND N runs N operations of one kind.
Every count of KIND server is of one load alone, so that the collections of
the large answers do not fall into the counts of the small ones.
"""
import argparse, http.client, itertools, json, os, re, resource, signal, socket, subprocess, sys, time, zlib, random

FACTORS = ["jsonvalid", "sendlean", "jsonscan"]
SIZES = {"300": (300, 600, 3000), "5000": (200, 400, 2400), "96000": (60, 120, 600), "1000000": (12, 36, 90)}
KINDS = {  # per load: path, warm-up, counted and timed units
    "server": {f"{m}-{cs}-{n}": (f"/{m}/{cs}/{n}", *u) for m in ("set", "head", "json", "resp") for cs in "az" for n, u in SIZES.items()},
    "plain": {k: (k, 2000, 20000, 1500000) for k in ("text", "map", "bytes")},
    "next": {"api": ("/api/echo?q=#", 30, 200, 600), "list-z-5000": ("/api/list?cs=z&n=5000", 30, 200, 600), "list-z-1000000": ("/api/list?cs=z&n=1000000", 6, 20, 60), "page": ("/", 30, 200, 600)},
}
ap = argparse.ArgumentParser()
ap.add_argument("kind", choices=KINDS); ap.add_argument("program"); ap.add_argument("out"); ap.add_argument("--facts", default="off")
ap.add_argument("--rounds", type=int, default=10); ap.add_argument("--seed", type=int, default=1); ap.add_argument("--node", required=True); ap.add_argument("--port", type=int, default=4700)
a = ap.parse_args()
LOADS = KINDS[a.kind]
UNIT = a.kind == "plain"
RAW = a.kind == "server"
treatments = [",".join(f for f, on in zip(FACTORS, bits) if on) for bits in itertools.product((0, 1), repeat=len(FACTORS))]
rng = random.Random(f"{a.seed} {a.kind} {a.facts}")
FIRST = next(iter(LOADS))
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
    """n requests on one connection; the CRC of status, headers and body of all
    answers. KIND server: of the head's own bytes, only the time masked."""
    sock = socket.create_connection(("127.0.0.1", a.port), timeout=300); sock.setsockopt(socket.IPPROTO_TCP, socket.TCP_NODELAY, 1)
    f, crc = sock.makefile("rb", 1 << 20), 0
    for i in range(n):
        sock.sendall(f"GET {path.replace('#', str(i % 97))} HTTP/1.1\r\nHost: 127.0.0.1\r\nAccept: text/html\r\n\r\n".encode())
        head = b""
        while not head.endswith(b"\r\n\r\n"):
            line = f.readline()
            if not line: sys.exit(f"::error::{path}: connection ended at request {i}")
            head += line
        if not head.startswith(b"HTTP/1.1 200 "): sys.exit(f"::error::{path}: {head[:60]} at request {i}")
        sized = re.search(rb"(?i)\r\ncontent-length: (\d+)", head)
        if sized: body = f.read(int(sized[1]))
        else:
            parts = []
            while size := int(f.readline(), 16): parts.append(f.read(size)); f.readline()
            f.readline(); body = b"".join(parts)
        if RAW: head = re.sub(rb"\r\nDate: [^\r]{29}\r", b"\r\nDate: *\r", head)
        else:
            head = repr(sorted(l for l in head.lower().split(b"\r\n") if not l.startswith((b"date:", b"x-request-id:")))).encode()
            # React gives every request its own random key.
            body = re.sub(rb'"[A-Za-z0-9_-]{21,22}"', b'"KEY"', body)
        crc = zlib.crc32(body, zlib.crc32(head, crc))
    sock.close(); return crc


def stop(p):
    p.send_signal(signal.SIGTERM)
    try: return p.communicate(timeout=300)[1]
    except subprocess.TimeoutExpired: p.kill(); return p.communicate()[1]


def cpu(p):
    f = open(f"/proc/{p.pid}/stat").read().rsplit(")", 1)[1].split(); return (int(f[11]) + int(f[12])) / os.sysconf("SC_CLK_TCK")


def instructions(cmd, treatment, more, alone, counting):
    """Instructions of a whole process: every load's warm-up (or only that of
    `more`), and the counted units of the load `more`."""
    p = server(["valgrind", "--tool=callgrind", "--callgrind-out-file=/dev/null", *cmd], treatment, 900, PERRY_GC_IDLE_RECLAIM="0")
    for l in [more] if alone else LOADS: requests(LOADS[l][0], LOADS[l][1])
    if counting: requests(LOADS[more][0], LOADS[more][2])
    text = stop(p); m = re.search(r"Collected : (\d+)", text)
    if not m: sys.exit(f"::error::no instruction count: {text[-800:]}")
    return int(m[1])


def per_unit(cmd, treatment):
    if RAW: return {l: (instructions(cmd, treatment, l, True, True) - instructions(cmd, treatment, l, True, False)) / LOADS[l][2] for l in LOADS}
    base = instructions(cmd, treatment, None, False, False)
    return {l: (instructions(cmd, treatment, l, False, True) - base) / LOADS[l][2] for l in LOADS}


def answer(cmd, treatment):
    p = server(cmd, treatment, 120); crcs = {l: requests(LOADS[l][0], min(100, LOADS[l][1])) for l in LOADS}; stop(p); return crcs


def timing(cmd, treatment):
    """CPU seconds of one unit of each load."""
    p, out = server(cmd, treatment, 120), {}
    for l, (path, _, _, n) in LOADS.items(): requests(path, n // 3); t = cpu(p); requests(path, n); out[l] = (cpu(p) - t) / n
    stop(p); return out


def unit(cmd, treatment, load, n, tool=(), **more):
    """One run of N operations: its output, stderr and CPU seconds."""
    spent = lambda: (lambda r: r.ru_utime + r.ru_stime)(resource.getrusage(resource.RUSAGE_CHILDREN))
    t = spent(); p = subprocess.run([*tool, *cmd, load, str(n)], cwd=cwd, env=env(treatment, **more), capture_output=True, text=True, timeout=1800)
    if p.returncode: sys.exit(f"::error::{load} {treatment!r}: {p.stderr[-800:]}")
    return p.stdout, p.stderr, spent() - t


if UNIT:
    def answer(cmd, treatment): return {l: unit(cmd, treatment, l, 5000)[0] for l in LOADS}

    def per_unit(cmd, treatment):
        out = {}
        for l, (_, low, high, _) in LOADS.items():
            found = [re.search(r"Collected : (\d+)", unit(cmd, treatment, l, n, ("valgrind", "--tool=callgrind", "--callgrind-out-file=/dev/null"), PERRY_GC_IDLE_RECLAIM="0")[1]) for n in (low, high)]
            counts = [int(m[1]) if m else 0 for m in found]
            if not all(counts): sys.exit(f"::error::no instruction count for {l}")
            out[l] = (counts[1] - counts[0]) / (high - low)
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
json.dump({"kind": a.kind, "facts": a.facts, "seed": a.seed, "factors": FACTORS, "loads": list(LOADS), "rows": rows, "again": again, "node_cpu": node_cpu}, open(a.out, "w"), indent=1)
sys.exit(bool(wrong))
