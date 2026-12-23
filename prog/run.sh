#!/bin/bash
# run.sh PERRY [NEWPERRY] : GC compaction under a memory limit. Arms: old = PERRY, off = PERRY with
# PERRY_GC_IDLE_COMPACT=0, new = NEWPERRY when given. Results in out/.
set -u; cd "$(dirname "$0")"; here=$PWD; mkdir -p out bin
export PERRY_NO_CACHE=1 PERRY_PROGRAM_FACTS=0
uname -r; systemctl --version | head -1; free -m; swapon --show; stat -fc %T /sys/fs/cgroup
arms="old off"; [ -n "${2:-}" ] && arms="$arms new"
for f in sock sock2 small; do "$1" compile $f.ts -o bin/$f.old > out/$f.old.build 2>&1 || { tail -5 out/$f.old.build; exit 2; }
  cp bin/$f.old bin/$f.off; [ -z "${2:-}" ] || "$2" compile $f.ts -o bin/$f.new > out/$f.new.build 2>&1 || exit 2; done
envof() { [ "$1" = off ] && echo "-E PERRY_GC_IDLE_COMPACT=0"; }
verdict() { grep -hoE 'RefCell already borrowed|load done.*|survived' "$1" | tr '\n' ';'; }
start() { # unit limit arm program [systemd-run options]
  local u=$1 l=$2 a=$3 f=$4; shift 4; : > "$here/out/$u.log"
  sudo systemd-run -q --unit="$u" --uid="$(id -u)" -p MemoryHigh="$l" -p WorkingDirectory="$here" \
    -p StandardOutput=append:"$here/out/$u.log" -p StandardError=append:"$here/out/$u.log" $(envof "$a") "$@" "$here/bin/$f.$a"; }
cgv() { cat "/sys/fs/cgroup/system.slice/$1.service/$2" 2>/dev/null || echo -; }

echo "== 1. fault programs"
one() { local f=$1 l=$2 a=$3 i=$4 u=gc-$1-$2-$3-$4 r; start "$u" "$l" "$a" "$f" --wait --collect -E RUN_MS=150000 -p RuntimeMaxSec=290 ; r=$?
  echo "$f limit=$l $a run $i exit $r | $(verdict "out/$u.log")"; }
for spec in "sock infinity" "sock 40M" "sock2 infinity" "sock2 200M"; do set -- $spec
  for i in 1 2 3; do for a in $arms; do one $1 $2 $a $i & done; wait; done; done

echo "== 2. load without a pause, server frozen 3.5 s of every 5 s, no limit, 60 s"
port=19100
frz() { local a=$1 z=$2 p=$3 u=gc-freeze-$1-$2; start "$u" infinity "$a" sock -E PORT="$p"; sleep 2
  node conns.mjs "$p" 62 4 > "out/$u.load" 2>&1 & local l=$!
  for k in $(seq 12); do sleep 1.5; [ "$z" = 1 ] && sudo systemctl kill -s STOP "$u" 2>/dev/null; sleep 3.5; [ "$z" = 1 ] && sudo systemctl kill -s CONT "$u" 2>/dev/null; done; wait $l
  echo "$a frozen=$z $(systemctl is-active "$u") | $(verdict "out/$u.log") | $(cat "out/$u.load")"; sudo systemctl stop "$u" 2>/dev/null; sudo systemctl reset-failed "$u" 2>/dev/null; }
for a in $arms; do for z in 0 1; do port=$((port+1)); frz $a $z $port; done; done

echo "== 3. steady load under MemoryHigh=40M, 60 s"
lim() { local a=$1 p=$2 u=gc-limit-$1; start "$u" 40M "$a" sock -E PORT="$p"; sleep 2; node conns.mjs "$p" 62 4 > "out/$u.load" 2>&1
  echo "$a $(systemctl is-active "$u") | $(verdict "out/$u.log") | $(cat "out/$u.load") | current $(cgv "$u" memory.current) swap $(cgv "$u" memory.swap.current) throttled $(cgv "$u" memory.events | awk '$1=="high"{print $2}')"
  sudo systemctl stop "$u" 2>/dev/null; sudo systemctl reset-failed "$u" 2>/dev/null; }
for a in $arms; do port=$((port+1)); lim $a $port; done

echo "== 4. small server, 20,000 requests under MemoryHigh=40M"
long() { local a=$1 p=$2 u=gc-long-$1; start "$u" 40M "$a" small -E PORT="$p"; sleep 2
  ( while systemctl is-active -q "$u"; do echo "$(date +%T) current $(cgv "$u" memory.current) swap $(cgv "$u" memory.swap.current) peak $(cgv "$u" memory.peak)"; sleep 10; done ) > "out/$u.mem" & local w=$!
  for k in 1 2 3 4; do timeout 600 node load.mjs "$p" 5000 8; sleep 40; done > "out/$u.load" 2>&1
  echo "$a $(systemctl is-active "$u") | $(tr '\n' ';' < "out/$u.load") | $(verdict "out/$u.log")"; echo "memory every 10 s ($a):"; cat "out/$u.mem"
  sudo systemctl stop "$u" 2>/dev/null; wait $w; }
for a in $arms; do port=$((port+1)); long $a $port; done
exit 0
