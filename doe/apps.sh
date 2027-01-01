#!/usr/bin/env bash
# apps.sh OUT PERRY_DIR: the programs of the experiment, compiled into OUT.
set -euo pipefail
here=$(cd "$(dirname "$0")" && pwd); root=$(dirname "$here"); mkdir -p "$1/a" "$1/programs"; out=$(cd "$1" && pwd); perry=$2/perry
export PERRY_RUNTIME_DIR=$2 PERRY_NO_AUTO_OPTIMIZE=1 PERRY_NO_CACHE=1 PERRY_KEEP_SYMBOLS=1
cp -R "$here"/kit/. "$out/a"; cd "$out/a"; npm ci --ignore-scripts --no-audit --no-fund
for p in server react pg pgwire; do
  "$perry" compile --facts off $p.cjs -o $p --define 'process.env.NODE_ENV="production"' > $p.log 2>&1 || { tail -30 $p.log; exit 1; }
done
cd "$root"; "$perry" compile --facts off doe/idle-server.ts -o "$out/idle-server" > /dev/null
for p in kept rows; do cp doe/$p.ts "$out"; "$perry" compile --facts off doe/$p.ts -o "$out/$p" > /dev/null; done
for f in benchmarks/gates/gc_ratchet/probes/*.ts benchmarks/gc/*.ts benchmarks/json/*.ts benchmarks/apps/*.ts benchmarks/arrays/{grow,map-string-keys,sort-objects,splice}.ts benchmarks/classes/{create,object-spread}.ts benchmarks/strings/{concat,split-join,template}.ts; do
  n=$(basename "$(dirname "$f")")-$(basename "$f" .ts); [ "${n#probes-}" = "$n" ] || n=${n#probes-}
  cp "$f" "$out/programs/$n.ts"; "$perry" compile --facts off "$f" -o "$out/programs/$n" > "$out/programs/$n.log" 2>&1 || { echo "::warning::$n does not compile"; tail -5 "$out/programs/$n.log"; }
done
ls "$out/programs" | grep -v '\.' | wc -l
