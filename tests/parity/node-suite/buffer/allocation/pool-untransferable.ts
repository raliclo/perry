// The Buffer pool is untransferable (node's createPool marks it): every
// transfer path refuses it, and unrelated Buffers in the pool keep their bytes.
import { Buffer, constants } from "node:buffer";
import { isMarkedAsUntransferable, MessageChannel } from "node:worker_threads";

function outcome(fn: () => unknown): string {
  try {
    fn();
    return "ok";
  } catch (error: any) {
    return `${error?.name}:${error?.code ?? ""}:${error?.message}`;
  }
}

const a = Buffer.from("hi");
const b = Buffer.from("there");
const c = Buffer.allocUnsafe(10).fill(7);
console.log("shared pool:", a.buffer === b.buffer, b.buffer === c.buffer, a.buffer.byteLength);
console.log("pool size:", Buffer.poolSize, JSON.stringify(constants));
console.log("marked:", isMarkedAsUntransferable(a.buffer), isMarkedAsUntransferable(Buffer.alloc(4).buffer));

console.log("structuredClone:", outcome(() => structuredClone(a.buffer, { transfer: [a.buffer] })));
console.log("transfer:", outcome(() => a.buffer.transfer()));
console.log("transfer(0):", outcome(() => a.buffer.transfer(0)));
console.log("transferToFixedLength:", outcome(() => a.buffer.transferToFixedLength()));
const channel = new MessageChannel();
console.log("postMessage:", outcome(() => channel.port1.postMessage(a, [a.buffer])));
channel.port1.close();
channel.port2.close();

console.log("detached:", a.buffer.detached, a.buffer.byteLength);
console.log("neighbours:", a.toString(), b.toString(), c.length, c[9]);
console.log("clone without transfer:", structuredClone(a.buffer).byteLength, structuredClone(b).length);

const plain = new ArrayBuffer(8);
new Uint8Array(plain)[0] = 42;
const moved = structuredClone(plain, { transfer: [plain] });
console.log("plain transfer:", plain.detached, plain.byteLength, moved.byteLength, new Uint8Array(moved)[0]);
const plain2 = new ArrayBuffer(4);
console.log("plain .transfer():", plain2.transfer().byteLength, plain2.detached);
const big = Buffer.allocUnsafe(Buffer.poolSize);
console.log("unpooled transfer:", big.buffer === a.buffer, outcome(() => structuredClone(big.buffer, { transfer: [big.buffer] })), big.length);
