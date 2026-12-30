#!/usr/bin/env python3
"""edge.py PROGRAM SOURCE ...: PROGRAM with every treatment must print what Node prints for SOURCE."""
import itertools, os, subprocess, sys

FACTORS = ["primsym", "primmeth", "fnchain"]
bad = 0
for program, source in zip(sys.argv[1::2], sys.argv[2::2]):
    run = lambda cmd, t="": subprocess.run(cmd, env={**os.environ, "PERRY_DOE": t}, capture_output=True, text=True, timeout=300)
    want = run(["node", source])
    if want.returncode or len(want.stdout.splitlines()) < 30: sys.exit(f"::error::Node does not run {source}")
    for bits in itertools.product((0, 1), repeat=len(FACTORS)):
        t = ",".join(f for f, on in zip(FACTORS, bits) if on)
        got = run([os.path.abspath(program)], t)
        if (got.stdout, got.returncode) == (want.stdout, 0): continue
        bad += 1; print(f"::error::{program} with {t or 'no switch'} differs, exit {got.returncode}")
        for w, g in itertools.zip_longest(want.stdout.splitlines(), got.stdout.splitlines(), fillvalue=""):
            if w != g: print(f"  Node  {w[:300]}\n  Perry {g[:300]}")
    print(f"{program}: {len(want.stdout.splitlines())} lines, {2 ** len(FACTORS)} treatments")
sys.exit(bool(bad))
