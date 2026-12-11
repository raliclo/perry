#!/bin/bash
# BloomView GTK4 attach smoke test (PerryTS/perry#5519).
#
# usage: run-smoke.sh ENGINE_DIR x11|sway|weston [scale] [vulkan|novk] [expect]
#   ENGINE_DIR  Bloom-Engine/engine checkout (with or without the patch)
#   scale       1 (default) or 2 (HiDPI)
#   vulkan|novk novk hides every Vulkan ICD (no Vulkan driver at all)
#   expect      attach (default) or noattach (attach must keep returning 0.0
#               without crashing: the base engine, or no Vulkan driver)
# env:
#   SMOKE_HOST       prebuilt bloomview_smoke binary (skips the cargo/cc build)
#   SMOKE_OUT        output root (default: <this dir>/out)
#   SMOKE_DECORATED  1 keeps GTK's client-side decorations
#   SMOKE_TIMEOUT    seconds to wait for each host line (default 90)
#
# Per session it checks: the view is magenta at the right size with GTK's
# header/footer intact; a relayout moves and shrinks it; key/button/wheel
# reach the engine; the window FFIs are no-ops while attached; closing the
# window exits 0 with should_close=1 and no crash.
set -uo pipefail
ENGINE=$(cd "$1" && pwd); SESSION=$2; SCALE=${3:-1}; API=${4:-vulkan}; EXPECT=${5:-attach}
HERE=$(cd "$(dirname "$0")" && pwd)
TAG=$SESSION-s$SCALE-$API${SMOKE_DECORATED:+-deco}${GSK_RENDERER:+-gsk$GSK_RENDERER}
[ "$EXPECT" = noattach ] && TAG=$TAG-noattach
OUT=${SMOKE_OUT:-$HERE/out}/$TAG; rm -rf "$OUT"; mkdir -p "$OUT"
LOG=$OUT/host.log; FAIL=0; TIMEOUT=${SMOKE_TIMEOUT:-90}
fail() { echo "FAIL $*" | tee -a "$OUT/result.txt"; FAIL=1; }
warn() { echo "WARN $*" | tee -a "$OUT/result.txt"; }
finish() {
  if [ "$FAIL" = 0 ]; then echo "SMOKE PASS $TAG" | tee -a "$OUT/result.txt"
  else echo "SMOKE FAIL $TAG (logs: $OUT)" | tee -a "$OUT/result.txt"; fi
  exit "$FAIL"
}

# --- build (Jolt off: no submodule or cmake needed for this test) ----------
HOSTBIN=${SMOKE_HOST:-}
if [ -z "$HOSTBIN" ]; then
  (cd "$ENGINE/native/linux" &&
    cargo build --release --no-default-features --features models3d,image-extras) || exit 1
  LIB=$ENGINE/native/linux/target/release/libbloom_linux.a
  HOSTBIN=$OUT/bloomview_smoke
  cc -O1 -Wall -o "$HOSTBIN" "$HERE/bloomview_smoke.c" "$LIB" \
    $(pkg-config --cflags --libs gtk4) -lX11 -lasound -lstdc++ -ldl -lpthread -lm || exit 1
fi

if [ "$API" = novk ]; then
  export VK_ICD_FILENAMES=/nonexistent.json VK_DRIVER_FILES=/nonexistent.json
fi
export RUST_BACKTRACE=1 GTK_A11Y=none NO_AT_BRIDGE=1

# --- session ----------------------------------------------------------------
PIDS=(); HOST=
cleanup() {
  [ -n "$HOST" ] && kill -9 "$HOST" 2>/dev/null
  for p in "${PIDS[@]}"; do kill "$p" 2>/dev/null; done
  wait 2>/dev/null
}
trap cleanup EXIT
export XDG_RUNTIME_DIR=$(mktemp -d)
case $SESSION in
  x11)
    Xvfb -displayfd 3 -screen 0 1280x1024x24 -nolisten tcp 3>"$OUT/display" 2>"$OUT/xvfb.err" & PIDS+=($!)
    for _ in $(seq 50); do [ -s "$OUT/display" ] && break; sleep 0.1; done
    export DISPLAY=:$(cat "$OUT/display") GDK_BACKEND=x11 GDK_SCALE=$SCALE
    unset WAYLAND_DISPLAY
    shot() { xwd -root -silent | convert xwd:- "ppm:$1"; }
    # X11 coordinates are device px; the undecorated window sits at the origin.
    click() { xdotool mousemove $(($1 * SCALE)) $(($2 * SCALE)); sleep 0.2
              xdotool mousedown 1; sleep 0.3; xdotool mouseup 1; }
    key() { xdotool keydown "$1"; sleep 0.3; xdotool keyup "$1"; }
    wheel() { for _ in 1 2 3; do xdotool click 5; sleep 0.1; done; }   # notches down
    ;;
  sway)
    cat > "$OUT/sway.conf" <<EOF
output HEADLESS-1 resolution 1280x1024 scale $SCALE
default_border none
EOF
    WLR_BACKENDS=headless WLR_RENDERER=pixman WLR_LIBINPUT_NO_DEVICES=1 WLR_HEADLESS_OUTPUTS=1 \
      sway -c "$OUT/sway.conf" >"$OUT/sway.log" 2>&1 & PIDS+=($!)
    for _ in $(seq 100); do ls "$XDG_RUNTIME_DIR"/wayland-* >/dev/null 2>&1 &&
      ls "$XDG_RUNTIME_DIR"/sway-ipc.*.sock >/dev/null 2>&1 && break; sleep 0.1; done
    WAYLAND_DISPLAY=$(basename "$(ls "$XDG_RUNTIME_DIR"/wayland-* | ugrep -v '\.lock$' | head -1)")
    export WAYLAND_DISPLAY GDK_BACKEND=wayland
    export SWAYSOCK=$(ls "$XDG_RUNTIME_DIR"/sway-ipc.*.sock | head -1)
    unset DISPLAY
    swaymsg -t get_outputs > "$OUT/outputs.json" 2>&1
    shot() { grim -t ppm "$1"; }
    # sway's tiling makes the window fill the output; seat coords are logical.
    # Headless sway has no pointer device until a virtual one (wlrctl) exists;
    # without it the seat has no pointer capability and GTK gets no wl_pointer.
    if command -v wlrctl >/dev/null; then
      click() { wlrctl pointer move -5000 -5000; wlrctl pointer move "$1" "$2"; sleep 0.2
                wlrctl pointer click left; }
      wheel() { for _ in 1 2 3; do wlrctl pointer scroll 10 0; sleep 0.1; done; }
    else
      click() { echo "SKIP pointer: no wlrctl"; }
      wheel() { :; }
      NO_POINTER=1
    fi
    key() { wtype -P "$1" -s 300 -p "$1"; }
    # A virtual keyboard that outlives the test keeps the seat's keyboard
    # capability (and GTK's wl_keyboard) alive; wtype's own device in key()
    # is created and destroyed too fast for GTK to bind it first.
    (sleep 1; wtype -s 120000 -k F24) >>"$OUT/inject.log" 2>&1 & PIDS+=($!)
    ;;
  weston)
    VER=$(weston --version 2>/dev/null | ugrep -o '[0-9]+' | head -1)
    if [ "${VER:-0}" -ge 10 ]; then BACKEND=(--backend=headless); else BACKEND=(--backend=headless-backend.so); fi
    if [ "${VER:-0}" -ge 12 ]; then RENDER=(--renderer=pixman); else RENDER=(--use-pixman); fi
    weston "${BACKEND[@]}" "${RENDER[@]}" --width=1280 --height=1024 \
      --scale="$SCALE" --socket=wayland-smoke --idle-time=0 --debug >"$OUT/weston.log" 2>&1 & PIDS+=($!)
    for _ in $(seq 100); do [ -S "$XDG_RUNTIME_DIR/wayland-smoke" ] && break; sleep 0.1; done
    export WAYLAND_DISPLAY=wayland-smoke GDK_BACKEND=wayland
    unset DISPLAY
    # weston-screenshooter writes wayland-screenshot-*.png into the cwd
    shot() { (cd "$OUT" && rm -f wayland-screenshot-*.png && weston-screenshooter >/dev/null 2>&1 &&
              convert wayland-screenshot-*.png "ppm:$1" && mv wayland-screenshot-*.png "${1%.ppm}.raw.png"); }
    click() { echo "SKIP input: weston headless has no input injection"; }
    key() { :; }
    wheel() { :; }
    ;;
  *) echo "unknown session $SESSION" >&2; exit 2 ;;
esac
topng() { convert "$1" "${1%.ppm}.png" 2>/dev/null; }

# --- run --------------------------------------------------------------------
"$HOSTBIN" > "$LOG" 2> "$OUT/host.err" & HOST=$!
wait_line() {  # wait_line REGEX [N-th match] -> prints the line
  local n=${2:-1}
  for _ in $(seq $((TIMEOUT * 10))); do
    local l; l=$(ugrep -E "$1" "$LOG" | sed -n "${n}p")
    [ -n "$l" ] && { echo "$l"; return 0; }
    kill -0 "$HOST" 2>/dev/null || break
    sleep 0.1
  done
  return 1
}

if [ "$EXPECT" = noattach ]; then
  # Base engine: attach must keep returning 0.0 while GTK runs normally.
  wait_line '^NEVER' >/dev/null  # no such line: waits the full timeout window
  shot "$OUT/1.ppm"; topng "$OUT/1.ppm"
  ugrep -q '^ATTACHED' "$LOG" && fail "base engine attached"
  kill -0 "$HOST" 2>/dev/null || fail "host died while attach kept failing"
  ugrep -q -E 'panicked|fatal runtime error|protocol error|BadWindow' "$OUT/host.err" &&
    fail "errors on stderr: $(ugrep -m2 -E 'panicked|fatal|protocol error|BadWindow' "$OUT/host.err")"
  ugrep -m1 'attach_native' "$OUT/host.err" > "$OUT/attach-error.txt"
  finish
fi

if ! wait_line '^ATTACHED' >/dev/null; then
  fail "never attached"; shot "$OUT/1.ppm"; topng "$OUT/1.ppm"; tail -20 "$OUT/host.err"; finish
fi
L=$(wait_line '^READY' 1) || { fail "no READY line"; tail -20 "$OUT/host.err"; finish; }
read -r _ F X Y W H <<<"$L"
sleep 0.3
if [ "$SESSION" = x11 ]; then  # window depths/visuals, for presentation issues
  for w in $(xwininfo -root -tree | ugrep -o -E '0x[0-9a-f]+' | sort -u); do
    xwininfo -id "$w" | ugrep -E 'Window id|Depth|Visual:|Visual Class|Map State|Width|Height'
  done > "$OUT/xwininfo.txt" 2>&1
fi
shot "$OUT/1.ppm"; topng "$OUT/1.ppm"
python3 "$HERE/check_pixels.py" "$OUT/1.ppm" "$W" "$H" "$SCALE" > "$OUT/1.txt"; RC=$?
cat "$OUT/1.txt"; [ $RC = 0 ] || fail "initial frame"
TOP1=$(awk '/^RECT/{print $3}' "$OUT/1.txt")

# relayout: header 60 -> 160 logical px moves the view down and shrinks it
kill -USR1 "$HOST"
if L=$(wait_line '^READY' 2); then
  read -r _ F X2 Y2 W2 H2 <<<"$L"
  sleep 0.3
  shot "$OUT/2.ppm"; topng "$OUT/2.ppm"
  if [ -n "$TOP1" ]; then
    python3 "$HERE/check_pixels.py" "$OUT/2.ppm" "$W2" "$H2" "$SCALE" \
      --prev-top "$TOP1" --moved-by $((100 * SCALE)) > "$OUT/2.txt"; RC=$?
  else
    python3 "$HERE/check_pixels.py" "$OUT/2.ppm" "$W2" "$H2" "$SCALE" > "$OUT/2.txt"; RC=$?
  fi
  cat "$OUT/2.txt"; [ $RC = 0 ] || fail "after relayout"
else
  fail "no READY after relayout"; X2=$X; Y2=$Y; W2=$W; H2=$H
fi

# input: click inside the view (window coords = screen coords), press a, scroll
CX=$(( X2 + W2 / 2 )); CY=$(( Y2 + H2 / 2 ))
{ click "$CX" "$CY"; key a; wheel; } >>"$OUT/inject.log" 2>&1
sleep 0.5
# Input is judged against what GTK itself received (the host's capture-phase
# GTK lines): FAIL when GTK got the event and the engine did not, WARN when
# the injection never reached GTK (a harness/compositor limit, not the patch).
judge() {  # judge GTK_REGEX ENGINE_REGEX WHAT
  if ugrep -q -E "$1" "$LOG"; then
    ugrep -q -E "$2" "$LOG" || fail "$3: GTK got it, the engine did not"
  else
    warn "$3: injection never reached GTK (not tested)"
  fi
}
if [ "$SESSION" != weston ]; then
  judge '^GTK press button=1' 'btn0=1' "button 1"
  judge '^GTK press' 'mouse=([1-9][0-9]*,|[0-9]+,[1-9])' "pointer position"
  judge '^GTK scroll dx=[-0-9.]+ dy=[1-9]' 'wheel=-[0-9]' "wheel down"
  judge '^GTK key keyval=0x61' 'key_a=1' "key a"
fi

kill -USR2 "$HOST"
wait_line '^WINDOW_FFI_OK' >/dev/null || fail "window FFIs while attached"
sleep 0.3
shot "$OUT/3.ppm"; topng "$OUT/3.ppm"

# close: destroy the window; the host runs one more frame, then exits
kill -TERM "$HOST"
RC=timeout
for _ in $(seq $((TIMEOUT * 10))); do
  if ! kill -0 "$HOST" 2>/dev/null; then wait "$HOST"; RC=$?; break; fi
  sleep 0.1
done
HOST=
[ "$RC" = 0 ] || fail "host exit status on close: $RC (see host.err)"
ugrep -q 'CLOSED should_close=1' "$LOG" || fail "should_close not set after the widget unrealized"
if ugrep -q -i -E 'panicked|X Window System error|BadWindow|BadDrawable|protocol error|Gdk-CRITICAL|Gtk-CRITICAL' "$OUT/host.err"; then
  fail "errors on stderr: $(ugrep -i -E 'panicked|X Window System error|BadWindow|BadDrawable|protocol error|CRITICAL' "$OUT/host.err" | head -3)"
fi
ugrep -o 'renderer device negotiation.*' "$OUT/host.err" | head -1 > "$OUT/adapter.txt"
finish
