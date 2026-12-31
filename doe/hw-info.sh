#!/usr/bin/env bash
# hw-info.sh [OUT.json]: the HW_INFO step. Machine data of this CI job as one JSON object; exits 1 when the CPU model is unknown.
# HW_INFO 步驟：把這個 CI job 的機器資料寫成一個 JSON；讀不到 CPU 型號就以 1 結束。
set -u
out=${1:-hw-info.json}
os=$(uname -s) arch=$(uname -m) kernel=$(uname -r)
if [ "$os" = Darwin ]; then
  model=$(sysctl -n machdep.cpu.brand_string) cores=$(sysctl -n hw.logicalcpu) mem=$(sysctl -n hw.memsize)
  machine=$(sysctl -n hw.model) virt=$(sysctl -n kern.hv_vmm_present 2>/dev/null)
  l1d=$(sysctl -n hw.perflevel0.l1dcachesize 2>/dev/null || sysctl -n hw.l1dcachesize)
  l2=$(sysctl -n hw.perflevel0.l2cachesize 2>/dev/null || sysctl -n hw.l2cachesize)
  l3=$(sysctl -n hw.l3cachesize 2>/dev/null)
  load=$(sysctl -n vm.loadavg | tr -d '{}')
  release=$(sw_vers -productVersion)
else
  f() { LC_ALL=C lscpu | sed -n "s/^ *$1: *//p" | head -1; }
  c() { getconf "$1" 2>/dev/null; }
  model=$(f 'Model name') cores=$(nproc) mem=$(awk '/^MemTotal/ {printf "%.0f", $2 * 1024}' /proc/meminfo)
  machine="family $(f 'CPU family') model $(f Model) stepping $(f Stepping)" virt=$(f 'Hypervisor vendor')
  l1d=$(c LEVEL1_DCACHE_SIZE) l2=$(c LEVEL2_CACHE_SIZE) l3=$(c LEVEL3_CACHE_SIZE)
  load=$(cut -d' ' -f1-3 /proc/loadavg)
  release=$(. /etc/os-release && echo "$PRETTY_NAME")
fi
export model cores mem machine virt l1d l2 l3 load release os arch kernel
python3 - "$out" <<'P'
import json, os, sys, time
e = os.environ.get
def num(k):
    v = (e(k) or '').strip()
    return int(v) if v.isdigit() else None
d = {'cpu_model': (e('model') or '').strip(), 'arch': e('arch'), 'machine': (e('machine') or '').strip(), 'virtual': (e('virt') or '').strip(),
     'cores': num('cores'), 'memory_bytes': num('mem'), 'l1d_bytes': num('l1d'), 'l2_bytes': num('l2'), 'l3_bytes': num('l3'),
     'os': e('os'), 'os_release': (e('release') or '').strip(), 'kernel': e('kernel'), 'load': (e('load') or '').split(),
     'image': e('ImageOS', ''), 'image_version': e('ImageVersion', ''), 'runner': e('RUNNER_NAME', ''),
     'run_id': e('GITHUB_RUN_ID', ''), 'job': e('GITHUB_JOB', ''), 'time_utc': time.strftime('%Y-%m-%dT%H:%M:%SZ', time.gmtime())}
json.dump(d, open(sys.argv[1], 'w'), indent=1)
print('HW_INFO', json.dumps(d))
if e('GITHUB_STEP_SUMMARY'):
    open(e('GITHUB_STEP_SUMMARY'), 'a').write(f"HW_INFO: {d['cpu_model']} ({d['arch']}), {d['cores']} cores, {(d['memory_bytes'] or 0) >> 30} GiB, L3 {d['l3_bytes']}, {d['image']} {d['image_version']}\n")
if not d['cpu_model'] or not d['cores']: sys.exit('HW_INFO: CPU model or core count is unknown')
P
