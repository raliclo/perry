#!/usr/bin/env bash
# arm.sh ARM: the sources and the build variable of one arm. `base` is upstream without this branch's crates.
set -euo pipefail
case $1 in base) n=0;; inh) n=1;; abs) n=2;; both | both_spill) n=3;; own) n=7;; table) n=8;; all) n=15;; poly) n=23;; leaf) n=55;; leaft) n=63;; *) exit 1;; esac
[ $1 != base ] || git apply -R doe/arms/site.patch
[ $1 != both_spill ] || git apply doe/arms/spill.patch
echo "PERRY_DOE_ARM=$n" >> "$GITHUB_ENV"; git diff --stat; echo "arm $1 = $n"
