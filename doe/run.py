#!/usr/bin/env python3
"""run.py BIN_DIR OUT.json [--rounds R] [--seed S] [--count] [--quick]

One block of the experiment "TLS callbacks" on this machine. BIN_DIR holds
server-main (plain main) and server-doe (main and all changes behind the
switch PERRY_DOE_TLS). An arm is a build with a switch setting:

  main          plain main
  doe:          the changed build, both factors off
  doe:sni       SNICallback asked about every client
  doe:alpn      ALPNCallback asked about every client
  doe:sni,alpn  both
  doe:sni,keep  as doe:sni, and a context that the callback gave is built once
  doe:sni,alpn,keep  all, the state the two fixes ship
  node          Node, for reference

A mode is a server program: https or tls, with no callbacks or with both. A
server without callbacks must cost the same in every arm. Units: a full TLS 1.2
or 1.3 handshake with one request, a resumed one, a request on an open
connection.

Counters: instructions (callgrind) and system calls (strace) of the server, as
the difference of two run lengths, so start-up is not in them; the largest
resident set. Time: CPU time of all threads of the server (schedstat), in
rounds, each with every arm of a mode in a new random order. Before anything is
measured, what each arm serves is compared with what it has to serve.
"""
import argparse, json, os, random, re, subprocess, sys, time

ap = argparse.ArgumentParser()
ap.add_argument("bin"); ap.add_argument("out"); ap.add_argument("--rounds", type=int, default=16); ap.add_argument("--minutes", type=float, default=190); ap.add_argument("--seed", type=int, default=1)
ap.add_argument("--count", action="store_true"); ap.add_argument("--quick", action="store_true")
a = ap.parse_args()
HERE = os.path.dirname(os.path.abspath(__file__)); BIN = os.path.abspath(a.bin)
MODES = [("https", "none"), ("https", "both"), ("tls", "none"), ("tls", "both")]
ARMS = ["main", "doe:", "doe:sni", "doe:alpn", "doe:sni,alpn", "doe:sni,keep", "doe:sni,alpn,keep", "node"]
# path: units counted beyond the warm-up, units timed
PATHS = {"full12": (60, 500), "full13": (60, 500), "resumed": (60, 700), "requests": (400, 5000)}
if a.quick: PATHS = {p: (max(4, c // 10), t // 10) for p, (c, t) in PATHS.items()}
WARM = 20
rng = random.Random(a.seed)


def command(arm):
    if arm == "node": return ["node", "--experimental-strip-types", f"{HERE}/server.ts"]
    return [f"{BIN}/server-{arm.split(':')[0]}"]


class Server:
    def __init__(self, arm, mode, tool=()):
        env = {**os.environ, "KIND": mode[0], "CALLBACKS": mode[1], "FIXTURES": os.environ["FIXTURES"]}
        env.pop("PERRY_DOE_TLS", None)
        if ":" in arm: env["PERRY_DOE_TLS"] = arm.split(":")[1]
        self.p = subprocess.Popen([*tool, *command(arm)], env=env, stdin=subprocess.PIPE, stdout=subprocess.PIPE, stderr=subprocess.PIPE, text=True)
        line = self.p.stdout.readline()
        if not line.startswith("PORT "): sys.exit(f"::error::{arm} {mode}: no server: {line} {self.p.communicate()[1][-800:]}")
        self.port, self.kind, self.arm, self.mode = line.split()[1], mode[0], arm, mode

    def load(self, path, units):
        r = subprocess.run(["node", f"{HERE}/client.mjs", self.port, self.kind, path, str(units)], capture_output=True, text=True, timeout=1200)
        if r.returncode: sys.exit(f"::error::{self.arm} {self.mode} {path}: {r.stderr[-600:]}")
        return r.stdout.strip()

    def log(self):
        self.p.stdin.write("log\n"); self.p.stdin.flush(); return self.p.stdout.readline().strip()

    def cpu(self):
        """Nanoseconds on a CPU, all threads."""
        total = 0
        for t in os.listdir(f"/proc/{self.p.pid}/task"): total += int(open(f"/proc/{self.p.pid}/task/{t}/schedstat").read().split()[0])
        return total

    def peak(self):
        return int(re.search(r"VmHWM:\s+(\d+)", open(f"/proc/{self.p.pid}/status").read())[1]) * 1024

    def stop(self):
        try: return self.p.communicate("quit\n", timeout=300)[1]
        except subprocess.TimeoutExpired: self.p.kill(); return self.p.communicate()[1]


def expected(arm, mode, path, n):
    """What the client sees and how often the callbacks were asked. Node does not
    ask SNICallback again about a resumed session, Perry does."""
    kind, callbacks = mode
    on = {"sni", "alpn"} if arm == "node" else set(filter(None, arm.partition(":")[2].split(",")))
    asked = on if callbacks == "both" else set()
    cn = "api.local" if "sni" in asked else "localhost"
    # Main gives a tls server with an ALPNCallback a fixed list; without the factor the changed build has none.
    protocol = "http/1.1" if kind == "https" or "alpn" in asked or (arm == "main" and callbacks == "both") else "false"
    resumed = path == "resumed"
    what = f"{'-' if resumed else cn} {protocol} resumed={'true' if resumed else 'false'} x{'1' if path == 'requests' else 'all'}"
    connections = 1 if path == "requests" else n + 1 if resumed else n
    names = (1 if arm == "node" and resumed else connections) if "sni" in asked else 0
    return what, f"LOG {names} {connections if 'alpn' in asked else 0}"


def check():
    for mode in MODES:
        for arm in ARMS:
            for path in PATHS:
                s = Server(arm, mode); got = s.load(path, 6), s.log(); s.stop()
                if got != expected(arm, mode, path, 6): sys.exit(f"::error::{arm} {mode} {path} serves {got}, not {expected(arm, mode, path, 6)}")
    print("every arm serves what it has to", flush=True)


def total(tool, pattern, arm, mode, path, units):
    s = Server(arm, mode, tool); s.load(path, units); text = s.stop(); return int(re.search(pattern, text)[1].replace(",", ""))


INSTRUCTIONS = (["valgrind", "--tool=callgrind", "--callgrind-out-file=/dev/null"], r"Collected : (\d+)")
CALLS = (["strace", "-f", "-c", "-U", "calls,name"], r"(\d+) total")


def per_unit(meter, arm, mode, path):
    n = PATHS[path][0]; return (total(*meter, arm, mode, path, WARM + n) - total(*meter, arm, mode, path, WARM)) / n


def save():
    json.dump({"seed": a.seed, "counts": counts, "times": times}, open(a.out, "w"), indent=1)


check()
counts, times = [], []
if a.count:
    # Main twice: what a difference of nothing looks like.
    jobs = [(m, arm, p, again) for m in MODES for arm in ARMS[:-1] for p in PATHS for again in ([0, 1] if arm in ("main", "doe:") else [0])]
    for mode, arm, path, again in rng.sample(jobs, len(jobs)):
        row = {"mode": mode, "arm": arm, "path": path, "again": again, "instructions": per_unit(INSTRUCTIONS, arm, mode, path), "calls": per_unit(CALLS, arm, mode, path)}
        counts.append(row); print(row, flush=True)
else:
    end = time.monotonic() + 60 * a.minutes; longest = 0
    for r in range(a.rounds):
        begun = time.monotonic()
        if begun + longest > end: print("::notice::out of time"); break
        for mode in rng.sample(MODES, len(MODES)):
            for arm in rng.sample(ARMS, len(ARMS)):
                s = Server(arm, mode)
                for path in rng.sample(list(PATHS), len(PATHS)):
                    n = PATHS[path][1]; s.load(path, max(10, n // 5)); t = s.cpu(); s.load(path, n)
                    times.append({"round": r, "mode": mode, "arm": arm, "path": path, "ns": (s.cpu() - t) / n})
                times.append({"round": r, "mode": mode, "arm": arm, "path": "peak", "ns": s.peak()}); s.stop()
        # Kept after each round: a job that is stopped loses only the last one.
        save(); longest = max(longest, time.monotonic() - begun)
        print(f"round {r + 1} of {a.rounds}, {longest / 60:.1f} min", flush=True)
save()
