#!/usr/bin/env python3
"""run.py count|time KIND PROGRAM OUT.json [--compress 0|1] [--rounds R] [--seed S] [--node CMD]

One block of the experiment: every treatment of PERRY_DOE on one program on
this machine. KIND: next = the small Next app;

count: instructions from callgrind (Linux), as the difference of two run
lengths, so start-up is not in them, and apart those of the collector's own
functions. The collector of idle time is off, because it starts by the clock.
No factor is counted four times first: a load whose counts differ by
more than 0.1 % is not counted further.
time: CPU time of the process with the normal setting, in rounds; each round
runs every treatment once in a new random order.
Every treatment's answer is compared with Node's before anything is measured;
a load that differs is left out and turns the job red.
"""
import argparse, http.client, itertools, json, os, platform, random, re, signal, subprocess, sys, time, zlib

FACTORS = ["viewcall", "sharedname", "spreadcall"]
name = lambda on: ",".join(f for f in FACTORS if f in on)
ALL = name(FACTORS)
KINDS = {  # per load: path, warm-up, counted and timed units
    "next": {"item": ("/item/#", 20, 60, 300), "api": ("/api/echo?q=#", 30, 200, 600), "page": ("/", 30, 200, 600), "file": ("/robots.txt", 30, 300, 1000)},
}
ap = argparse.ArgumentParser()
ap.add_argument("what", choices=("count", "time")); ap.add_argument("kind", choices=KINDS); ap.add_argument("program"); ap.add_argument("out"); ap.add_argument("--compress", choices=("0", "1"), default="1")
ap.add_argument("--rounds", type=int, default=10); ap.add_argument("--seed", type=int, default=1); ap.add_argument("--node", required=True); ap.add_argument("--port", type=int, default=4700)
a = ap.parse_args()
LOADS = KINDS[a.kind]
if a.what == "count" and a.kind == "next": treatments = [name([f for f, on in zip(FACTORS, bits) if on]) for bits in itertools.product((0, 1), repeat=3)]
else: treatments = ["", ALL]
rng = random.Random(f"{a.seed} {a.what} {a.kind} {a.compress}")
FIRST = next(iter(LOADS))
MAC = platform.system() == "Darwin"
cwd = os.path.dirname(os.path.abspath(a.program))


def env(treatment, **more):
    e = {**os.environ, "NODE_ENV": "production", "HOSTNAME": "127.0.0.1", "PORT": str(a.port), "NC": a.compress, **more}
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
        c.request("GET", path.replace("#", str(i % 97)), headers={"accept": "text/html", "accept-encoding": "gzip" if a.kind == "gz" else "identity"})
        r = c.getresponse(); body = r.read()
        if r.getheader("content-encoding") == "gzip": body = zlib.decompress(body, 31)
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


# Entries of the runtime whose calls are counted, on the base and with everything on.
WATCH = re.compile(r"^(js_method_|js_typed_feedback_native_call_method|js_native_call_|js_call_member|js_closure_call|perry_probe_get_value|perry_trap|js_function_member|js_bm_|js_typed_array_(set_from|subarray)|js_builtin)|::(native_call_method_tower|prepare|view_get|cell_get|call_direct_body|learn_view|slow_call\w*|ta_\w+_thunk|written_call|declared_chain_call)\b")
CALLS = {}


def calls(path):
    """How often each watched function was called, from a callgrind file."""
    names, seen, callee = {}, {}, None
    for line in open(path, errors="replace"):
        if line.startswith(("fn=", "cfn=")):
            m = re.match(r"c?fn=\((\d+)\)(?: (.*))?", line.rstrip("\n"))
            if m[2]: names[m[1]] = m[2]
            callee = m[1] if line[0] == "c" else None
        elif line.startswith("calls=") and callee:
            seen[callee] = seen.get(callee, 0) + int(line[6:].split()[0])
    total = {}
    for i, n in seen.items():
        f = re.sub(r"'\d+$", "", names.get(i, ""))
        if WATCH.search(f): total[f] = total.get(f, 0) + n
    return total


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
    seen = calls(out)
    os.remove(out)
    rows = [(int(n.replace(",", "")), f) for n, f in re.findall(r"^\s*([\d,]+) \([^)]*\)\s+(\S.*)$", table, re.M) if "PROGRAM TOTALS" not in f]
    if len(rows) < 1000: sys.exit(f"::error::the program has no function names: {len(rows)} rows")
    return int(m[1]), sum(n for n, f in rows if COLLECTOR.search(f)), seen


def per_unit(cmd, treatment, counted):
    base = instructions(cmd, treatment)
    out, seen = {}, {}
    for l in counted:
        x = instructions(cmd, treatment, l); out[l] = [(x[i] - base[i]) / LOADS[l][2] for i in (0, 1)]
        seen[l] = {f: (x[2].get(f, 0) - base[2].get(f, 0)) / LOADS[l][2] for f in x[2].keys() | base[2].keys()}
    if treatment in ("", ALL): CALLS[treatment] = seen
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
result = {"what": a.what, "kind": a.kind, "compress": a.compress, "seed": a.seed, "treatments": treatments}
if a.what == "time":
    rows, node_cpu = {t: [] for t in treatments}, []
    for _ in range(a.rounds):
        for t in rng.sample(treatments, len(treatments)): rows[t].append(timing(program, t))
        node_cpu.append(timing(node, None))
    result |= {"loads": list(LOADS), "cpu": rows, "node_cpu": node_cpu}
else:
    repeats = [per_unit(program, "", LOADS) for _ in range(4)]
    # Steady is judged without the collector: on x64 the number of collections differs from run to run.
    # 穩定與否以扣除回收器後的指令數判斷：x64 上每次執行的回收次數不同。
    own = lambda x, l: x[l][0] - x[l][1]
    whole = {l: max(x[l][0] for x in repeats) / min(x[l][0] for x in repeats) - 1 for l in LOADS}
    spread = {l: max(own(x, l) for x in repeats) / min(own(x, l) for x in repeats) - 1 for l in LOADS}
    result |= {"repeats": repeats, "spread": spread, "spread_whole": whole}
    unsteady = [l for l in LOADS if spread[l] > 0.001]
    for l in unsteady: print(f"::error::{a.kind}/{l}: four counts of one treatment differ by {100 * spread[l]:.2f} %, not counted further", flush=True)
    # Its warm-up stays, so that the other loads are counted as before.
    wrong.update(dict.fromkeys(unsteady)); steady = [l for l in LOADS if l not in unsteady]
    others = [t for t in treatments if t]
    result |= {"loads": steady, "instructions": {t: per_unit(program, t, steady) for t in rng.sample(others, len(others))} if steady else {}}
if a.what == "count": result["calls"] = CALLS
json.dump(result, open(a.out, "w"), indent=1)
sys.exit(bool(wrong))
