#!/usr/bin/env python3
"""stamp.py OUT: copies the lines of standard input to OUT, each with the time it arrived (seconds since 1970)."""
import sys, time
with open(sys.argv[1], "w") as out:
    for line in sys.stdin.buffer: out.write(f"{time.time():.6f} {line.decode(errors='replace')}"); out.flush()
