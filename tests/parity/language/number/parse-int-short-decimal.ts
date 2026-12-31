// A short decimal text has its own parseInt path; every other text and radix
// takes the full parse.
const show = (v: number): string => (Object.is(v, -0) ? "-0" : String(v));
for (const t of ["0", "007", "08", "12px", "0x1f", "0X1F", "1e3", "123456789012345", "1234567890123456", "", " 5", "-0", "5é", "9_9"]) {
  console.log(t, [10, undefined, 0, 16, 8, 1, null, "10", 10.5].map((r: any) => show(parseInt(t, r))).join(), show(parseInt(t)));
}
