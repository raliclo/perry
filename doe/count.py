#!/usr/bin/env python3
"""count.py OUT.json NODE_SERVER ARM=PROGRAM...: instructions (callgrind, without the
kernel) and system calls (strace) of one request, as the difference of two run
lengths. Every arm must answer as the first one does, and as Node does.

`split` sends each request in two parts, on a connection older than the interval
in which the server looks at its limits (100 ms here): a timer that went off for
each request would show there as more calls."""
import json, os, re, signal, socket, subprocess, sys, tempfile, time

out, node_server, arms = sys.argv[1], sys.argv[2], dict(a.split("=", 1) for a in sys.argv[3:])
PORT, tmp = 4700, tempfile.mkdtemp()
LOADS = {f"{n}-{c}": (f"/{n}", c, False) for n in ("hello", "big", "chunked", "same") for c in (1, 10)} | {"split-1": ("/hello", 1, True)}
WARM, N = 200, 2000


def server(cmd, split, tool=()):
    e = {**os.environ, "PORT": str(PORT), "PERRY_GC_IDLE_RECLAIM": "0"}
    if split: e["CHECK"] = "100"
    p = subprocess.Popen([*tool, *cmd], env=e, stdout=subprocess.DEVNULL, stderr=subprocess.PIPE, text=True)
    for _ in range(1200):
        try: socket.create_connection(("127.0.0.1", PORT)).close(); return p
        except OSError:
            if p.poll() is not None: sys.exit(f"::error::{cmd} ended: {p.stderr.read()[-800:]}")
            time.sleep(0.05)
    sys.exit(f"::error::{cmd} does not answer")


def stop(p):
    p.send_signal(signal.SIGTERM); return p.communicate(timeout=300)[1]


def answer(c):
    b = b""
    while True:
        d = c.recv(1 << 18)
        if not d: sys.exit("::error::the server closed a connection")
        b += d; h, end, rest = b.partition(b"\r\n\r\n")
        if not end: continue
        m = re.search(rb"(?i)content-length: *(\d+)", h)
        if (m and len(rest) >= int(m[1])) or (not m and rest.endswith(b"0\r\n\r\n")): return b


def requests(load, n):
    path, conns, split = LOADS[load]; cs, last = [], b""
    for _ in range(conns):
        c = socket.create_connection(("127.0.0.1", PORT), timeout=300); c.setsockopt(socket.IPPROTO_TCP, socket.TCP_NODELAY, 1); cs.append(c)
    if split: answer_after(cs[0], path); time.sleep(0.3)
    for _ in range(n // conns):
        for c in cs:
            if split: c.sendall(f"GET {path} HT".encode()); time.sleep(0.003); c.sendall(b"TP/1.1\r\nHost: a\r\n\r\n")
            else: c.sendall(f"GET {path} HTTP/1.1\r\nHost: a\r\n\r\n".encode())
        for c in cs: last = answer(c)
    for c in cs: c.close()
    return re.sub(rb"(?i)\r\ndate: [^\r]*", b"", last)


def answer_after(c, path): c.sendall(f"GET {path} HTTP/1.1\r\nHost: a\r\n\r\n".encode()); answer(c)


def instructions(cmd, load):
    got = []
    for n in (0, N):
        p = server(cmd, LOADS[load][2], ["valgrind", "--tool=callgrind", f"--callgrind-out-file={tmp}/cg"]); requests(load, WARM + n)
        got.append(int(re.search(r"Collected : (\d+)", stop(p))[1]))
    return (got[1] - got[0]) / N


def calls(cmd, load):
    got = []
    for n in (0, N):
        p = server(cmd, LOADS[load][2]); f = tmp + "/strace"
        s = subprocess.Popen(["sudo", "strace", "-f", "-c", "-o", f, "-p", str(p.pid)], stderr=subprocess.PIPE, text=True); s.stderr.readline(); time.sleep(0.5)
        requests(load, WARM + n); stop(p); s.wait(60)
        rows = [x.split() for x in open(f) if re.match(r"\s*\d", x) and not x.rstrip().endswith("total")]; got.append({x[-1]: int(x[3]) for x in rows}); subprocess.run(["sudo", "rm", f])
    return {k: round((v - got[0].get(k, 0)) / N, 3) for k, v in got[1].items() if v - got[0].get(k, 0) > N * 0.02}


def shape(b):
    h, _, body = b.partition(b"\r\n\r\n"); return sorted(h.lower().split(b"\r\n")), body


want, bad = {}, False
p = server(["node", node_server], False); want = {l: shape(requests(l, 20)) for l in LOADS}; stop(p)
for a, cmd in arms.items():
    p = server([cmd], False)
    for l in LOADS:
        got = shape(requests(l, 20))
        if got != want[l]: bad = True; print(f"::error::{a} {l} answers otherwise than Node: {got[0]} {len(got[1])} bytes, Node {want[l][0]} {len(want[l][1])} bytes")
    stop(p)
result = {a: {l: {"instructions": [], "calls": None} for l in LOADS} for a in arms}
for _ in range(3):
    for a, cmd in arms.items():
        for l in LOADS: result[a][l]["instructions"].append(instructions([cmd], l))
for a, cmd in arms.items():
    for l in LOADS: result[a][l]["calls"] = calls([cmd], l)
json.dump(result, open(out, "w"), indent=1)
first = next(iter(arms)); mid = lambda x: sorted(x)[len(x) // 2]
print("| load | arm | instructions | change | spread of 3 | system calls |\n|---|---|---|---|---|---|")
for l in LOADS:
    for a in arms:
        x, b = result[a][l]["instructions"], mid(result[first][l]["instructions"])
        print(f"| {l} | {a} | {mid(x):,.0f} | {100 * (mid(x) / b - 1):+.2f} % | {100 * (max(x) / min(x) - 1):.2f} % | {' '.join(f'{k} {v}' for k, v in sorted(result[a][l]['calls'].items()))} |")
sys.exit(bad)
