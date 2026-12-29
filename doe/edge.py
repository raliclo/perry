#!/usr/bin/env python3
"""edge.py PROGRAM edge.cjs: the raw answers and the time limits of every treatment, against Node's.

Bytes must be equal but for the Date value. A limit may fire late by up to 0.6 s
(the machine, and Node's checking interval of 100 ms), and never early.
"""
import itertools, os, platform, re, socket, subprocess, sys, time
from email.utils import parsedate_to_datetime

MAC = platform.system() == "Darwin"
FACTORS = ["coarsetime", "tailjoin"] + (["pollfast"] if MAC else [])
PORT, LATE = 4790, 0.6
FRAMES = ["GET /" + p for p in "plain sync endchunk endonly empty length trailer binary large corked micro tick immediate three nocontent pipe?t=hello pipe?t= order last".split()] + ["HEAD /head", "HEAD /plain"]


def conn(): return socket.create_connection(("127.0.0.1", PORT), timeout=20)


def plain(b):
    """Without the Date value, and the header lines of each head sorted: main orders Content-Length otherwise than Node."""
    b = re.sub(rb"Date: [^\r]*", b"Date: *", b)
    return re.sub(rb"(HTTP/1.1 [^\r]*\r\n)((?:[^\r\n]+\r\n)*)", lambda m: m[1] + b"".join(sorted(m[2].splitlines(True))), b)


def closed_after(s, t0):
    """Bytes until the server closes, and when that was."""
    out = b""
    while d := s.recv(65536): out += d
    return out, time.time() - t0


def ask(s, line, body=b"", extra=""):
    """One keep-alive answer, raw. Its end is known from the framing."""
    s.sendall(f"{line} HTTP/1.1\r\nHost: a\r\n{extra}\r\n".encode() + body); b = b""
    while True:
        b += s.recv(65536); h, _, rest = b.partition(b"\r\n\r\n")
        if not _: continue
        m = re.search(rb"(?i)content-length: (\d+)", h)
        if line.startswith("HEAD") or b" 204 " in h[:14] or (m and len(rest) >= int(m[1])): return b
        if not m and re.search(rb"0\r\n(?:[^\r\n]+\r\n)*\r\n$", rest) and rest.startswith((b"0\r\n",)) | (rest.count(b"\r\n") > 2): return b


def limits():
    """name: (seconds until the close, the least that is right, what came before it)."""
    out = {}
    def idle(name, least, path, before=()):
        s = conn()
        for p in before: ask(s, "GET " + p)
        ask(s, "GET " + path); t = time.time(); b, dt = closed_after(s, t); out[name] = (dt, least, b)
    idle("idle 0.4 s", 0.4, "/plain?keepAliveTimeout=300&keepAliveTimeoutBuffer=100")
    idle("idle raised by the second answer", 1.2, "/plain?keepAliveTimeout=1100&keepAliveTimeoutBuffer=100", ["/plain?keepAliveTimeout=300"])
    idle("idle lowered by the second answer", 0.4, "/plain?keepAliveTimeout=300", ["/plain?keepAliveTimeout=5000"])
    s = conn(); ask(s, "GET /plain?keepAliveTimeout=300"); time.sleep(0.2); b = ask(s, "GET /slow?ms=900"); t = time.time(); out["a slow answer outlives the idle limit"] = (closed_after(s, t)[1], 0.4, plain(b))
    s = conn(); ask(s, "GET /plain?keepAliveTimeout=600")
    for _ in range(4): time.sleep(0.4); ask(s, "GET /plain")
    t = time.time(); out["idle starts again with every answer"] = (closed_after(s, t)[1], 0.7, b"")
    s = conn(); ask(s, "GET /plain?keepAliveTimeout=800"); b = ask(s, "GET /block?ms=1200"); time.sleep(0.05)
    ask(conn(), "GET /plain?keepAliveTimeout=5000&headersTimeout=700&requestTimeout=1500")
    t = time.time(); s = conn(); s.sendall(b"GET /plain HTTP/1.1\r\nHost:"); b, dt = closed_after(s, t); out["headersTimeout"] = (dt, 0.7, b)
    t = time.time(); s = conn(); s.sendall(b"POST /post HTTP/1.1\r\nHost: a\r\nContent-Length: 9\r\n\r\nabc"); b, dt = closed_after(s, t); out["requestTimeout"] = (dt, 1.5, b)
    s = conn(); ask(s, "GET /plain"); time.sleep(0.5); t = time.time(); s.sendall(b"GET /pl"); b, dt = closed_after(s, t); out["headersTimeout on a used connection"] = (dt, 0.7, b)
    t = time.time(); s = conn(); s.sendall(b"GET /plain HTTP/1.1\r\nHost:"); time.sleep(0.2); ask(conn(), "GET /plain?headersTimeout=1200"); b, dt = closed_after(s, t); out["headersTimeout raised while it runs"] = (dt, 1.2, b)
    ask(conn(), "GET /plain?timeout=500"); t = time.time(); s = conn(); b, dt = closed_after(s, t); out["server.timeout"] = (dt, 0.5, b)
    s = conn(); ask(s, "GET /plain?keepAliveTimeout=300"); t = time.time(); out["idle beside server.timeout"] = (closed_after(s, t)[1], 0.4, b"")
    return out


def run(cmd, treatment):
    e = {**os.environ, "PORT": str(PORT)}; e.pop("PERRY_DOE", None)
    if treatment is not None: e["PERRY_DOE"] = treatment
    p = subprocess.Popen(cmd, env=e)
    for _ in range(200):
        try: conn().close(); break
        except OSError: time.sleep(0.05)
    try:
        # Longer than every frame takes, so that these connections stay open.
        frames, dates, s = {}, [], conn(); ask(s, "GET /plain?keepAliveTimeout=20000")
        for f in FRAMES:
            b = ask(s, f); dates.append((time.time(), b)); frames[f] = plain(b)
        s.sendall(b"GET /plain HTTP/1.1\r\nHost: a\r\n\r\nGET /endchunk HTTP/1.1\r\nHost: a\r\n\r\nGET /plain HTTP/1.1\r\nHost: a\r\nConnection: close\r\n\r\n")
        frames["pipelined"] = plain(closed_after(s, 0)[0]); s = conn(); bad = []
        for _ in range(25): dates.append((time.time(), ask(s, "GET /plain"))); time.sleep(0.1)
        for now, b in dates:
            at = parsedate_to_datetime(re.search(rb"Date: ([^\r]*)", b)[1].decode()).timestamp()
            if not -1.2 < at - now < 0.3: bad.append(f"Date is {at - now:.1f} s off")
        lim = limits()
        try: ask(conn(), "GET /quit")
        except OSError: pass
        p.wait(10); return frames, lim, bad
    finally: p.kill()


program = [os.path.abspath(sys.argv[1])]
want, want_lim, _ = run(["node", sys.argv[2]], None); failed = 0
print("Node: " + "; ".join(f"{k} {v[0]:.2f} s" for k, v in want_lim.items()))
base = None
for bits in itertools.product((0, 1), repeat=len(FACTORS)):
    t = ",".join(f for f, on in zip(FACTORS, bits) if on); frames, lim, bad = run(program, t); differs = [k for k in want if frames[k] != want[k]]
    if base is None: base = set(differs)
    # What main itself does not do as Node is not the factor's doing: shown, and not counted.
    bad += [f"{k}: {frames[k][-90:]!r}, Node {want[k][-90:]!r}" for k in differs if k not in base]
    for k, (dt, least, b) in lim.items():
        if dt < least - 0.02 or dt > least + LATE: bad.append(f"{k} closed after {dt:.2f} s, least {least}")
        if plain(b) != plain(want_lim[k][2]): bad.append(f"{k}: {b[:80]!r}, Node {want_lim[k][2][:80]!r}")
    print(f"{t or '(none)'}: {len(frames)} answers, {len(lim)} limits, " + (f"{len(bad)} WRONG" if bad else "all right") + (f"; differs from Node without a switch: {sorted(base)}" if not t and base else ""))
    for x in bad: print("  ::error::" + x)
    print("  " + "; ".join(f"{k} {v[0]:.2f}" for k, v in lim.items())); failed |= bool(bad)
sys.exit(failed)
