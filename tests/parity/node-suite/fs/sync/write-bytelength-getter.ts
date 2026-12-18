// fs.writeSync and fs.writeFileSync size a view by a [[Get]] of its
// byteLength, so an own accessor runs as often as node reads it and its
// answer is the length written (#17221).
import * as fs from "node:fs";

const path = `/tmp/perry-write-bytelength-${process.pid}.bin`;

function view(size: number, answer: number, log: string[]): Uint8Array {
  const u = new Uint8Array(size);
  u.fill(65);
  Object.defineProperty(u, "byteLength", {
    get() {
      log.push("get");
      return answer;
    },
  });
  return u;
}

function run(label: string, write: (log: string[]) => unknown): void {
  const log: string[] = [];
  try {
    const result = write(log);
    console.log(label, result, "reads:", log.length, "file:", fs.readFileSync(path).length);
  } catch (e: any) {
    console.log(label, "threw", e.name, e.code, "reads:", log.length);
  }
}

function withFd(write: (fd: number, log: string[]) => unknown): (log: string[]) => unknown {
  return (log) => {
    const fd = fs.openSync(path, "w");
    try {
      return write(fd, log);
    } finally {
      fs.closeSync(fd);
    }
  };
}

run("writeSync", withFd((fd, log) => fs.writeSync(fd, view(4, 2, log))));
run("writeSync offset", withFd((fd, log) => fs.writeSync(fd, view(4, 3, log), 1)));
run("writeSync offset length", withFd((fd, log) => fs.writeSync(fd, view(4, 3, log), 1, 2)));
run("writeSync position", withFd((fd, log) => fs.writeSync(fd, view(4, 3, log), 1, 2, 0)));
run("writeSync options", withFd((fd, log) => fs.writeSync(fd, view(4, 2, log), { offset: 1 })));
run("writeSync options length", withFd((fd, log) => fs.writeSync(fd, view(4, 4, log), { offset: 1, length: 2 })));
run("writeSync range", withFd((fd, log) => fs.writeSync(fd, view(4, 2, log), 0, 3)));
run("writeFileSync", (log) => fs.writeFileSync(path, view(4, 2, log)));
run("writeFileSync options", (log) => fs.writeFileSync(path, view(4, 3, log), { flag: "w" }));
run("writeFileSync zero", (log) => fs.writeFileSync(path, view(4, 0, log)));
run("writeFileSync fd", (log) => {
  const fd = fs.openSync(path, "w");
  try {
    return fs.writeFileSync(fd, view(4, 2, log));
  } finally {
    fs.closeSync(fd);
  }
});

const thrower = new Uint8Array(4);
Object.defineProperty(thrower, "byteLength", {
  get() {
    throw new RangeError("from the getter");
  },
});
try {
  fs.writeFileSync(path, thrower);
  console.log("getter throw: wrote");
} catch (e: any) {
  console.log("getter throw:", e.name, e.message);
}

// The issue's case: the first read transfers the buffer, so the second
// read's transfer throws on the detached buffer.
const moved = new Uint8Array(16);
Object.defineProperty(moved, "byteLength", {
  get() {
    (this.buffer as any).transfer();
    return 16;
  },
});
try {
  fs.writeFileSync(path, moved);
  console.log("transfer: wrote");
} catch (e: any) {
  console.log("transfer:", e.name, e.message);
}

fs.unlinkSync(path);
