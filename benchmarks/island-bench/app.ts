// Island benchmark app: a tiny weight x price calculator.
// The same file is compiled by Perry (--target web-legacy, React passed in as
// the module global `R`) and bundled for the browser's JS engine (React put on
// globalThis.R first). No JSX: every element is an R.createElement call.

declare const R: any;

// "12.345" with scale 3 -> 12345n. Returns null for anything that is not a
// plain non-negative decimal with at most `scale` fraction digits.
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

// weight (scale 3) x price (scale 2) = scale 5; round half up to cents.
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

function App() {
  const weightState = R.useState("");
  const weight: string = weightState[0];
  const setWeight = weightState[1];
  const priceState = R.useState("");
  const price: string = priceState[0];
  const setPrice = priceState[1];
  const linesState = R.useState([]);
  const lines: any[] = linesState[0];
  const setLines = linesState[1];
  const nextIdState = R.useState(1);
  const nextId: number = nextIdState[0];
  const setNextId = nextIdState[1];

  const amount = lineCents(weight, price);
  let total = 0n;
  for (let i = 0; i < lines.length; i++) total = total + lines[i].cents;
  const totalText = formatCents(total);

  R.useEffect(() => {
    document.title = "Total " + totalText;
  }, [totalText]);

  const add = () => {
    if (amount <= 0n) return;
    setLines(lines.concat([{ id: nextId, cents: amount }]));
    setNextId(nextId + 1);
  };

  const items: any[] = [];
  for (let i = 0; i < lines.length; i++) {
    const line = lines[i];
    const id: number = line.id;
    items.push(
      R.createElement(
        "li",
        { key: "line-" + id, id: "line-" + id },
        R.createElement("span", { className: "amount" }, formatCents(line.cents)),
        R.createElement(
          "button",
          {
            className: "delete",
            onClick: () => setLines(lines.filter((x: any) => x.id !== id)),
          },
          "delete",
        ),
      ),
    );
  }

  return R.createElement(
    "div",
    { className: "calc" },
    R.createElement("input", {
      id: "weight",
      value: weight,
      onChange: (e: any) => setWeight(e.target.value),
    }),
    R.createElement("input", {
      id: "price",
      value: price,
      onChange: (e: any) => setPrice(e.target.value),
    }),
    R.createElement("p", { id: "line-amount" }, formatCents(amount)),
    R.createElement("button", { id: "add", disabled: !(amount > 0n), onClick: add }, "add"),
    R.createElement("ul", { id: "lines" }, items),
    R.createElement("p", { id: "total" }, totalText),
  );
}

const host = document.createElement("div");
host.id = "root";
document.body.appendChild(host);
R.createRoot(host).render(R.createElement(App, null));
