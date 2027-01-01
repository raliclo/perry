#!/usr/bin/env bash
# graph.sh ROW: Callgrind with callers and instruction addresses, only over the counted part, for one row of measure.py.
set -euo pipefail
row=$1; out=$PWD/graph; mkdir -p "$out"; home=$PWD/apps/${ARM:-a}; port=4700
export NODE_ENV=production HOSTNAME=127.0.0.1 PORT=$port TZ=UTC WIRE=$home/wire PERRY_GC_IDLE_RECLAIM=0
vg=(valgrind --tool=callgrind --instr-atstart=no --dump-instr=yes --compress-strings=yes --compress-pos=yes "--callgrind-out-file=$out/$row.cg")
case $row in
  react)
    PAUSE=20 HOLD=60 "${vg[@]}" "$home/react" page 200 30 > "$out/$row.txt" 2> "$out/$row.err" & pid=$!
    until grep -q '^start' "$out/$row.txt"; do sleep 0.5; done; sleep 2; callgrind_control -i on $pid
    until grep -q '^stop' "$out/$row.txt"; do sleep 0.5; done; n=200 ;;
  next-page|next-api)
    cd "$home/next"; "${vg[@]}" ./server-perry > "$out/$row.txt" 2> "$out/$row.err" & pid=$!
    [ $row = next-page ] && { path=/item/; n=100; } || { path='/api/echo?q='; n=300; }
    until curl -fsS -m 900 -o /dev/null "http://127.0.0.1:$port${path}0"; do kill -0 $pid; sleep 2; done
    for i in $(seq 0 96); do echo "http://127.0.0.1:$port$path$i"; done > /tmp/uris
    h2load --h1 -n 30 -c 1 -t 1 -H 'accept: text/html' -i /tmp/uris | tail -8
    callgrind_control -i on $pid
    h2load --h1 -n $n -c 1 -t 1 -H 'accept: text/html' -i /tmp/uris | tail -8 ;;
esac
callgrind_control -i off $pid; callgrind_control -d counted $pid; echo "$n" > "$out/$row.n"; ls -la "$out"; kill $pid; wait $pid || true
