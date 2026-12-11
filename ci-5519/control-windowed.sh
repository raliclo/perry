#!/bin/bash
# usage: control-windowed.sh HOSTBIN OUTDIR  -> the engine's own X11 window
# under Xvfb, screenshot, magenta-box check (no GTK bands).
set -u
HOSTBIN=$1; OUT=$2/x11-windowed-control; HERE=$(cd "$(dirname "$0")" && pwd)
rm -rf "$OUT"; mkdir -p "$OUT"
Xvfb -displayfd 3 -screen 0 1280x1024x24 -nolisten tcp 3>"$OUT/display" & XP=$!
for _ in $(seq 50); do [ -s "$OUT/display" ] && break; sleep 0.1; done
export DISPLAY=:$(cat "$OUT/display")
"$HOSTBIN" > "$OUT/host.log" 2> "$OUT/host.err" & H=$!
for _ in $(seq 900); do ugrep -q READY "$OUT/host.log" && break; kill -0 $H 2>/dev/null || break; sleep 0.1; done
sleep 0.5
xwd -root -silent | convert xwd:- "ppm:$OUT/1.ppm"; convert "$OUT/1.ppm" "$OUT/1.png"
python3 "$HERE/check_pixels.py" "$OUT/1.ppm" 640 480 1 --box-only > "$OUT/1.txt"; RC=$?
cat "$OUT/1.txt"
kill $H 2>/dev/null; sleep 0.5; kill -9 $H 2>/dev/null; kill $XP 2>/dev/null
if [ $RC = 0 ]; then R="SMOKE PASS x11-windowed-control"; else R="SMOKE FAIL x11-windowed-control"; fi
echo "$R" | tee "$OUT/result.txt"
