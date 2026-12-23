// The same for a parent without a constructor, and called from a method.
class Transform { v = 7; own() { return "p" + this.v; } }
class Transform1 extends Transform { b = 1; again() { return new Transform1().own(); } }
class Transform2 extends Transform1 { c = 2; constructor() { super(); this.c = 3; } }
console.log("Transform", new Transform1().own(), new Transform1().again(), new Transform2().own(), JSON.stringify([new Transform1(), new Transform2()]), new Transform2() instanceof Transform);
class Writable { v = 7; own() { return "p" + this.v; } }
class Writable1 extends Writable { b = 1; again() { return new Writable1().own(); } }
class Writable2 extends Writable1 { c = 2; constructor() { super(); this.c = 3; } }
console.log("Writable", new Writable1().own(), new Writable1().again(), new Writable2().own(), JSON.stringify([new Writable1(), new Writable2()]), new Writable2() instanceof Writable);
class URLSearchParams { v = 7; own() { return "p" + this.v; } }
class URLSearchParams1 extends URLSearchParams { b = 1; again() { return new URLSearchParams1().own(); } }
class URLSearchParams2 extends URLSearchParams1 { c = 2; constructor() { super(); this.c = 3; } }
console.log("URLSearchParams", new URLSearchParams1().own(), new URLSearchParams1().again(), new URLSearchParams2().own(), JSON.stringify([new URLSearchParams1(), new URLSearchParams2()]), new URLSearchParams2() instanceof URLSearchParams);
class Date { v = 7; own() { return "p" + this.v; } }
class Date1 extends Date { b = 1; again() { return new Date1().own(); } }
class Date2 extends Date1 { c = 2; constructor() { super(); this.c = 3; } }
console.log("Date", new Date1().own(), new Date1().again(), new Date2().own(), JSON.stringify([new Date1(), new Date2()]), new Date2() instanceof Date);
class Uint8Array { v = 7; own() { return "p" + this.v; } }
class Uint8Array1 extends Uint8Array { b = 1; again() { return new Uint8Array1().own(); } }
class Uint8Array2 extends Uint8Array1 { c = 2; constructor() { super(); this.c = 3; } }
console.log("Uint8Array", new Uint8Array1().own(), new Uint8Array1().again(), new Uint8Array2().own(), JSON.stringify([new Uint8Array1(), new Uint8Array2()]), new Uint8Array2() instanceof Uint8Array);
class Function { v = 7; own() { return "p" + this.v; } }
class Function1 extends Function { b = 1; again() { return new Function1().own(); } }
class Function2 extends Function1 { c = 2; constructor() { super(); this.c = 3; } }
console.log("Function", new Function1().own(), new Function1().again(), new Function2().own(), JSON.stringify([new Function1(), new Function2()]), new Function2() instanceof Function);
class Object { v = 7; own() { return "p" + this.v; } }
class Object1 extends Object { b = 1; again() { return new Object1().own(); } }
class Object2 extends Object1 { c = 2; constructor() { super(); this.c = 3; } }
console.log("Object", new Object1().own(), new Object1().again(), new Object2().own(), JSON.stringify([new Object1(), new Object2()]), new Object2() instanceof Object);
class Error { v = 7; own() { return "p" + this.v; } }
class Error1 extends Error { b = 1; again() { return new Error1().own(); } }
class Error2 extends Error1 { c = 2; constructor() { super(); this.c = 3; } }
console.log("Error", new Error1().own(), new Error1().again(), new Error2().own(), JSON.stringify([new Error1(), new Error2()]), new Error2() instanceof Error);
class Promise { v = 7; own() { return "p" + this.v; } }
class Promise1 extends Promise { b = 1; again() { return new Promise1().own(); } }
class Promise2 extends Promise1 { c = 2; constructor() { super(); this.c = 3; } }
console.log("Promise", new Promise1().own(), new Promise1().again(), new Promise2().own(), JSON.stringify([new Promise1(), new Promise2()]), new Promise2() instanceof Promise);
class URL { v = 7; own() { return "p" + this.v; } }
class URL1 extends URL { b = 1; again() { return new URL1().own(); } }
class URL2 extends URL1 { c = 2; constructor() { super(); this.c = 3; } }
console.log("URL", new URL1().own(), new URL1().again(), new URL2().own(), JSON.stringify([new URL1(), new URL2()]), new URL2() instanceof URL);
