"""compare.py KIND: every arm beside the base, by the names of the cases (parity) or tests (units)."""
import glob, json, re, sys
kind, bad = sys.argv[1], False
NEW = {"timer": ["node-suite/http/server/limits-of-a-busy-connection", "node-suite/http/server/date-header-advances"], "tail": ["node-suite/http/server-response/end-of-a-chunked-body", "node-suite/http/server-response/compressed-stream-ends"]}
def load(arm):
    out = {}
    if kind == "parity":
        for f in glob.glob(f"all/parity-{arm}-*/parity.json"): out.update((x["id"], x["status"]) for x in json.load(open(f))["results"])
    else: out.update(re.match(r"test (.*) \.\.\. (\w+)", l).groups() for l in open(f"all/units-{arm}/tests.txt"))
    return out
good = "pass" if kind == "parity" else "ok"
base = load("base")
for arm in NEW:
    got = load(arm); same = [i for i in base if i in got]
    print(f"{arm}: {len(base)} in the base, {len(got)} in the branch; not {good}: {sum(s != good for s in base.values())} and {sum(s != good for s in got.values())}")
    if len(same) < 200: bad = True; print("::error::too few to compare")
    for i in sorted(base.keys() | got.keys()):
        if base.get(i) != got.get(i):
            worse = got.get(i) not in (good, "ignored") and not (kind == "parity" and i in sum(NEW.values(), []) and i not in NEW[arm]); bad |= worse
            print(("::error::" if worse else "") + f"{arm} {i}: base {base.get(i)}, branch {got.get(i)}")
    if kind == "parity":
        for i in NEW[arm]: print(f"new case {i}: {got.get(i)}, with the base's compiler {base.get(i)}"); bad |= got.get(i) != good
sys.exit(bad)
