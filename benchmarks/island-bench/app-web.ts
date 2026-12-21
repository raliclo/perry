// Island benchmark app for `--target web`: the same UI and decimal math as
// app.ts, but React is reached only through `declare function` imports (the
// page's __ffiImports, see src/web-shim.mjs). On `web` a page object is an
// opaque handle: its properties (R.useState, state[0]) cannot be read, a page
// array cannot be indexed, and a bigint cannot cross. So state tuples stay on
// the page (h_get/h_set), the line list lives in the program and React holds
// only a version number, and children lists are page arrays built with
// h_list/h_push (a program array holding handles would cross as JSON).
// The web twin runs this same file with the same shims on globalThis.

declare function h_el(type: any, props: any, a?: any, b?: any, c?: any, d?: any, e?: any, f?: any): any;
declare function h_list(): any;
declare function h_push(list: any, item: any): void;
declare function h_state(init: any): any;
declare function h_get(state: any): any;
declare function h_set(state: any, value: any): void;
declare function h_effect(fn: any, dep: string): void;
declare function h_title(text: string): void;
declare function h_value(event: any): string;
declare function h_mount(app: any): void;

function parseDecimal(text: string, scale: number): bigint | null {
  const s = text.trim();
  if (s.length === 0) return null;
  let whole = "";
  let frac = "";
  let seenDot = false;
  for (let i = 0; i < s.length; i++) {
    const c = s.charAt(i);
    if (c === ".") {
      if (seenDot) return null;
      seenDot = true;
    } else if (c >= "0" && c <= "9") {
      if (seenDot) frac += c;
      else whole += c;
    } else {
      return null;
    }
  }
  if (whole.length === 0 && frac.length === 0) return null;
  if (frac.length > scale) return null;
  while (frac.length < scale) frac += "0";
  return BigInt((whole.length === 0 ? "0" : whole) + frac);
}

function lineCents(weight: string, price: string): bigint {
  const w = parseDecimal(weight, 3);
  const p = parseDecimal(price, 2);
  if (w === null || p === null) return 0n;
  return (w * p + 500n) / 1000n;
}

function formatCents(cents: bigint): string {
  const whole = cents / 100n;
  const rest = cents % 100n;
  return whole.toString() + "." + (rest < 10n ? "0" : "") + rest.toString();
}

let lines: { id: number; cents: bigint }[] = [];

function App() {
  const weightState = h_state("");
  const weight: string = h_get(weightState);
  const priceState = h_state("");
  const price: string = h_get(priceState);
  const versionState = h_state(0);
  const version: number = h_get(versionState);
  const nextIdState = h_state(1);
  const nextId: number = h_get(nextIdState);

  const amount = lineCents(weight, price);
  let total = 0n;
  for (let i = 0; i < lines.length; i++) total = total + lines[i].cents;
  const totalText = formatCents(total);

  h_effect(() => {
    h_title("Total " + totalText);
  }, totalText);

  const add = () => {
    if (amount <= 0n) return;
    lines = lines.concat([{ id: nextId, cents: amount }]);
    h_set(nextIdState, nextId + 1);
    h_set(versionState, version + 1);
  };

  const items = h_list();
  for (let i = 0; i < lines.length; i++) {
    const line = lines[i];
    const id: number = line.id;
    h_push(
      items,
      h_el(
        "li",
        { key: "line-" + id, id: "line-" + id },
        h_el("span", { className: "amount" }, formatCents(line.cents)),
        h_el(
          "button",
          {
            className: "delete",
            onClick: () => {
              lines = lines.filter((x) => x.id !== id);
              h_set(versionState, version + 1);
            },
          },
          "delete",
        ),
      ),
    );
  }

  return h_el(
    "div",
    { className: "calc" },
    h_el("input", { id: "weight", value: weight, onChange: (e: any) => h_set(weightState, h_value(e)) }),
    h_el("input", { id: "price", value: price, onChange: (e: any) => h_set(priceState, h_value(e)) }),
    h_el("p", { id: "line-amount" }, formatCents(amount)),
    h_el("button", { id: "add", disabled: !(amount > 0n), onClick: add }, "add"),
    h_el("ul", { id: "lines" }, items),
    h_el("p", { id: "total" }, totalText),
  );
}

h_mount(App);
