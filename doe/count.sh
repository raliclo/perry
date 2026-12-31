#!/usr/bin/env bash
# count.sh PERRY: instructions (valgrind) to compile, and to run the loops, for every arm.
set -uo pipefail
S="PERRY_OUTLINE_ENTRY=1 PERRY_OUTLINE_ENTRY_CHUNK_STMTS=20"; mkdir -p cnt
count() { valgrind --tool=cachegrind --cache-sim=no --trace-children=yes --cachegrind-out-file=/dev/null "$@" 2>&1 >/dev/null | awk '/I +refs/ { gsub(",", "", $NF); n += $NF } END { print n }'; }
arm() {
  local a=$1; shift; local line="$a"
  for p in doe/src/one.ts doe/src/issue.ts doe/loops.ts; do
    line+=" $(basename $p .ts)=$(env "$@" bash -c "$(declare -f count); count $PERRY compile --facts off --no-cache $p -o cnt/$a-$(basename $p .ts)")"
  done
  for n in number array bytes object property text map callback one-callback caught; do line+=" $n=$(count cnt/$a-loops 1 $n)"; done
  echo "$line"
}
PERRY=$1; export PERRY
arm a0 X=1 & arm a0b X=1 & arm m1 PERRY_RUNONCE=1 & arm m3 PERRY_RUNONCE=3 & wait
arm m7 PERRY_RUNONCE=7 & arm m15 PERRY_RUNONCE=15 & arm s0 $S & arm s15 $S PERRY_RUNONCE=15 & wait
