#!/usr/bin/env python3
"""run.py OUT SEED ROUNDS: factors N R D (compile) x F C (run), half fraction C = NRDF, 16 treatments; $PERRY = compiler.
Every round runs all treatments and Node in random order. Writes compile.jsonl and rounds.jsonl."""
import csv, itertools, json, os, random, re, shutil, subprocess, sys, time
HERE = os.path.dirname(os.path.abspath(__file__)); OUT = os.path.abspath(sys.argv[1]); SEED = int(sys.argv[2]); ROUNDS = int(sys.argv[3])
os.makedirs(OUT, exist_ok=True); PERRY = os.environ["PERRY"]; MAC = sys.platform == "darwin"
SCALE = float(os.environ.get("SCALE", "1"))
CASES = [("classes", "lp", 4e6), ("classes", "ip", 4e6), ("classes", "ld", 4e6), ("classes", "id", 4e6), ("classes", "i4", 1.5e6), ("classes", "i8", 6e5),
         ("keys", "forin", 40), ("keys", "keys", 80), ("uuid", "read_only", 4e5), ("uuid", "uuid_v4", 3e5), ("override", "read_other", 3e5), ("dynamic", "all", 1), ("light", "all", 5000), ("never", "all", 6000)]
rng = random.Random(SEED)
def emit(name, rec):
    with open(f"{OUT}/{name}", "a") as f: f.write(json.dumps(rec) + "\n")
T = []
for bits in itertools.product((0, 1), repeat=4):
    n, r, d, f = bits; c = (n + r + d + f) % 2  # C = +NRDF in -1/+1 coding: C is on when an even number are on
    T.append("".join(x for x, on in zip("NRDF", bits) if on) + ("C" if c == 0 else ""))
T.append("")  # the plain base beside the 16, not used for the effects
comp = lambda t: "".join(x for x in t if x in "NRD") or "0"
jobs = [(s, c, k) for s in sorted({s for s, _, _ in CASES}) for c in sorted({comp(t) for t in T}) for k in range(int(os.environ.get("COMPILES", "3")))]; rng.shuffle(jobs)
for s, c, k in jobs:
    os.makedirs(f"{HERE}/bin-{c}", exist_ok=True); o = f"{HERE}/bin-{c}/{s}"; t = time.perf_counter()
    p = subprocess.run([PERRY, "compile", s + ".ts", "-o", o], cwd=HERE, capture_output=True, text=True, env=dict(os.environ, PERRY_DOE=c, PERRY_NO_CACHE="1", PERRY_NO_AUTO_OPTIMIZE="1"))
    if p.returncode: sys.exit(f"COMPILE {s} {c}\n{(p.stdout + p.stderr)[-3000:]}")
    emit("compile.jsonl", {"src": s, "comp": c, "rep": k, "secs": time.perf_counter() - t, "size": os.path.getsize(o)})
PERF = shutil.which("perf"); PMU = MAC or bool(PERF) and subprocess.run([PERF, "stat", "-e", "instructions:u", "true"], capture_output=True).returncode == 0
VG = None if PMU else shutil.which("valgrind")
print("PMU", PMU, "valgrind", VG, "treatments", T, flush=True)
def run(t, s, v, n, count=False):
    cmd = (["node", s + ".ts"] if t == "node" else [f"{HERE}/bin-{comp(t)}/{s}"]) + [v, str(n)]; st = OUT + "/.stat"
    if MAC: full = ["/usr/bin/time", "-l", "-o", st] + cmd
    elif count: full = [VG, "--tool=callgrind", "--callgrind-out-file=/dev/null", "--log-file=" + st] + cmd
    else: full = ["/usr/bin/time", "-o", st + "t", "-f", "%M"] + ([PERF, "stat", "-x", ",", "-e", "instructions:u,cycles:u", "-o", st] if PMU else []) + cmd
    p = subprocess.run(full, cwd=HERE, capture_output=True, text=True, timeout=900, env=dict(os.environ, PERRY_DOE=t if t != "node" else "", PERRY_GC_IDLE="", NODE_NO_WARNINGS="1"))
    out = p.stdout; ms = re.search(r"ms=([\d.]+)", out); r = {"t": t, "src": s, "case": v, "n": n, "rc": p.returncode, "ms": ms and float(ms[1])}
    r["check"] = re.sub(r'"phases":\{[^}]*\}|ms=[\d.]+', "", out).strip(); txt = open(st).read() if os.path.exists(st) else ""
    if MAC:
        for k, q in (("instr", "instructions retired"), ("peak", "peak memory footprint"), ("rss", "maximum resident")):
            m = re.search(r"(\d+)\s+" + q, txt); r[k] = m and int(m[1])
    elif count:
        m = re.search(r"Collected : (\d+)", txt); r["instr"] = m and int(m[1]); r["ms"] = None
    else:
        r["rss"] = int(open(st + "t").read().split()[-1]) * 1024
        if PMU:
            for row in csv.reader(txt.splitlines()):
                if len(row) > 2 and row[0].isdigit(): r["instr" if row[2].startswith("instr") else "cycles"] = int(row[0])
    if r["rc"]: r["err"] = p.stderr[-800:]
    return r
for k in range(ROUNDS):
    todo = [(t, s, v, max(1, int(n * SCALE))) for t in ["node", *T] for s, v, n in CASES]; rng.shuffle(todo)
    for a in todo: r = run(*a); r["round"] = k; emit("rounds.jsonl", r)
    print("round", k, time.strftime("%T"), flush=True)
if VG:
    for t in T:
        for s, v, n in CASES:
            for q in ({1} if n == 1 else {max(1, int(n / 40)), max(2, int(n / 20))}): emit("count.jsonl", run(t, s, v, q, True))
bad = 0; want = {}
rows = [json.loads(l) for l in open(OUT + "/rounds.jsonl")]
for r in rows:
    if r["t"] == "node": want[r["src"], r["case"]] = r["check"]
for r in rows:
    if r["rc"] or r["check"] != want[r["src"], r["case"]]: bad += 1; print("WRONG", r, "want", want[r["src"], r["case"]], flush=True)
print("wrong", bad, "of", len(rows)); sys.exit(bool(bad))
