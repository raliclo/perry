const mode = process.argv[2], N = Number(process.argv[3]);
const lines: string[] = []; for (let i = 0; i < 64; i++) lines.push("  export KEY_" + i + ' = "value' + i + '" # note');
const recs: string[] = []; for (let i = 0; i < 64; i++) recs.push((i % 2 ? "record_" : "!bad_") + i);
const big = /^(\s*)(?:(export)\s+)?([\w.-]+)(\s*)=(\s*)(?:(')([^']*)(')|(")([^"]*)(")|(`)([^`]*)(`)|([^#\r\n]*))(\s*)(?:#(.*))?$/;
const rec = /^[a-z]+_[0-9]+$/, a = /a/, a1 = /(a)/, a4 = /(a)(b)(c)(d)/, a0 = /abcd/, named = /(?<x>a)/, g = /a/g, y = /a/y, miss = /z/, named4 = /(?<w>a)(?<x>b)(?<y>c)(?<z>d)/;
let h = 0;
switch (mode) {
  case "loop": for (let i = 0; i < N; i++) h = (h + recs[i & 63].length) | 0; break;
  case "test_rec": for (let i = 0; i < N; i++) if (rec.test(recs[i & 63])) h++; break;
  case "test_a": for (let i = 0; i < N; i++) if (a.test("abcd")) h++; break;
  case "test_miss": for (let i = 0; i < N; i++) if (miss.test("abcd")) h++; break;
  case "test_g": for (let i = 0; i < N; i++) if (g.test("abcd")) h++; break;
  case "test_y": for (let i = 0; i < N; i++) if (y.test("abcd")) h++; break;
  case "exec_miss": for (let i = 0; i < N; i++) if (miss.exec("abcd") === null) h++; break;
  case "exec0": for (let i = 0; i < N; i++) { const m = a0.exec("abcd"); if (m) h += m.length; } break;
  case "exec1": for (let i = 0; i < N; i++) { const m = a1.exec("abcd"); if (m) h += m.length; } break;
  case "exec4": for (let i = 0; i < N; i++) { const m = a4.exec("abcd"); if (m) h += m.length; } break;
  case "exec_named": for (let i = 0; i < N; i++) { const m = named.exec("abcd"); if (m) h += m.length; } break;
  case "exec_named4": for (let i = 0; i < N; i++) { const m = named4.exec("abcd"); if (m) h += m.length; } break;
  case "exec_big": for (let i = 0; i < N; i++) { const m = big.exec(lines[i & 63]); if (m) h += m.length; } break;
  case "match4": for (let i = 0; i < N; i++) { const m = "abcd".match(a4); if (m) h += m.length; } break;
}
console.log(mode, h);
