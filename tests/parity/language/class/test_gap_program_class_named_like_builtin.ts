// A program class keeps its own constructor when it is named like a built-in,
// for subclasses with and without one of their own.
const t = (f: () => any) => { try { return String(f()); } catch (e: any) { return "throws " + e?.name; } };
const show = (n: string, ...made: (() => any)[]) => console.log(n, ...made.map((f) => t(() => { const x = f(); return x.own() + JSON.stringify(x); })));
class Readable { v = 7; a: any; constructor(a?: any) { this.a = a; } own() { return "p" + this.v; } }
class Readable1 extends Readable { b = 1; }
class Readable2 extends Readable1 { c = 2; constructor() { super("s"); this.c = 3; } }
class Readable3 extends Readable { d = 4; constructor(...r: any[]) { super(...r); } }
show("Readable", () => new Readable1("x"), () => new Readable2(), () => new Readable3("y", "z"), () => new (class extends Readable1 {})("w"));
class Writable { v = 7; a: any; constructor(a?: any) { this.a = a; } own() { return "p" + this.v; } }
class Writable1 extends Writable { b = 1; }
class Writable2 extends Writable1 { c = 2; constructor() { super("s"); this.c = 3; } }
class Writable3 extends Writable { d = 4; constructor(...r: any[]) { super(...r); } }
show("Writable", () => new Writable1("x"), () => new Writable2(), () => new Writable3("y", "z"), () => new (class extends Writable1 {})("w"));
class Duplex { v = 7; a: any; constructor(a?: any) { this.a = a; } own() { return "p" + this.v; } }
class Duplex1 extends Duplex { b = 1; }
class Duplex2 extends Duplex1 { c = 2; constructor() { super("s"); this.c = 3; } }
class Duplex3 extends Duplex { d = 4; constructor(...r: any[]) { super(...r); } }
show("Duplex", () => new Duplex1("x"), () => new Duplex2(), () => new Duplex3("y", "z"), () => new (class extends Duplex1 {})("w"));
class Transform { v = 7; a: any; constructor(a?: any) { this.a = a; } own() { return "p" + this.v; } }
class Transform1 extends Transform { b = 1; }
class Transform2 extends Transform1 { c = 2; constructor() { super("s"); this.c = 3; } }
class Transform3 extends Transform { d = 4; constructor(...r: any[]) { super(...r); } }
show("Transform", () => new Transform1("x"), () => new Transform2(), () => new Transform3("y", "z"), () => new (class extends Transform1 {})("w"));
class PassThrough { v = 7; a: any; constructor(a?: any) { this.a = a; } own() { return "p" + this.v; } }
class PassThrough1 extends PassThrough { b = 1; }
class PassThrough2 extends PassThrough1 { c = 2; constructor() { super("s"); this.c = 3; } }
class PassThrough3 extends PassThrough { d = 4; constructor(...r: any[]) { super(...r); } }
show("PassThrough", () => new PassThrough1("x"), () => new PassThrough2(), () => new PassThrough3("y", "z"), () => new (class extends PassThrough1 {})("w"));
class EventEmitter { v = 7; a: any; constructor(a?: any) { this.a = a; } own() { return "p" + this.v; } }
class EventEmitter1 extends EventEmitter { b = 1; }
class EventEmitter2 extends EventEmitter1 { c = 2; constructor() { super("s"); this.c = 3; } }
class EventEmitter3 extends EventEmitter { d = 4; constructor(...r: any[]) { super(...r); } }
show("EventEmitter", () => new EventEmitter1("x"), () => new EventEmitter2(), () => new EventEmitter3("y", "z"), () => new (class extends EventEmitter1 {})("w"));
class AsyncLocalStorage { v = 7; a: any; constructor(a?: any) { this.a = a; } own() { return "p" + this.v; } }
class AsyncLocalStorage1 extends AsyncLocalStorage { b = 1; }
class AsyncLocalStorage2 extends AsyncLocalStorage1 { c = 2; constructor() { super("s"); this.c = 3; } }
class AsyncLocalStorage3 extends AsyncLocalStorage { d = 4; constructor(...r: any[]) { super(...r); } }
show("AsyncLocalStorage", () => new AsyncLocalStorage1("x"), () => new AsyncLocalStorage2(), () => new AsyncLocalStorage3("y", "z"), () => new (class extends AsyncLocalStorage1 {})("w"));
class AsyncResource { v = 7; a: any; constructor(a?: any) { this.a = a; } own() { return "p" + this.v; } }
class AsyncResource1 extends AsyncResource { b = 1; }
class AsyncResource2 extends AsyncResource1 { c = 2; constructor() { super("s"); this.c = 3; } }
class AsyncResource3 extends AsyncResource { d = 4; constructor(...r: any[]) { super(...r); } }
show("AsyncResource", () => new AsyncResource1("x"), () => new AsyncResource2(), () => new AsyncResource3("y", "z"), () => new (class extends AsyncResource1 {})("w"));
class ReadableStream { v = 7; a: any; constructor(a?: any) { this.a = a; } own() { return "p" + this.v; } }
class ReadableStream1 extends ReadableStream { b = 1; }
class ReadableStream2 extends ReadableStream1 { c = 2; constructor() { super("s"); this.c = 3; } }
class ReadableStream3 extends ReadableStream { d = 4; constructor(...r: any[]) { super(...r); } }
show("ReadableStream", () => new ReadableStream1("x"), () => new ReadableStream2(), () => new ReadableStream3("y", "z"), () => new (class extends ReadableStream1 {})("w"));
class WritableStream { v = 7; a: any; constructor(a?: any) { this.a = a; } own() { return "p" + this.v; } }
class WritableStream1 extends WritableStream { b = 1; }
class WritableStream2 extends WritableStream1 { c = 2; constructor() { super("s"); this.c = 3; } }
class WritableStream3 extends WritableStream { d = 4; constructor(...r: any[]) { super(...r); } }
show("WritableStream", () => new WritableStream1("x"), () => new WritableStream2(), () => new WritableStream3("y", "z"), () => new (class extends WritableStream1 {})("w"));
class TransformStream { v = 7; a: any; constructor(a?: any) { this.a = a; } own() { return "p" + this.v; } }
class TransformStream1 extends TransformStream { b = 1; }
class TransformStream2 extends TransformStream1 { c = 2; constructor() { super("s"); this.c = 3; } }
class TransformStream3 extends TransformStream { d = 4; constructor(...r: any[]) { super(...r); } }
show("TransformStream", () => new TransformStream1("x"), () => new TransformStream2(), () => new TransformStream3("y", "z"), () => new (class extends TransformStream1 {})("w"));
class Error { v = 7; a: any; constructor(a?: any) { this.a = a; } own() { return "p" + this.v; } }
class Error1 extends Error { b = 1; }
class Error2 extends Error1 { c = 2; constructor() { super("s"); this.c = 3; } }
class Error3 extends Error { d = 4; constructor(...r: any[]) { super(...r); } }
show("Error", () => new Error1("x"), () => new Error2(), () => new Error3("y", "z"), () => new (class extends Error1 {})("w"));
class TypeError { v = 7; a: any; constructor(a?: any) { this.a = a; } own() { return "p" + this.v; } }
class TypeError1 extends TypeError { b = 1; }
class TypeError2 extends TypeError1 { c = 2; constructor() { super("s"); this.c = 3; } }
class TypeError3 extends TypeError { d = 4; constructor(...r: any[]) { super(...r); } }
show("TypeError", () => new TypeError1("x"), () => new TypeError2(), () => new TypeError3("y", "z"), () => new (class extends TypeError1 {})("w"));
class Map { v = 7; a: any; constructor(a?: any) { this.a = a; } own() { return "p" + this.v; } }
class Map1 extends Map { b = 1; }
class Map2 extends Map1 { c = 2; constructor() { super("s"); this.c = 3; } }
class Map3 extends Map { d = 4; constructor(...r: any[]) { super(...r); } }
show("Map", () => new Map1("x"), () => new Map2(), () => new Map3("y", "z"), () => new (class extends Map1 {})("w"));
class Set { v = 7; a: any; constructor(a?: any) { this.a = a; } own() { return "p" + this.v; } }
class Set1 extends Set { b = 1; }
class Set2 extends Set1 { c = 2; constructor() { super("s"); this.c = 3; } }
class Set3 extends Set { d = 4; constructor(...r: any[]) { super(...r); } }
show("Set", () => new Set1("x"), () => new Set2(), () => new Set3("y", "z"), () => new (class extends Set1 {})("w"));
class Promise { v = 7; a: any; constructor(a?: any) { this.a = a; } own() { return "p" + this.v; } }
class Promise1 extends Promise { b = 1; }
class Promise2 extends Promise1 { c = 2; constructor() { super("s"); this.c = 3; } }
class Promise3 extends Promise { d = 4; constructor(...r: any[]) { super(...r); } }
show("Promise", () => new Promise1("x"), () => new Promise2(), () => new Promise3("y", "z"), () => new (class extends Promise1 {})("w"));
class URLSearchParams { v = 7; a: any; constructor(a?: any) { this.a = a; } own() { return "p" + this.v; } }
class URLSearchParams1 extends URLSearchParams { b = 1; }
class URLSearchParams2 extends URLSearchParams1 { c = 2; constructor() { super("s"); this.c = 3; } }
class URLSearchParams3 extends URLSearchParams { d = 4; constructor(...r: any[]) { super(...r); } }
show("URLSearchParams", () => new URLSearchParams1("x"), () => new URLSearchParams2(), () => new URLSearchParams3("y", "z"), () => new (class extends URLSearchParams1 {})("w"));
class URL { v = 7; a: any; constructor(a?: any) { this.a = a; } own() { return "p" + this.v; } }
class URL1 extends URL { b = 1; }
class URL2 extends URL1 { c = 2; constructor() { super("s"); this.c = 3; } }
class URL3 extends URL { d = 4; constructor(...r: any[]) { super(...r); } }
show("URL", () => new URL1("x"), () => new URL2(), () => new URL3("y", "z"), () => new (class extends URL1 {})("w"));
class DOMException { v = 7; a: any; constructor(a?: any) { this.a = a; } own() { return "p" + this.v; } }
class DOMException1 extends DOMException { b = 1; }
class DOMException2 extends DOMException1 { c = 2; constructor() { super("s"); this.c = 3; } }
class DOMException3 extends DOMException { d = 4; constructor(...r: any[]) { super(...r); } }
show("DOMException", () => new DOMException1("x"), () => new DOMException2(), () => new DOMException3("y", "z"), () => new (class extends DOMException1 {})("w"));
class Request { v = 7; a: any; constructor(a?: any) { this.a = a; } own() { return "p" + this.v; } }
class Request1 extends Request { b = 1; }
class Request2 extends Request1 { c = 2; constructor() { super("s"); this.c = 3; } }
class Request3 extends Request { d = 4; constructor(...r: any[]) { super(...r); } }
show("Request", () => new Request1("x"), () => new Request2(), () => new Request3("y", "z"), () => new (class extends Request1 {})("w"));
class Response { v = 7; a: any; constructor(a?: any) { this.a = a; } own() { return "p" + this.v; } }
class Response1 extends Response { b = 1; }
class Response2 extends Response1 { c = 2; constructor() { super("s"); this.c = 3; } }
class Response3 extends Response { d = 4; constructor(...r: any[]) { super(...r); } }
show("Response", () => new Response1("x"), () => new Response2(), () => new Response3("y", "z"), () => new (class extends Response1 {})("w"));
class Date { v = 7; a: any; constructor(a?: any) { this.a = a; } own() { return "p" + this.v; } }
class Date1 extends Date { b = 1; }
class Date2 extends Date1 { c = 2; constructor() { super("s"); this.c = 3; } }
class Date3 extends Date { d = 4; constructor(...r: any[]) { super(...r); } }
show("Date", () => new Date1("x"), () => new Date2(), () => new Date3("y", "z"), () => new (class extends Date1 {})("w"));
class Uint8Array { v = 7; a: any; constructor(a?: any) { this.a = a; } own() { return "p" + this.v; } }
class Uint8Array1 extends Uint8Array { b = 1; }
class Uint8Array2 extends Uint8Array1 { c = 2; constructor() { super("s"); this.c = 3; } }
class Uint8Array3 extends Uint8Array { d = 4; constructor(...r: any[]) { super(...r); } }
show("Uint8Array", () => new Uint8Array1("x"), () => new Uint8Array2(), () => new Uint8Array3("y", "z"), () => new (class extends Uint8Array1 {})("w"));
class ArrayBuffer { v = 7; a: any; constructor(a?: any) { this.a = a; } own() { return "p" + this.v; } }
class ArrayBuffer1 extends ArrayBuffer { b = 1; }
class ArrayBuffer2 extends ArrayBuffer1 { c = 2; constructor() { super("s"); this.c = 3; } }
class ArrayBuffer3 extends ArrayBuffer { d = 4; constructor(...r: any[]) { super(...r); } }
show("ArrayBuffer", () => new ArrayBuffer1("x"), () => new ArrayBuffer2(), () => new ArrayBuffer3("y", "z"), () => new (class extends ArrayBuffer1 {})("w"));
class DataView { v = 7; a: any; constructor(a?: any) { this.a = a; } own() { return "p" + this.v; } }
class DataView1 extends DataView { b = 1; }
class DataView2 extends DataView1 { c = 2; constructor() { super("s"); this.c = 3; } }
class DataView3 extends DataView { d = 4; constructor(...r: any[]) { super(...r); } }
show("DataView", () => new DataView1("x"), () => new DataView2(), () => new DataView3("y", "z"), () => new (class extends DataView1 {})("w"));
class Function { v = 7; a: any; constructor(a?: any) { this.a = a; } own() { return "p" + this.v; } }
class Function1 extends Function { b = 1; }
class Function2 extends Function1 { c = 2; constructor() { super("s"); this.c = 3; } }
class Function3 extends Function { d = 4; constructor(...r: any[]) { super(...r); } }
show("Function", () => new Function1("x"), () => new Function2(), () => new Function3("y", "z"), () => new (class extends Function1 {})("w"));
class RegExp { v = 7; a: any; constructor(a?: any) { this.a = a; } own() { return "p" + this.v; } }
class RegExp1 extends RegExp { b = 1; }
class RegExp2 extends RegExp1 { c = 2; constructor() { super("s"); this.c = 3; } }
class RegExp3 extends RegExp { d = 4; constructor(...r: any[]) { super(...r); } }
show("RegExp", () => new RegExp1("x"), () => new RegExp2(), () => new RegExp3("y", "z"), () => new (class extends RegExp1 {})("w"));
class WeakMap { v = 7; a: any; constructor(a?: any) { this.a = a; } own() { return "p" + this.v; } }
class WeakMap1 extends WeakMap { b = 1; }
class WeakMap2 extends WeakMap1 { c = 2; constructor() { super("s"); this.c = 3; } }
class WeakMap3 extends WeakMap { d = 4; constructor(...r: any[]) { super(...r); } }
show("WeakMap", () => new WeakMap1("x"), () => new WeakMap2(), () => new WeakMap3("y", "z"), () => new (class extends WeakMap1 {})("w"));
class EventTarget { v = 7; a: any; constructor(a?: any) { this.a = a; } own() { return "p" + this.v; } }
class EventTarget1 extends EventTarget { b = 1; }
class EventTarget2 extends EventTarget1 { c = 2; constructor() { super("s"); this.c = 3; } }
class EventTarget3 extends EventTarget { d = 4; constructor(...r: any[]) { super(...r); } }
show("EventTarget", () => new EventTarget1("x"), () => new EventTarget2(), () => new EventTarget3("y", "z"), () => new (class extends EventTarget1 {})("w"));
class Boolean { v = 7; a: any; constructor(a?: any) { this.a = a; } own() { return "p" + this.v; } }
class Boolean1 extends Boolean { b = 1; }
class Boolean2 extends Boolean1 { c = 2; constructor() { super("s"); this.c = 3; } }
class Boolean3 extends Boolean { d = 4; constructor(...r: any[]) { super(...r); } }
show("Boolean", () => new Boolean1("x"), () => new Boolean2(), () => new Boolean3("y", "z"), () => new (class extends Boolean1 {})("w"));
class Number { v = 7; a: any; constructor(a?: any) { this.a = a; } own() { return "p" + this.v; } }
class Number1 extends Number { b = 1; }
class Number2 extends Number1 { c = 2; constructor() { super("s"); this.c = 3; } }
class Number3 extends Number { d = 4; constructor(...r: any[]) { super(...r); } }
show("Number", () => new Number1("x"), () => new Number2(), () => new Number3("y", "z"), () => new (class extends Number1 {})("w"));
