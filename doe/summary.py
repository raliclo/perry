import glob, json, os, sys
for d in sorted(glob.glob(sys.argv[1] + "/count-*")):
    hw = json.load(open(d + "/hw-info.json"))
    for f in sorted(glob.glob(d + "/result-*.json")):
        r = json.load(open(f))
        print(f"\n## {os.path.basename(d)} {os.path.basename(f)[7:-5]}: {hw['cpu_model']} ({hw['arch']}, {hw['cores']} cores)")
        for title, table, by_arm in (("instructions per operation", r["counts"], True), ("CPU ns per operation, median of 15, start-up included", r["cpu"], False)):
            arms = list(table) if by_arm else list(next(iter(table.values())))
            rows = list(next(iter(table.values()))) if by_arm else list(table)
            print(f"\n{title}\n\n| | " + " | ".join(arms) + " |\n|---|" + "---|" * len(arms))
            for row in rows: print(f"| {row} | " + " | ".join(f"{(table[a].get(row, float('nan')) if by_arm else table[row][a]):,.0f}" for a in arms) + " |")
        for x in r["failed"]: print("::error::" + x)
