// parity-node-argv: --experimental-webstorage --localstorage-file=$TMPDIR/storage_compound_stores.sqlite
// `+=`, `??=`, `||=`, `&&=`, `++` and assignment targets on a Storage area are
// setItem each time.
const keys = ["a", "b", "c"];
for (const [name, area] of [["local", localStorage], ["session", sessionStorage]] as const) {
  const st: Record<string, any> = area as any;
  const show = (label: string, k: string) => console.log(name, label, JSON.stringify(st[k]), JSON.stringify(area.getItem(k)), area.length);
  area.clear();
  st[keys[0]] = 1; st[keys[0]] += 2; show("keyed +=", keys[0]);
  st[keys[0]] += 3; st[keys[0]] += "x"; show("keyed += again", keys[0]);
  st[keys[0]] = 7; st[keys[0]] -= 2; st[keys[0]] *= 3; st[keys[0]]++; show("keyed -= *= ++", keys[0]);
  st[keys[1]] ??= 3; st[keys[1]] ??= 4; show("keyed ??=", keys[1]);
  st[keys[1]] &&= true; show("keyed &&=", keys[1]);
  st[keys[1]] = ""; st[keys[1]] ||= 5; st[keys[1]] ||= 6; show("keyed ||=", keys[1]);
  st.c ??= 1; st.c += 1; st.c += 1; show("named +=", keys[2]);
  st.c &&= 8; st.c ||= 9; st.c--; show("named &&= ||= --", keys[2]);
  for (let i = 0; i < 4; i++) for (const k of keys) st[k] += i;
  for (const k of keys) show("loop", k);
  for (st[keys[0]] of [5, 6]); show("for of", keys[0]);
  [st[keys[0]], st.c] = [1, 2]; show("array pattern", keys[0]); show("array pattern", keys[2]);
  delete st[keys[0]]; st[keys[0]] ??= "back"; show("deleted, then ??=", keys[0]);
  area.clear();
}
