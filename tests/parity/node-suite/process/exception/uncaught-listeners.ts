// What an uncaught error is handed to, and in which order: the monitor
// listeners, then the capture callback, an auxiliary callback, or the
// 'uncaughtException' listeners. Every error here comes from a timer or a
// rejection; each role runs in a child process of its own.
import { spawnSync } from "node:child_process";

const marker = "__uncaught_listeners_child__";
const at = process.argv.indexOf(marker);
const late = (value: unknown, ms = 1) => setTimeout(() => { throw value; }, ms);
const log = (...parts: unknown[]) => console.log(...parts);
const text = (e: any) => (e instanceof Error ? e.message : String(e));
const listen = () =>
  process.on("uncaughtException", (e: any, origin: any) => log("listener", text(e), origin));
const monitor = () =>
  process.on("uncaughtExceptionMonitor", (e: any, origin: any) => log("monitor", text(e), origin));
const proc = process as any;
class Seen { value: any = 1; }
const seen = [new Seen(), new Seen(), new Seen()];
const missing: any = at < -1 ? {} : undefined;

const roles: Record<string, () => void> = {
  origin() { listen(); late(new Error("x")); late("text", 2); late(undefined, 3); },
  "origin of a rejection"() { listen(); Promise.reject(new Error("x")); },
  "two listeners"() {
    listen();
    process.on("uncaughtException", (e: any, origin: any) => log("second", text(e), origin));
    late(new Error("x"));
  },
  "two listeners, collecting"() {
    const churn = () => { let a: any[] = []; for (let i = 0; i < 200000; i++) a.push({ i }); return a.length; };
    process.on("uncaughtException", (e: any) => log("first", text(e), churn()));
    process.on("uncaughtException", (e: any, origin: any) => log("second", text(e), origin, churn()));
    late(new Error("x"));
  },
  monitor() { monitor(); late(new Error("x")); },
  "monitor and listener"() { monitor(); listen(); late(new Error("x")); },
  "monitor of a rejection"() { monitor(); Promise.reject(new Error("x")); },
  "what the callbacks store"() {
    process.on("uncaughtExceptionMonitor", (e: any) => { seen[0].value = "monitor " + e.name; });
    process.on("uncaughtException", (e: any) => { seen[1].value = "listener " + e.name; });
    setTimeout(() => {
      process.setUncaughtExceptionCaptureCallback((e: any) => { seen[2].value = "capture " + e.name; });
      setTimeout(() => missing.x, 1);
    }, 5);
    setTimeout(() => missing.x, 1);
    process.on("exit", () => { for (const s of seen) log(s.value + 1); });
  },
  "monitor throws"() {
    process.on("uncaughtExceptionMonitor", () => { throw new Error("from the monitor"); });
    listen();
    late(new Error("x"));
  },
  capture() {
    monitor();
    listen();
    process.setUncaughtExceptionCaptureCallback((...args: any[]) => log("capture", text(args[0]), args.length));
    log(process.hasUncaughtExceptionCaptureCallback());
    late(new Error("x"));
    Promise.reject(new Error("rejected"));
  },
  "capture cleared"() {
    process.setUncaughtExceptionCaptureCallback(() => log("capture"));
    process.setUncaughtExceptionCaptureCallback(null);
    log(process.hasUncaughtExceptionCaptureCallback());
    listen();
    late(new Error("x"));
  },
  "capture alone"() {
    process.setUncaughtExceptionCaptureCallback((e: any) => log("capture", text(e)));
    late(new Error("x"));
    late(new Error("y"), 3);
  },
  "capture throws"() {
    process.setUncaughtExceptionCaptureCallback(() => { throw new Error("from the callback"); });
    late(new Error("x"));
  },
  "capture twice"() {
    process.setUncaughtExceptionCaptureCallback(() => {});
    try {
      process.setUncaughtExceptionCaptureCallback(() => {});
    } catch (e: any) {
      log(e.name, e.code);
    }
    for (const bad of [undefined, 1, {}]) {
      try {
        process.setUncaughtExceptionCaptureCallback(bad as any);
      } catch (e: any) {
        log(e.name, e.code);
      }
    }
  },
  auxiliary() {
    listen();
    proc.addUncaughtExceptionCaptureCallback((e: any) => { log("older", text(e)); return true; });
    proc.addUncaughtExceptionCaptureCallback((e: any) => { log("newer", text(e)); return text(e) === "y"; });
    log(process.hasUncaughtExceptionCaptureCallback());
    late(new Error("x"));
    late(new Error("y"), 3);
  },
  "auxiliary declines"() {
    listen();
    proc.addUncaughtExceptionCaptureCallback((e: any) => { log("auxiliary", text(e)); return 1; });
    late(new Error("x"));
  },
  "rejection listener throws"() {
    listen();
    process.on("unhandledRejection", () => { throw new Error("from the listener"); });
    Promise.reject(new Error("x"));
  },
  "rejection listener throws alone"() {
    process.on("unhandledRejection", () => { throw new Error("from the listener"); });
    Promise.reject(new Error("x"));
  },
  "listener throws"() {
    process.on("uncaughtException", () => { log("listener"); throw new Error("again"); });
    late(new Error("x"));
  },
};

if (at >= 0) {
  process.on("exit", (code) => log("exit", code));
  roles[process.argv[at + 1]]();
} else {
  const script = process.argv[1];
  const self = typeof script === "string" && script.endsWith(".ts") ? [script] : [];
  for (const role of Object.keys(roles)) {
    const child = spawnSync(process.execPath, [...self, marker, role], { encoding: "utf8" });
    console.log(`${role}: status=${child.status}\n${child.stdout}`);
  }
}
