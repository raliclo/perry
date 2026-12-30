class Pt { x = 1; y = "two"; }
const v: any = [new Pt(), new Pt(), new Pt()];
const N = Number(process.argv[2] || "10000");
for (let i = 0; i < N; i++) console.log(v);
