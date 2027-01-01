"""memory.py OUT LABEL: step 5. Memory of the process from outside, delays of its timer from inside."""
import ctypes, json, os, subprocess, sys, tempfile, threading, time
from pathlib import Path
from lib import P, ROOT, context
out, label = Path(sys.argv[1]), sys.argv[2]
out.mkdir(parents=True, exist_ok=True)
if P.WINDOWS:
    from ctypes import wintypes as w
    class C(ctypes.Structure):
        _fields_ = [("cb", w.DWORD), ("faults", w.DWORD)] + [(n, ctypes.c_size_t) for n in
                    ("peak_ws", "ws", "a", "b", "c", "d", "pagefile", "peak_pagefile", "private")]
    k = ctypes.WinDLL("kernel32"); f = k.K32GetProcessMemoryInfo; f.argtypes = [w.HANDLE, ctypes.POINTER(C), w.DWORD]
    def mem(p):
        c = C(); c.cb = ctypes.sizeof(C)
        if not f(int(p._handle), ctypes.byref(c), c.cb): raise OSError(ctypes.GetLastError())
        return c.ws / 2**20, c.private / 2**20
else:
    def mem(p):
        v = {l.split(":")[0]: int(l.split()[1]) for l in Path(f"/proc/{p.pid}/smaps_rollup").read_text().splitlines()[1:]}
        return v["Rss"] / 1024, (v["Private_Clean"] + v["Private_Dirty"]) / 1024
scratch = Path(tempfile.mkdtemp()); ctx = context(scratch, 1)
src = ROOT / "newgc-ci/memory.ts"; text = src.read_text()
prog, status, detail = P.compile_case(ctx, "memory", src, text, P.parse_headers(text), src, ["compile"], scratch)
if prog is None: sys.exit(f"memory.ts: {status} {detail}")
rows = []
def one(name, cmd, kind, n):
    p = subprocess.Popen([*cmd, kind], stdout=subprocess.PIPE, stderr=open(out / f"{label}-{name}-{kind}-{n}.err", "wb"), text=True, cwd=ROOT)
    marks, samples, t0 = [], [], time.monotonic()
    def read():
        for line in p.stdout: marks.append((round(time.monotonic() - t0, 2), line.split()))
    th = threading.Thread(target=read); th.start()
    while p.poll() is None and time.monotonic() - t0 < 300:
        try: samples.append((round(time.monotonic() - t0, 2), *(round(x) for x in mem(p))))
        except (OSError, KeyError): pass
        time.sleep(0.1)
    if p.poll() is None: p.kill()
    rc = p.wait(); th.join()
    at = lambda t: min(samples, key=lambda s: abs(s[0] - t))[1:] if samples else None
    m = {x[1][1]: x for x in marks if x[1][:1] == ["PHASE"]}
    row = {"label": label, "program": name, "kind": kind, "run": n, "rc": rc, "marks": marks, "samples": samples[::5]}
    if "end" in m:
        drop = m["held"][0]
        row["mem"] = {"before": at(m["start"][0]), "filled": at(drop), **{f"drop+{s}": at(drop + s) for s in (0.3, 1, 2, 5, 10, 20, 30)}}
        row["delays"] = {n_: x[1][2:] for n_, x in m.items()}
    rows.append(row)
    print(label, name, kind, n, "rc", rc, row.get("mem"), row.get("delays"), flush=True)
for n in range(3):
    for kind in ("buffers", "objects"):
        one("perry", prog, kind, n)
        if label == "new" and n == 0:
            one("node", ["node", "--max-old-space-size=8192", "--experimental-strip-types", str(src)], kind, n)
(out / f"memory-{label}.json").write_text(json.dumps(rows), encoding="utf-8")
