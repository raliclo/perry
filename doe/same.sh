#!/usr/bin/env bash
# same.sh PROG...: facts dump, object files and program output of every arm against the first
set -uo pipefail; bad=0; here=$PWD; first=$(ls arms | head -1)
export PERRY_NO_CACHE=1 PERRY_NO_AUTO_OPTIMIZE=1 PERRY_RUNTIME_DIR=$here/lib
for p in "$@"; do for a in $(ls arms); do
  o=$here/same/$(basename $p .ts)/$a; rm -rf "$o"; mkdir -p "$o"; cd "$here/$(dirname $p)"; f=$(basename $p)
  PERRY_FACTS_ONLY=1 PERRY_FACTS_DUMP=$o/facts "$here/arms/$a/perry" compile --no-cache --no-auto-optimize -o "$o/x" $f > "$o/dump.log" 2>&1 || { echo "FAIL dump $p $a"; tail -3 "$o/dump.log"; bad=1; }
  sed -E -e 's/ (gen|solve|derive)_ms=[0-9.]+//g' -e '/^# pass_wall_ms /d' "$o/facts" | shasum -a 256 > "$o/facts.sha"; wc -c < "$o/facts" > "$o/facts.size"; rm -f "$o/facts"
  mkdir -p "$here/w"; rm -rf "$here/w/"*; ( cd "$here/w"; "$here/arms/$a/perry" compile --no-cache --no-auto-optimize --keep-intermediates -o "$here/w/prog" "$here/$p" > "$o/compile.log" 2>&1 ) || { echo "FAIL compile $p $a"; tail -3 "$o/compile.log"; bad=1; }
  ( cd "$here/w"; find . -type f \( -name '*.o' -o -name prog \) | sort | xargs shasum -a 256 ) > "$o/objects.sha"
  "$here/w/prog" > "$o/out.txt" 2>&1; echo "exit $?" >> "$o/out.txt"
  cd "$here"; for x in facts.sha facts.size objects.sha out.txt; do cmp -s "same/$(basename $p .ts)/$first/$x" "$o/$x" && echo "same $f $a $x $(wc -l < $o/$x)" || { echo "DIFFERENT $f $a $x"; bad=1; }; done
done; done; exit $bad
