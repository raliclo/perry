// The parts of a spelled month and a year, without a day, join to what
// `format` writes: "December 2026", not "December, 2026".
const at = new Date(Date.UTC(2026, 11, 1));
for (const month of ["long", "short", "numeric"] as const) {
  for (const more of [{}, { weekday: "long" }, { day: "numeric" }] as Intl.DateTimeFormatOptions[]) {
    const format = new Intl.DateTimeFormat("en-US", { ...more, month, year: "numeric", timeZone: "UTC" });
    const parts = format.formatToParts(at);
    console.log(format.format(at), "|", parts.map((p) => `${p.type}=${p.value}`).join(";"));
    console.log(parts.map((p) => p.value).join("") === format.format(at));
  }
}
