// `+=`, `??=`, `||=`, `&&=`, `++` and assignment targets on process.env write a
// string to the environment each time.
import { execFileSync } from "node:child_process";
const windows = process.platform === "win32";
function child(name: string): string {
  try {
    const out = windows
      ? execFileSync("cmd", ["/d", "/c", "echo", `%${name}%`])
      : execFileSync("printenv", [name], { stdio: ["ignore", "pipe", "ignore"] });
    const text = out.toString().trim();
    return text === `%${name}%` ? "(unset)" : text;
  } catch {
    return "(unset)";
  }
}
const env: Record<string, any> = process.env as any;
const keys = ["CMP_A", "CMP_B", "CMP_C"];
const show = (label: string, k: string) => console.log(label, JSON.stringify(process.env[k]), child(k));
for (const k of keys) delete env[k];

env[keys[0]] = 1; env[keys[0]] += 2; show("keyed +=", keys[0]);
env[keys[0]] += 3; env[keys[0]] += "x"; show("keyed += again", keys[0]);
env[keys[0]] = 7; env[keys[0]] -= 2; env[keys[0]] *= 3; show("keyed -= *=", keys[0]);
env[keys[0]]++; env[keys[0]]++; show("keyed ++", keys[0]);
env[keys[1]] ??= 3; show("keyed ??=", keys[1]);
env[keys[1]] ??= 4; show("keyed ??= kept", keys[1]);
env[keys[1]] &&= true; show("keyed &&=", keys[1]);
env[keys[1]] &&= null; show("keyed &&= again", keys[1]);
env[keys[1]] = ""; env[keys[1]] ||= 5; env[keys[1]] ||= 6; show("keyed ||=", keys[1]);
env[keys[1]] = undefined; show("keyed undefined", keys[1]);
env.CMP_C ??= 1; env.CMP_C += 1; env.CMP_C += 1; show("named +=", keys[2]);
env.CMP_C &&= 8; env.CMP_C ||= 9; env.CMP_C--; show("named &&= ||= --", keys[2]);
for (let i = 0; i < 4; i++) for (const k of keys) env[k] += i;
for (const k of keys) show("loop", k);
for (env[keys[0]] of [5, 6]); show("for of", keys[0]);
for (env[keys[0]] in { p: 1, q: 2 }); show("for in", keys[0]);
[env[keys[0]], env.CMP_C] = [1, 2]; show("array pattern", keys[0]); show("array pattern", keys[2]);
console.log(typeof (env[keys[0]] += 1), typeof (env[keys[0]] = 4), typeof env[keys[0]]);
for (const k of keys) delete env[k];
env[keys[0]] ??= "back"; show("deleted, then ??=", keys[0]);
delete env[keys[0]];
