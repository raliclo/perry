#!/bin/bash
# gcstress.sh PERRY OUTDIR FILE...: each case with a collection at every allocation, against Node
P=$1; O=$2; shift 2; export PERRY_GC_INSTRUMENTS=1; pass=0; : > "$O/fail.txt"; : > "$O/gcstress.log"
for f in "$@"; do node "$f" > want.txt 2>/dev/null
  for x in on off; do o=; [ $x = off ] && o="--facts off"
    if ! "$P" compile $o "$f" -o case.bin > build.txt 2>&1; then echo "gc $x $f build" >> "$O/fail.txt"; cat build.txt >> "$O/gcstress.log"; continue; fi
    PERRY_GC_SCHEDULE_ALLOC_KB=0 PERRY_GC_SCHEDULE_SEED=1 PERRY_GC_SCHEDULE_RATE=1 timeout 900 ./case.bin > got.txt 2> err.txt; r=$?
    echo "== $x $f exit $r $(grep -a 'gc-schedule. done' err.txt)" | tee -a "$O/gcstress.log"
    if [ $r = 0 ] && grep -qa 'gc-schedule. done' err.txt && diff want.txt got.txt >> "$O/gcstress.log"; then pass=$((pass+1)); else echo "gc $x $f exit $r" >> "$O/fail.txt"; tail -5 err.txt >> "$O/gcstress.log"; fi
  done; done
echo $pass > "$O/pass.txt"; echo "$pass pass"; cat "$O/fail.txt"; [ $pass -gt 0 ]
