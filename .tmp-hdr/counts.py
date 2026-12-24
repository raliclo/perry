#!/usr/bin/env python3
"""counts.py DIR OUT.txt: instructions per request of DIR/{base,fixes}/PROGRAM on this machine, from callgrind.

The difference of two run lengths, so start-up is not in it; two repeats. Every
answer is compared with Node's first. Red when an answer differs, a count is
missing or a path takes 0.5 % more with the fixes.
"""
import http.client, os, re, signal, subprocess, sys, time, zlib

ART, OUT = os.path.abspath(sys.argv[1]), open(sys.argv[2], "w")
HERE, PORT, WARM, UNITS = os.path.dirname(os.path.abspath(__file__)), 4700, 100, 1000
PATHS = {"http": ("httpd", "/a/#"), "send": ("send", "/x/#"), "pipe": ("pipe", "/x/#"), "nextlike": ("nextlike", "/item/#")}
bad = False


def say(text):
    print(text, flush=True); print(text, file=OUT, flush=True)


def fail(text):
    global bad
    bad = True; say("::error::" + text)


def requests(path, n):
    c, crc = http.client.HTTPConnection("127.0.0.1", PORT, timeout=300), 0
    for i in range(n):
        c.request("GET", path.replace("#", str(i % 97)), headers={"accept": "text/html"})
        r = c.getresponse(); body = r.read()
        if r.status != 200: raise RuntimeError(f"status {r.status} at request {i}")
        head = [(k.lower(), v) for k, v in r.getheaders() if k.lower() not in ("date", "last-modified", "etag", "connection", "keep-alive", "content-length")]
        crc = zlib.crc32(repr(head).encode() + body, crc)
    c.close(); return crc


def session(cmd, kind, path, n):
    """Start cmd, send n requests, stop it: the CRC of the answers and what it wrote to stderr."""
    env = {**os.environ, "NODE_ENV": "production", "PORT": str(PORT), "MODE": kind, "FILE": f"{ART}/static.css", "PERRY_GC_IDLE_RECLAIM": "0"}
    p = subprocess.Popen(cmd, cwd=ART, env=env, stdout=subprocess.DEVNULL, stderr=subprocess.PIPE, text=True)
    end = time.time() + 300
    while True:
        try: requests(path, 1); break
        except OSError:
            if p.poll() is not None or time.time() > end:
                p.kill(); raise RuntimeError(f"{cmd[-1]} does not answer: {p.communicate()[1][-800:]}")
            time.sleep(0.2)
    try: crc = requests(path, n)
    finally: p.send_signal(signal.SIGTERM)
    try: return crc, p.communicate(timeout=300)[1]
    except subprocess.TimeoutExpired: p.kill(); return crc, p.communicate()[1]


def instructions(program, kind, path, n):
    text = session(["valgrind", "--tool=callgrind", "--callgrind-out-file=/dev/null", program], kind, path, n)[1]
    m = re.search(r"Collected : (\d+)", text)
    if not m: raise RuntimeError(f"no instruction count: {text[-800:]}")
    return int(m[1])


for kind, (name, path) in PATHS.items():
    source = {"http": f"{HERE}/httpd.ts", "nextlike": f"{HERE}/nextlike.cjs"}.get(kind, f"{ART}/base/{name}.cjs")
    try:
        want = session(["node", "--no-warnings", "--experimental-strip-types", source], kind, path, 100)[0]
        differ = [leg for leg in ("base", "fixes") if session([f"{ART}/{leg}/{name}"], kind, path, 100)[0] != want]
        if differ: fail(f"{kind} answers unlike Node: {' '.join(differ)}")
        for repeat in (1, 2):
            count = {}
            for leg in ("base", "fixes") if repeat == 1 else ("fixes", "base"):
                program = f"{ART}/{leg}/{name}"
                count[leg] = (instructions(program, kind, path, WARM + UNITS) - instructions(program, kind, path, WARM)) / UNITS
            change = 100 * (count["fixes"] / count["base"] - 1)
            say(f"COUNT {kind} repeat {repeat} base {count['base']:.0f} fixes {count['fixes']:.0f} change {change:+.2f} %")
            if change > 0.5: fail(f"{kind} takes more instructions")
    except (RuntimeError, OSError, http.client.HTTPException) as error:
        fail(f"{kind}: {error}")
sys.exit(bad)
