// #17251: an extending store whose new length is beyond what one dense
// allocation holds, on an array whose length a sparse index already raised.

const a: number[] = [];
a[2147483647] = 5;
a[2147483649] = 7;
console.log(a.length, a[2147483647], a[2147483649], a[2147483648]);

const b: number[] = [];
b[2147483647] = 1;
b[2147483648] = 2;
console.log(b.length, b[2147483647], b[2147483648]);

const d: any[] = [];
d[3000000000] = "x";
d[3000000001] = "y";
console.log(d.length, d[3000000000], d[3000000001], Object.keys(d).join(","));
