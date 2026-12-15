// 10,000 page objects pass through the program; one is kept. Once the program
// has dropped the others and collected, the page can collect them too.
declare function host_item(i: number): any;
declare function gc(): void;

const kept = host_item(-1);
let sum = 0;
for (let i = 0; i < 10000; i++) {
    const item = host_item(i);
    sum += item.i;
}
gc();
console.log("looped " + sum + " kept " + kept.i);
