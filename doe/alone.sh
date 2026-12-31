#!/usr/bin/env bash
# Each program of its own, both compilers against Node; then the copied literal's loop, timed.
for f in doe/alone/*.ts; do n=$(basename $f .ts); node $f > w.txt 2>&1
  for s in base new; do
    PERRY_RUNTIME_DIR=$PWD/p-$s p-$s/perry compile --no-cache $f -o x-$s-$n > c.txt 2>&1 || { echo "$n $s COMPILE FAILS"; tail -5 c.txt; continue; }
    if ./x-$s-$n > g.txt 2>&1 && cmp -s g.txt w.txt; then echo "$n $s ok"; else echo "$n $s DIFFERS: $(tail -1 g.txt | cut -c1-120)"; fi
  done; done
for i in 1 2 3 4 5 6 7 8 9 10; do for s in base new; do /usr/bin/time -f "copied $s %U" ./x-$s-copied > /dev/null; done; done
