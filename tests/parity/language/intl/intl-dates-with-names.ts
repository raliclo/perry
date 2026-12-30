// A date with a spelled month, a weekday or an era takes the words, the order
// and the separators of the locale, for every set of fields.
const date = new Date(Date.UTC(2026, 2, 5, 14, 7, 9));
const n = "numeric" as const;
const t = "2-digit" as const;
type Opt = Intl.DateTimeFormatOptions;
const dates: Opt[] = [
  { year: n, month: "long" },
  { year: n, month: "short" },
  { year: t, month: "narrow" },
  { month: "long" },
  { month: "short" },
  { month: "narrow" },
  { month: "long", day: n },
  { month: "short", day: t },
  { year: n, month: "short", day: n },
  { year: n, month: "long", day: n, weekday: "long" },
  { year: n, month: n, day: n, weekday: "short" },
  { month: n, day: n, weekday: "short" },
  { month: "short", weekday: "short" },
  { day: n, weekday: "long" },
  { year: n, weekday: "short" },
  { weekday: "long" },
  { weekday: "narrow" },
  { year: n, day: n },
  { year: n, era: "short" },
  { year: n, month: "long", day: n, era: "long" },
];
const times: Opt[] = [
  { month: "long", day: n, hour: n, minute: t },
  { month: "short", day: n, hour: n },
  { year: n, month: "long", day: n, weekday: "long", hour: n, minute: t },
  { year: n, month: n, day: n, weekday: "short", hour: t, minute: t, second: t },
  { weekday: "short", hour: n, minute: t },
  { weekday: "long", hour: n },
];
const locales = [
  "en-US", "en-GB", "en-CA", "zh-TW", "zh-HK", "zh-CN", "ja-JP", "ko-KR", "de-DE",
  "de-AT", "fr-FR", "fr-CA", "es-ES", "es-MX", "pt-BR", "pt-PT", "it-IT", "nl-NL",
  "da-DK", "sv-SE", "fi-FI", "pl-PL", "cs-CZ", "ru-RU", "uk-UA", "hu-HU", "tr-TR",
  "el-GR", "he-IL", "ar-EG", "hi-IN", "vi-VN", "id-ID",
];
for (const locale of locales) {
  const format = (options: Opt) => new Intl.DateTimeFormat(locale, { ...options, timeZone: "UTC" });
  for (const options of [...dates, ...times]) {
    const f = format(options);
    const text = f.format(date);
    const parts = f.formatToParts(date);
    const joined = parts.map((part) => part.value).join("");
    console.log(locale, JSON.stringify(options), text, joined === text, parts.map((part) => part.type).join());
  }
  const later = new Date(date.getTime() + 2 * 3600_000);
  for (const options of [times[2], times[3], times[4]]) {
    console.log(locale, "range", format(options).formatRange(date, later));
  }
  console.log(locale, date.toLocaleDateString(locale, { timeZone: "UTC", year: n, month: "long" }));
}
// Ranges take the digits or names of CLDR's interval patterns, also where a single
// date spells the month or the weekday in another way.
const next = new Date(Date.UTC(2026, 3, 9));
const later = new Date(date.getTime() + 2 * 3600_000);
const ranges: Opt[] = [
  { month: "short", day: n, hour: n, minute: t },
  { year: n, month: "short", day: n, hour: n, minute: t },
  { month: "short", day: n, weekday: "short", hour: n, minute: t },
  { month: "short", day: t },
  { month: "short", day: n, weekday: "long" },
  { month: "long", day: n, weekday: "short" },
  { year: n, month: "short", day: n, weekday: "long" },
  { year: n, month: "long", day: n, weekday: "long" },
];
for (const locale of ["sk", "pt-PT", "he", "bg", "ja", "zh-TW", "de", "en-US"]) {
  for (const options of ranges) {
    const f = new Intl.DateTimeFormat(locale, { ...options, timeZone: "UTC" });
    console.log(locale, JSON.stringify(options), f.formatRange(date, options.hour ? later : next));
  }
}
// A locale whose months have no names in the data of the program.
for (const options of [{ month: "short" }, { year: n, month: "short" }] as Opt[]) {
  console.log("asa", new Intl.DateTimeFormat("asa", { ...options, timeZone: "UTC" }).format(date));
}
