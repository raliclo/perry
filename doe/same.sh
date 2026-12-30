#!/usr/bin/env bash
# same.sh PROG...: facts dump (without its times), object files and program output of every arm against the first.
# The linked program holds the name of the staging folder (process id), so the objects are compared, not the program.
# arms/0-control is a second copy of the base: it shows what differs between two runs of one compiler.
set -uo pipefail; bad=0; here=$PWD; first=$(ls arms | head -1)
export PERRY_NO_CACHE=1 PERRY_NO_AUTO_OPTIMIZE=1 PERRY_RUNTIME_DIR=${LIB:-$here/lib}
for p in "$@"; do for a in $(ls arms); do
  o=$here/same/$(basename $p .ts)/$a; rm -rf "$o"; mkdir -p "$o"; cd "$here/$(dirname $p)"; f=$(basename $p)
  PERRY_FACTS_ONLY=1 PERRY_FACTS_DUMP=$o/raw "$here/arms/$a/perry" compile --no-cache --no-auto-optimize -o "$o/x" $f > "$o/dump.log" 2>&1 || { echo "FAIL dump $p $a"; tail -3 "$o/dump.log"; bad=1; }
  sed -E -e 's/ (gen|solve|derive)_ms=[0-9.]+//g' -e '/^# pass_wall_ms /d' "$o/raw" > "$o/facts"; rm -f "$o/raw"
  shasum -a 256 < "$o/facts" > "$o/facts.sha"; wc -c < "$o/facts" > "$o/facts.size"; [ -s "$o/facts" ] || { echo "EMPTY facts $p $a"; bad=1; }; rm -f "$o/facts"
  rm -rf "$here/w"; mkdir -p "$here/w/t"; ( cd "$here/w"; TMPDIR=$here/w/t "$here/arms/$a/perry" compile --no-cache --no-auto-optimize --keep-intermediates -o "$here/w/prog" "$here/$p" > "$o/compile.log" 2>&1 ) || { echo "FAIL compile $p $a"; tail -3 "$o/compile.log"; bad=1; }
  ( cd "$here/w/t"; find . -type f -name '*.o' | while read -r x; do echo "$(shasum -a 256 < "$x") ${x##*/}"; done | sort -k3 ) > "$o/objects.sha"; [ -s "$o/objects.sha" ] || { echo "NO objects $p $a"; bad=1; }
  "$here/w/prog" > "$o/out.txt" 2>&1; echo "exit $?" >> "$o/out.txt"
  cd "$here"; for x in facts.sha facts.size objects.sha out.txt; do cmp -s "same/$(basename $p .ts)/$first/$x" "$o/$x" && echo "same $f $a $x $(wc -l < $o/$x)" || { echo "DIFFERENT $f $a $x"; diff "same/$(basename $p .ts)/$first/$x" "$o/$x" | head -6; bad=1; }; done
done; done; exit $bad
