#!/usr/bin/env python3
"""counts.py ART LEG OUT.json: instructions per request of ART/{base,LEG} on this machine, from callgrind.

The difference of two run lengths, so start-up is not in it; two repeats, the
collector of idle time off because it starts by the clock. Every answer is
compared with Node's first. The collector's own functions are counted apart:
one collection more or less is 0.7 % of a rendered page. A compiled program
knows the folder it was built in (Next's server.js changes to it), so each leg
runs from that folder, $RUNNER_TEMP/apps, a link to its files. Red when an answer
differs, a count is missing, or a path takes more than 0.2 % more in the mean
of both repeats, with the collector and without it.
"""
import http.client, json, os, re, signal, subprocess, sys, time, zlib

ART, LEG, OUT, PORT = os.path.abspath(sys.argv[1]), sys.argv[2], sys.argv[3], 4700
# path, warm-up, counted requests
PROGRAMS = {
    "http": {"http": ("/a/#", 100, 4000)},
    "pipe": {"pipe": ("/x/#", 100, 4000)},
    "send": {"send": ("/x/#", 100, 2000)},
    "next": {"page": ("/item/#", 20, 60), "api": ("/api/echo?q=#", 30, 400), "static": ("/", 30, 400), "en": ("/en", 30, 200), "zh": ("/zh", 30, 200), "file": ("/robots.txt", 30, 3000)},
}
COLLECTOR = re.compile(r"perry_runtime::gc::|13perry_runtime2gc")
APPS = os.path.join(os.environ["RUNNER_TEMP"], "apps")
bad, result = False, {"leg": LEG, "paths": {}}


def fail(text):
    global bad
    bad = True; print("::error::" + text, flush=True)


def requests(path, n):
    c, crc = http.client.HTTPConnection("127.0.0.1", PORT, timeout=300), 0
    for i in range(n):
        c.request("GET", path.replace("#", str(i % 97)), headers={"accept": "text/html"})
        r = c.getresponse(); body = r.read()
        if r.status != 200: raise RuntimeError(f"status {r.status} at request {i} of {path}")
        head = sorted((k.lower(), v) for k, v in r.getheaders() if k.lower() not in ("date", "x-request-id"))
        # React gives every request its own random key.
        crc = zlib.crc32(repr(head).encode() + re.sub(rb'"[A-Za-z0-9_-]{21,22}"', b'"KEY"', body), crc)
    c.close(); return crc


def session(cmd, kind, folder, loads):
    """Start cmd, send the loads, stop it: a CRC for each load and what it wrote to stderr."""
    env = {**os.environ, "NODE_ENV": "production", "HOSTNAME": "127.0.0.1", "PORT": str(PORT), "MODE": kind, "FILE": f"{ART}/static.css", "PERRY_GC_IDLE_RECLAIM": "0"}
    p = subprocess.Popen(cmd, cwd=folder, env=env, stdout=subprocess.DEVNULL, stderr=subprocess.PIPE, text=True)
    end = time.time() + 900
    while True:
        try: requests(loads[0][0].replace("#", "0"), 1); break
        except OSError:
            if p.poll() is not None or time.time() > end:
                p.kill(); raise RuntimeError(f"{cmd[-1]} does not answer: {p.communicate()[1][-800:]}")
            time.sleep(0.2)
    try: crcs = [requests(path, n) for path, n in loads]
    finally: p.send_signal(signal.SIGTERM)
    try: return crcs, p.communicate(timeout=300)[1]
    except subprocess.TimeoutExpired: p.kill(); return crcs, p.communicate()[1]


def instructions(program, kind, more):
    out = os.path.join(ART, "callgrind.out")
    loads = [(path, warm + (n if load == more else 0)) for load, (path, warm, n) in PROGRAMS[kind].items()]
    text = session(["valgrind", "--tool=callgrind", f"--callgrind-out-file={out}", program], kind, os.path.dirname(program), loads)[1]
    m = re.search(r"Collected : (\d+)", text)
    if not m: raise RuntimeError(f"no instruction count: {text[-800:]}")
    table = subprocess.run(["callgrind_annotate", "--threshold=100", "--auto=no", out], capture_output=True, text=True, check=True).stdout
    os.remove(out)
    rows = [(int(n.replace(",", "")), f) for n, f in re.findall(r"^\s*([\d,]+) \([^)]*\)\s+(\S.*)$", table, re.M) if "PROGRAM TOTALS" not in f]
    if len(rows) < 1000: raise RuntimeError(f"the program has no function names: {len(rows)} rows")
    return int(m[1]), sum(n for n, f in rows if COLLECTOR.search(f))


def program(leg, kind):
    if os.path.islink(APPS): os.unlink(APPS)
    os.symlink(f"{ART}/{leg}", APPS)
    return f"{APPS}/next/server-perry" if kind == "next" else f"{APPS}/small/{kind}"


for kind, loads in PROGRAMS.items():
    legs = ("base", LEG)
    try:
        script = f"{ART}/base/next/server.js" if kind == "next" else f"{ART}/base/small/{kind}.{'ts' if kind == 'http' else 'cjs'}"
        short = [(path, 100) for path, _, _ in loads.values()]
        want = session(["node", "--no-warnings", "--experimental-strip-types", script], kind, os.path.dirname(script), short)[0]
        for leg in legs:
            got = session([program(leg, kind)], kind, os.path.dirname(program(leg, kind)), short)[0]
            for load, a, b in zip(loads, want, got):
                if a != b: fail(f"{kind}/{load} answers unlike Node: {leg}")
        per = {load: {leg: [] for leg in legs} for load in loads}
        for repeat in (0, 1):
            for leg in legs if repeat == 0 else reversed(legs):
                start = instructions(program(leg, kind), kind, None)
                for load, (_, _, n) in loads.items():
                    end = instructions(program(leg, kind), kind, load)
                    per[load][leg].append([(x - y) / n for x, y in zip(end, start)])
        for load, c in per.items():
            total = lambda leg: sum(x[0] for x in c[leg]) / 2
            own = lambda leg: sum(x[0] - x[1] for x in c[leg]) / 2
            change, without = (100 * (f(LEG) / f("base") - 1) for f in (total, own))
            spread = max(100 * abs(c[leg][0][0] / c[leg][1][0] - 1) for leg in legs)
            result["paths"][load] = {"counts": c, "change": change, "without_collector": without, "spread": spread}
            print(f"COUNT {load} base {total('base'):.0f} {LEG} {total(LEG):.0f} change {change:+.2f} % without the collector {without:+.2f} % repeats differ by {spread:.2f} %", flush=True)
            if change > 0.2 and without > 0.2: fail(f"{load} takes more instructions")
    except (RuntimeError, OSError, http.client.HTTPException, subprocess.CalledProcessError) as error:
        fail(f"{kind}: {error}")
if len(result["paths"]) != 9: fail("a path has no count")
json.dump(result, open(OUT, "w"), indent=1)
sys.exit(bad)
