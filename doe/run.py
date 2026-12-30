#!/usr/bin/env python3
"""run.py KIND OUT.json --arms DIR --node SCRIPT [--rounds R] [--seed S]
One block: DIR/<arm>/<program> is one server built by each arm. An arm NAME+VAR=VALUE
is NAME with that variable set. Counts: instructions of one request (callgrind, or
the CPU counter of macOS where the machine has one), as the difference of two run
lengths. Time: CPU time of the server process, in rounds; each round runs every arm
once, in a new random order. Every answer is compared with Node's first.
計數為兩種長度之差；時間為伺服器行程的 CPU 時間，每輪以隨機順序執行每個版本一次。"""
import argparse, ctypes, http.client, json, os, platform, random, re, signal, socket, subprocess, sys, time, zlib

SIZES = {"300": (300, 600, 3000), "5000": (200, 400, 2400), "96000": (60, 120, 600), "1000000": (12, 36, 90)}
KINDS = {  # per load: path, warm-up, counted and timed requests
    "server": {**{f"{m}-{cs}-{n}": (f"/{m}/{cs}/{n}", *u) for m in ("set", "head", "json", "resp") for cs in "az" for n, u in SIZES.items()},
               **{f"{m}-a-{n}": (f"/{m}/a/{n}", *SIZES[n]) for m in ("page", "route", "send", "express", "created") for n in ("300", "5000")}},
    "next": {"api": ("/api/echo?q=#", 30, 200, 600), "list-z-5000": ("/api/list?cs=z&n=5000", 30, 200, 600), "list-z-1000000": ("/api/list?cs=z&n=1000000", 6, 20, 60), "page": ("/", 30, 200, 600), "robots": ("/robots.txt", 30, 600, 600)},
}
PROGRAM = {"server": "server", "next": "next/server-perry"}
ap = argparse.ArgumentParser()
ap.add_argument("kind", choices=KINDS); ap.add_argument("out"); ap.add_argument("--arms", required=True); ap.add_argument("--also", action="append", default=[]); ap.add_argument("--node", required=True)
ap.add_argument("--rounds", type=int, default=10); ap.add_argument("--seed", type=int, default=1); ap.add_argument("--port", type=int, default=4700)
a = ap.parse_args()
LOADS, RAW, MAC = KINDS[a.kind], a.kind == "server", platform.system() == "Darwin"
rng = random.Random(f"{a.seed} {a.kind}")
arms = {n: ([os.path.join(os.path.abspath(a.arms), n, PROGRAM[a.kind])], {}) for n in sorted(os.listdir(a.arms))}
for x in a.also: n, v = x.split("+", 1); arms[x] = (arms[n][0], dict([v.split("=", 1)]))
node = (["node", os.path.abspath(a.node)], {})


class Timebase(ctypes.Structure): _fields_ = [("n", ctypes.c_uint32), ("d", ctypes.c_uint32)]


def usage(pid):
    """(CPU seconds, instructions) of a process so far."""
    if not MAC:
        f = open(f"/proc/{pid}/stat").read().rsplit(")", 1)[1].split(); return (int(f[11]) + int(f[12])) / os.sysconf("SC_CLK_TCK"), 0
    lib, words, tb = ctypes.CDLL(None), (ctypes.c_uint64 * 64)(), Timebase()
    lib.proc_pid_rusage.argtypes = [ctypes.c_int, ctypes.c_int, ctypes.c_void_p]; lib.mach_timebase_info(ctypes.byref(tb))
    if lib.proc_pid_rusage(pid, 4, words): sys.exit("::error::no usage of the server")
    return (words[2] + words[3]) * tb.n / tb.d / 1e9, words[31]


def server(cmd, more, patience=120):
    if a.kind == "next":  # the program holds the folder it was compiled in
        if os.path.lexists("out/next"): os.remove("out/next")
        os.makedirs("out", exist_ok=True); os.symlink(os.path.dirname(cmd[-1]), "out/next")
    env = {**os.environ, "NODE_ENV": "production", "HOSTNAME": "127.0.0.1", "PORT": str(a.port), **more}
    p = subprocess.Popen(cmd, cwd=os.path.dirname(cmd[-1]), env=env, stdout=subprocess.DEVNULL, stderr=subprocess.PIPE, text=True); end = time.time() + patience
    while True:
        try:
            c = http.client.HTTPConnection("127.0.0.1", a.port, timeout=patience); c.request("GET", next(iter(LOADS.values()))[0].replace("#", "0")); c.getresponse().read(); c.close(); return p
        except OSError:
            if p.poll() is not None or time.time() > end: p.kill(); sys.exit(f"::error::{cmd} does not answer: {p.communicate()[1][-800:]}")
            time.sleep(0.1)


def requests(path, n):
    """n requests on one connection; the CRC of all answers. KIND server: of the
    head's own bytes too, only the time masked."""
    sock = socket.create_connection(("127.0.0.1", a.port), timeout=300); sock.setsockopt(socket.IPPROTO_TCP, socket.TCP_NODELAY, 1)
    f, crc = sock.makefile("rb", 1 << 20), 0
    for i in range(n):
        sock.sendall(f"GET {path.replace('#', str(i % 97))} HTTP/1.1\r\nHost: 127.0.0.1\r\nAccept: text/html\r\n\r\n".encode()); head = b""
        while not head.endswith(b"\r\n\r\n"):
            line = f.readline()
            if not line: sys.exit(f"::error::{path}: connection ended at request {i}")
            head += line
        if not re.match(rb"HTTP/1.1 20[01] ", head): sys.exit(f"::error::{path}: {head[:60]} at request {i}")
        if sized := re.search(rb"(?i)\r\ncontent-length: (\d+)", head): body = f.read(int(sized[1]))
        else:
            parts = []
            while size := int(f.readline(), 16): parts.append(f.read(size)); f.readline()
            f.readline(); body = b"".join(parts)
        if RAW: head = re.sub(rb"\r\nDate: [^\r]{29}\r", b"\r\nDate: *\r", head)
        else:
            head = repr(sorted(l for l in head.lower().split(b"\r\n") if not l.startswith((b"date:", b"x-request-id:", b"last-modified:", b"etag: w/")))).encode()
            body = re.sub(rb'"[A-Za-z0-9_-]{21,22}"', b'"KEY"', body)  # React gives every request its own random key
        crc = zlib.crc32(body, zlib.crc32(head, crc))
    sock.close(); return crc


def stop(p):
    p.send_signal(signal.SIGTERM)
    try: return p.communicate(timeout=300)[1]
    except subprocess.TimeoutExpired: p.kill(); return p.communicate()[1]


def whole(cmd, more, l, counted):
    """Instructions of a whole process: the warm-up of load `l`, and its counted requests."""
    p = server(["valgrind", "--tool=callgrind", "--callgrind-out-file=/dev/null", *cmd], {**more, "PERRY_GC_IDLE_RECLAIM": "0"}, 900)
    requests(LOADS[l][0], LOADS[l][1])
    if counted: requests(LOADS[l][0], LOADS[l][2])
    m = re.search(r"Collected : (\d+)", text := stop(p))
    if not m: sys.exit(f"::error::no instruction count: {text[-800:]}")
    return int(m[1])


def count(arm):
    if not MAC: return {l: (whole(*arm, l, True) - whole(*arm, l, False)) / LOADS[l][2] for l in LOADS}
    p, out = server(*arm), {}
    for l, (path, _, _, n) in LOADS.items(): requests(path, n // 3); t = usage(p.pid)[1]; requests(path, n); out[l] = (usage(p.pid)[1] - t) / n
    stop(p); return out if min(out.values()) > 0 else None  # a hosted Mac may have no counter


def answer(arm):
    p = server(*arm); out = {l: requests(LOADS[l][0], min(100, LOADS[l][1])) for l in LOADS}; stop(p); return out


def timing(arm):
    p, out = server(*arm), {}
    for l, (path, _, _, n) in LOADS.items(): requests(path, n // 3); t = usage(p.pid)[0]; requests(path, n); out[l] = (usage(p.pid)[0] - t) / n
    stop(p); return out


LAST = max(n for n in arms if n[0].isdigit())  # earlier commits, as main, write Content-Length before Connection
want, wrong = answer(node), {}
for n, arm in arms.items():
    for l, crc in answer(arm).items():
        if crc != want[l]: wrong.setdefault(n, []).append(l)
for n, ls in wrong.items(): print(f"::{'error' if n == LAST else 'warning'}::{n} differs from Node: {' '.join(ls)}", flush=True)
counts = {}
for n in rng.sample(list(arms), len(arms)): counts[n] = count(arms[n]); print("counted", n, flush=True)
again = count(arms["base"]); cpu = {n: [] for n in [*arms, "node"]}
for _ in range(a.rounds):
    for n in rng.sample(list(cpu), len(cpu)): cpu[n].append(timing(arms.get(n, node)))
json.dump({"kind": a.kind, "loads": list(LOADS), "instructions": counts, "again": again, "cpu": cpu, "wrong": wrong}, open(a.out, "w"), indent=1)
sys.exit(LAST in wrong)
