#!/usr/bin/env bash
# Commit, system, processor and memory of this runner.
echo "commit $(git rev-parse HEAD)  node $(node --version 2>/dev/null)"
if [ "${RUNNER_OS:-}" = Windows ]; then
  powershell -NoProfile -Command '$o=Get-CimInstance Win32_OperatingSystem; $c=Get-CimInstance Win32_Processor|Select-Object -First 1; "$($o.Caption) $($o.Version) | $($c.Name) | $($c.NumberOfLogicalProcessors) threads | $([math]::Round($o.TotalVisibleMemorySize/1MB,1)) GB"'
else
  . /etc/os-release; echo "$PRETTY_NAME $(uname -rm) | $(lscpu | sed -n 's/^Model name: *//p' | head -1) | $(nproc) threads | $(awk '/MemTotal/{printf "%.1f GB",$2/1048576}' /proc/meminfo) | page $(getconf PAGESIZE)"
fi
