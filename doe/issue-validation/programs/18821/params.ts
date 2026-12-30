const u = new URL("http://a.b/c?d=1");
if (u.searchParams.get("d") !== "1") console.log("no"); // without these two lines: the baseline
const v: any = [{ x: 1, y: "two" }, { x: 1, y: "two" }, { x: 1, y: "two" }];
const N = Number(process.argv[2] || "10000");
for (let i = 0; i < N; i++) console.log(v);
