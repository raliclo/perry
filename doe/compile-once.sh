#!/usr/bin/env bash
# compile-once.sh NAME KIT_DIR PROGRAM_DIR ENTRY OUT_DIR: one compile on macOS, one module at a time; the log keeps the time of each LLVM step.
set -uo pipefail
n=$1; kit=$(cd "$2" && pwd); out=$(cd "$5" && pwd); cd "$3"
export PERRY_RUNTIME_DIR=$kit PERRY_NO_AUTO_OPTIMIZE=1 PERRY_NO_CACHE=1 PERRY_MODULE_JOBS=1 PERRY_CODEGEN_UNIT_JOBS=1 PERRY_CODEGEN_UNIT_TIMINGS=1
/usr/bin/time -l "$kit/perry" compile -v --facts off --no-auto-optimize "$4" -o "$out/$n.bin" --define 'process.env.NODE_ENV="production"' \
  --define process.env.NEXT_RUNTIME=undefined --define process.env.__NEXT_EXPERIMENTAL_REACT=undefined --define process.env.TURBOPACK=undefined > "$out/$n.log" 2>&1
rc=$?
echo "$n rc=$rc size=$(stat -f %z "$out/$n.bin" 2>/dev/null) $(awk '/ real .* user /{print "real",$1,"user",$3} /instructions retired/{printf "Ginstr %.1f\n",$1/1e9} /maximum resident/{printf "MiB %.0f\n",$1/1048576}' "$out/$n.log" | tr '\n' ' ')" | tee -a "$out/summary.txt"
rm -f "$out/$n.bin"; exit $rc
