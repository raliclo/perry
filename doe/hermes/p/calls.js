// size: 80
function fib(n) { return n < 2 ? n : fib(n - 1) + fib(n - 2); }
function main(n) { let s = 0; for (let i = 0; i < n; i++) s += fib(27); return s; }
