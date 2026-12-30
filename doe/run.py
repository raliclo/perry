#!/usr/bin/env python3
"""run.py KIND PROGRAM OUT.json --node CMD [--rounds R] [--seed S]

One block of the experiment: every treatment of PERRY_DOE on one server on this
machine. System calls first (strace on Linux, an interposed counter on macOS),
then instructions (callgrind on Linux, without the kernel; the CPU counter on
macOS, with it), as the difference of two run lengths; then CPU time and wall
time per request, in rounds that run every treatment once in a new random
order. Every treatment's answer is compared with Node's before anything is
measured; a load that differs is left out and turns the job red.

A load is a path and a number of connections. The client sends one request on
each connection, then reads all the answers.
"""
import argparse, itertools, json, os, platform, random, re, shutil, signal, socket, subprocess, sys, tempfile, time, zlib

MAC = platform.system() == "Darwin"
FACTORS = ["coarsetime", "tailjoin"] + (["pollfast"] if MAC else [])
KINDS = {  # per load: path, connections, warm-up, counted and timed requests
    "server": {f"{n}-{c}": (f"/{n}", c, 200, 2000, 8000) for n in ("hello", "big", "chunked") for c in (1, 10)},
    "next": {"api-1": ("/api/echo?q=#", 1, 40, 200, 800), "api-10": ("/api/echo?q=#", 10, 40, 200, 800), "item-1": ("/item/#", 1, 20, 60, 300), "item-10": ("/item/#", 10, 20, 60, 300)},
    "never": {"never": ("", 0, 20000, 200000, 20000000)},
}
ap = argparse.ArgumentParser()
ap.add_argument("kind", choices=KINDS); ap.add_argument("program"); ap.add_argument("out"); ap.add_argument("--node", required=True)
ap.add_argument("--rounds", type=int, default=10); ap.add_argument("--seed", type=int, default=1); ap.add_argument("--port", type=int, default=4700); ap.add_argument("--quick", action="store_true")
a = ap.parse_args()
LOADS = KINDS[a.kind]
if a.quick: LOADS = {k: (p, c, w, max(20, n // 10), max(40, t // 10)) for k, (p, c, w, n, t) in LOADS.items()}
treatments = [",".join(f for f, on in zip(FACTORS, bits) if on) for bits in itertools.product((0, 1), repeat=len(FACTORS))]
rng = random.Random(f"{a.seed} {a.kind}")
here, cwd = os.path.dirname(os.path.abspath(__file__)), os.path.dirname(os.path.abspath(a.program))
tmp = tempfile.mkdtemp()
if MAC:
    subprocess.run(["cc", "-O1", "-o", tmp + "/usage", here + "/usage.c"], check=True)
    subprocess.run(["cc", "-dynamiclib", "-O1", "-o", tmp + "/calls.dylib", here + "/calls.c"], check=True)


def env(treatment, **more):
    e = {**os.environ, "NODE_ENV": "production", "HOSTNAME": "127.0.0.1", "PORT": str(a.port), **more}
    e.pop("PERRY_DOE", None)
    if treatment is not None: e["PERRY_DOE"] = treatment
    return e


def server(cmd, treatment, patience=120, **more):
    p = subprocess.Popen(cmd, cwd=cwd, env=env(treatment, **more), stdout=subprocess.DEVNULL, stderr=subprocess.PIPE, text=True)
    end = time.time() + patience
    while True:
        try: socket.create_connection(("127.0.0.1", a.port), timeout=patience).close(); return p
        except OSError:
            if p.poll() is not None or time.time() > end: p.kill(); sys.exit(f"::error::{cmd} {treatment!r} does not answer: {p.communicate()[1][-800:]}")
            time.sleep(0.05)


class Conn:
    def __init__(self): self.s = socket.create_connection(("127.0.0.1", a.port), timeout=300); self.s.setsockopt(socket.IPPROTO_TCP, socket.TCP_NODELAY, 1); self.b = b""
    def send(self, path): self.s.sendall(f"GET {path} HTTP/1.1\r\nHost: 127.0.0.1:{a.port}\r\nAccept: text/html\r\n\r\n".encode())
    def more(self):
        d = self.s.recv(1 << 18)
        if not d: sys.exit("::error::the server closed a connection")
        self.b += d
    def line(self):
        while (i := self.b.find(b"\r\n")) < 0: self.more()
        out, self.b = self.b[:i], self.b[i + 2:]; return out
    def take(self, n):
        while len(self.b) < n: self.more()
        out, self.b = self.b[:n], self.b[n:]; return out
    def answer(self):
        """Status line and header lines, body, sizes of the chunks (None without chunks)."""
        while (i := self.b.find(b"\r\n\r\n")) < 0: self.more()
        head, self.b = self.b[:i], self.b[i + 4:]
        if m := re.search(rb"(?i)\r\ncontent-length: *(\d+)", head): return head, self.take(int(m[1])), None
        body, sizes = b"", []
        while n := int(self.line(), 16): body += self.take(n); sizes.append(n); self.take(2)
        while self.line(): pass
        return head, body, sizes


def requests(path, conns, n, check=False):
    """n requests; the CRC of all answers when they are checked."""
    cs, crc, i = [Conn() for _ in range(conns)], 0, 0
    while i < n:
        for c in cs: c.send(path.replace("#", str(i % 97))); i += 1
        for c in cs:
            head, body, sizes = c.answer()
            if head[9:12] != b"200": sys.exit(f"::error::{head[:60]!r}")
            if check:
                lines = [l for l in head.split(b"\r\n") if not re.match(rb"(?i)(date|x-request-id):", l)]
                lines = sorted(l.lower() for l in lines)  # main orders Content-Length otherwise than Node
                if a.kind == "next": sizes = None
                text = re.sub(rb'"[A-Za-z0-9_-]{21,22}"', b'"KEY"', body)  # React's random key
                crc = zlib.crc32(repr((lines, sizes)).encode() + text, crc)
    for c in cs: c.s.close()
    return crc


def stop(p):
    # The first child of a tool is the server; the tool itself ends with it.
    p.send_signal(signal.SIGTERM)
    try: return p.communicate(timeout=300)[1]
    except subprocess.TimeoutExpired: p.kill(); return p.communicate()[1]


def usage(p):
    """CPU seconds and instructions so far."""
    if MAC: ns, ins = subprocess.run([tmp + "/usage", str(p.pid)], capture_output=True, text=True, check=True).stdout.split(); return int(ns) / 1e9, int(ins)
    total = 0
    for t in os.listdir(f"/proc/{p.pid}/task"): total += int(open(f"/proc/{p.pid}/task/{t}/schedstat").read().split()[0])
    return total / 1e9, 0


def once(cmd, treatment, n, tool=(), **more):
    t0 = time.perf_counter(); p = subprocess.run([*tool, *cmd, str(n)], cwd=cwd, env=env(treatment, **more), capture_output=True, text=True)
    if p.returncode: sys.exit(f"::error::never: {p.stderr[-400:]}")
    return p.stdout, p.stderr, time.perf_counter() - t0


CALLGRIND = ["valgrind", "--tool=callgrind", f"--callgrind-out-file={tmp}/callgrind"]
COLLECTOR = re.compile(r"perry_runtime::gc::|13perry_runtime2gc")


def collected(text):
    """Instructions of a whole process, and those without the collector's own
    functions: on x64 the number of collections differs from run to run.
    全部的指令數，以及扣除回收器自己函式後的指令數；x64 上每次執行的回收次數不同。"""
    total = int(re.search(r"Collected : (\d+)", text)[1])
    table = subprocess.run(["callgrind_annotate", "--threshold=100", "--auto=no", tmp + "/callgrind"], capture_output=True, text=True, check=True).stdout; os.remove(tmp + "/callgrind")
    rows = [(int(n.replace(",", "")), f) for n, f in re.findall(r"^\s*([\d,]+) \([^)]*\)\s+(\S.*)$", table, re.M) if "PROGRAM TOTALS" not in f]
    if len(rows) < 100: sys.exit(f"::error::the program has no function names: {len(rows)} rows")
    own = sum(n for n, f in rows if COLLECTOR.search(f))
    # A stripped program (no PERRY_KEEP_SYMBOLS) has rows without names: say so instead of taking nothing off.
    if not own and a.kind != "never": sys.exit("::error::no function of the collector is named in the counts: was the program stripped?")
    return total, total - own


def answers(cmd, treatment):
    if a.kind == "never": return {l: once(cmd, treatment, v[2])[0] for l, v in LOADS.items()}
    p = server(cmd, treatment); out = {l: requests(path, c, 100, True) for l, (path, c, *_) in LOADS.items()}; stop(p); return out


def calls(cmd, treatment):
    """System calls per request, by name."""
    out = {}
    if a.kind == "never": return out
    for l, (path, c, warm, n, _) in LOADS.items():
        if MAC:
            p = server(cmd, treatment, DYLD_INSERT_LIBRARIES=tmp + "/calls.dylib"); requests(path, c, warm); time.sleep(0.1)
            os.kill(p.pid, signal.SIGUSR2); time.sleep(0.05); requests(path, c, n); os.kill(p.pid, signal.SIGUSR2); time.sleep(0.05)
            last = [x for x in stop(p).splitlines() if x.startswith("CALLS")][-1]
            out[l] = {k: int(v) / n for k, v in (x.split("=") for x in last.split()[1:])}
        else:
            found = []
            for more in (0, n):
                f = tmp + "/strace"; p = server(cmd, treatment); s = subprocess.Popen(["sudo", "strace", "-f", "-c", "-o", f, "-p", str(p.pid)], stderr=subprocess.PIPE, text=True); s.stderr.readline()
                time.sleep(0.5); requests(path, c, warm + more); stop(p); s.wait(60)
                rows = [x.split() for x in open(f) if re.match(r"\s*\d", x) and not x.rstrip().endswith("total")]
                found.append({x[-1]: int(x[3]) for x in rows}); subprocess.run(["sudo", "rm", f])
            out[l] = {k: round((v - found[0].get(k, 0)) / n, 3) for k, v in found[1].items() if v - found[0].get(k, 0) > n * 0.01}
    return out


def instructions(cmd, treatment):
    """Per load, per request: all instructions, and those without the collector (macOS: the same number)."""
    less = lambda x, y, n: [(p - q) / n for p, q in zip(x, y)]
    out = {}
    if a.kind == "never":
        (path, c, low, high, _), = LOADS.values()
        if MAC: return {"never": None}
        x = [collected(once(cmd, treatment, n, CALLGRIND, PERRY_GC_IDLE_RECLAIM="0")[1]) for n in (low, high)]; return {"never": less(x[1], x[0], high - low)}
    if MAC:
        p = server(cmd, treatment)
        for l, (path, c, warm, n, _) in LOADS.items(): requests(path, c, warm); u = usage(p)[1]; requests(path, c, n * 2); out[l] = [(usage(p)[1] - u) / (n * 2)] * 2
        stop(p); return out
    def run(more):
        p = server(CALLGRIND + cmd, treatment, 900, PERRY_GC_IDLE_RECLAIM="0")
        for l, (path, c, warm, n, _) in LOADS.items(): requests(path, c, warm + (n if l == more else 0))
        return collected(stop(p))
    base = run(None)
    return {l: less(run(l), base, v[3]) for l, v in LOADS.items()}


def timing(cmd, treatment):
    """CPU and wall seconds of one request of each load."""
    if a.kind == "never": x = once(cmd, treatment, LOADS["never"][4])[2] / LOADS["never"][4]; return {"never": x}, {"never": x}
    p, cpu, wall = server(cmd, treatment), {}, {}
    for l, (path, c, _, _, n) in LOADS.items():
        requests(path, c, n // 4); u, t = usage(p)[0], time.perf_counter(); requests(path, c, n)
        wall[l] = (time.perf_counter() - t) / n; cpu[l] = (usage(p)[0] - u) / n
    stop(p); return cpu, wall


program, node = [os.path.abspath(a.program)], a.node.split()
want, wrong = answers(node, None), {}
for t in treatments:
    got = answers(program, t)
    for l in LOADS:
        if got[l] != want[l]: wrong.setdefault(l, []).append(t or "(none)")
for l, by in wrong.items(): print(f"::error::{a.kind}/{l} differs from Node with {'; '.join(by)}", flush=True)
LOADS = {l: v for l, v in LOADS.items() if l not in wrong}
if not LOADS: sys.exit(1)
print(f"{a.kind}/{' '.join(LOADS)}: {len(treatments)} treatments answer as Node", flush=True)
rows = [{"treatment": t, "cpu": [], "wall": []} for t in treatments]
for row in rng.sample(rows, len(rows)):
    row["calls"] = calls(program, row["treatment"]); print(row["treatment"] or "(none)", json.dumps(row["calls"]), flush=True)
for row in rng.sample(rows, len(rows)):
    row["instructions"] = instructions(program, row["treatment"]); print(row["treatment"] or "(none)", row["instructions"], flush=True)
repeats, node_cpu, node_wall = [next(r["instructions"] for r in rows if not r["treatment"])] + [instructions(program, "") for _ in range(3)], [], []
spread = {l: [max(x[l][i] for x in repeats) / min(x[l][i] for x in repeats) - 1 for i in (0, 1)] for l in LOADS if repeats[0][l]}
print("four counts of no treatment differ by (all, without the collector):", json.dumps(spread), flush=True)
for _ in range(a.rounds):
    for row in rng.sample(rows, len(rows)): c, w = timing(program, row["treatment"]); row["cpu"].append(c); row["wall"].append(w)
    c, w = timing(node, None); node_cpu.append(c); node_wall.append(w)
json.dump({"kind": a.kind, "seed": a.seed, "factors": FACTORS, "loads": list(LOADS), "rows": rows, "spread": spread, "node_cpu": node_cpu, "node_wall": node_wall}, open(a.out, "w"), indent=1)
shutil.rmtree(tmp); sys.exit(bool(wrong))
