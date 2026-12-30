if (new URLSearchParams("a=1").get("a") !== "1") console.log("no");
const v: any = [{ x: 1, y: "two" }, { x: 1, y: "two" }, { x: 1, y: "two" }];
const N = Number(process.argv[2] || "10000");
for (let i = 0; i < N; i++) console.log(v);
