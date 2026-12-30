#!/usr/bin/env python3
"""n3-trace.py FILE: the churn test prints its RSS at every checkpoint and goes on past its
limit, so that one run shows the whole curve. Same edit for every arm."""
import sys
p = sys.argv[1]; s = open(p).read()
a = "                        peak = peak.max(rss_kib());\n"
b = "peak.saturating_sub(floor) < 4096,"
assert s.count(a) == 1 and s.count(b) == 1
s = s.replace(a, a + '                        eprintln!("N3T {concurrency} {done} {}", rss_kib() as i64 - floor as i64);\n')
open(p, "w").write(s.replace(b, "peak.saturating_sub(floor) < 1_000_000,"))
