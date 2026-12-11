#!/bin/bash
# Run every smoke case against one engine checkout and summarize.
# usage: run-matrix.sh ENGINE_DIR HOSTBIN OUTDIR attach|noattach
set -u
ENGINE=$1; export SMOKE_HOST=$2; export SMOKE_OUT=$3; EXPECT=$4
HERE=$(cd "$(dirname "$0")" && pwd)
mkdir -p "$SMOKE_OUT"
SUM=$SMOKE_OUT/summary.txt; : > "$SUM"
run() {  # run SESSION SCALE API [deco] [expect]
  local deco=${4:-} exp=${5:-$EXPECT}
  echo "::group::smoke $*"
  if [ -n "$deco" ]; then
    SMOKE_DECORATED=1 timeout 300 "$HERE/run-smoke.sh" "$ENGINE" "$1" "$2" "$3" "$exp"
  else
    timeout 300 "$HERE/run-smoke.sh" "$ENGINE" "$1" "$2" "$3" "$exp"
  fi
  local rc=$?
  echo "::endgroup::"
  local tag="$1-s$2-$3${deco:+-deco}${GSK_RENDERER:+-gsk$GSK_RENDERER}"
  [ "$exp" = noattach ] && tag=$tag-noattach
  local res; res=$(tail -1 "$SMOKE_OUT/$tag/result.txt" 2>/dev/null || echo "SMOKE FAIL $tag (no result, rc=$rc)")
  echo "$res" | tee -a "$SUM"
}
if [ "$EXPECT" = noattach ]; then
  run x11 1 vulkan
  run weston 1 vulkan
else
  run x11 1 vulkan
  run x11 2 vulkan
  # No Vulkan driver: attach must fail cleanly (0.0, no abort), see lib.rs.
  run x11 1 novk "" noattach
  run x11 1 vulkan deco
  export GSK_RENDERER=cairo; run x11 1 vulkan; unset GSK_RENDERER   # GTK without GL
  run weston 1 vulkan
  run weston 2 vulkan
  run weston 1 novk "" noattach
  run weston 1 vulkan deco
  run sway 1 vulkan
  run sway 2 vulkan
  run sway 1 novk "" noattach
fi
{ echo "### smoke ($EXPECT) on $(. /etc/os-release; echo "$PRETTY_NAME")"; echo '```'; cat "$SUM"; echo '```'; } >> "${GITHUB_STEP_SUMMARY:-/dev/null}"
! ugrep -q 'SMOKE FAIL' "$SUM"
