#!/usr/bin/env bash
# setup.sh: the tools of measure.py on an Ubuntu runner: h2load (load program with a fixed number of requests), valgrind, perf.
set -euo pipefail
sudo apt-get update -qq
sudo apt-get install -y -qq nghttp2-client valgrind > /dev/null
sudo apt-get install -y -qq "linux-tools-$(uname -r)" linux-tools-common > /dev/null || echo "::warning::no perf for kernel $(uname -r)"
sudo sysctl -q -w kernel.perf_event_paranoid=-1 kernel.kptr_restrict=0
h2load --version; valgrind --version; perf --version || true; node --version
