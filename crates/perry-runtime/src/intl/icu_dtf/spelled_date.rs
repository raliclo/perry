//! A Gregorian date with a spelled month, a weekday or an era, or with a year
//! and a day alone, on the pattern ICU's `DateTimePatternGenerator` picks from
//! the locale's CLDR `availableFormats` and date styles: of the listed skeletons
//! the closest one wins, a field it lacks is appended, and each field takes the
//! width asked for. Dates of digits are in [`super::numeric_date`].

use super::kept::{self, Again, Kept, Key};
use super::numeric_date::{date_chain, walk};
use super::*;
use crate::intl::cldr::INTERVALS;
use std::rc::Rc;

/// The fields in ICU's order.
const ERA: usize = 0;
const YEAR: usize = 1;
const MONTH: usize = 2;
const WEEKDAY: usize = 3;
const DAY: usize = 4;
const HOUR: usize = 5;
/// A 12-hour clock, which ICU tells from a 24-hour one by its day period.
const PERIOD: usize = 8;
const FIELDS: usize = 9;

/// A field as it is written: its letter and width, 0 for an absent one.
type Written = [(char, usize); FIELDS];

/// ICU's numbers of `short`, `long` and `narrow` fields, below 0 so that a name
/// is far from digits; standalone letters are `DELTA` away.
const NUMERIC: i32 = 0x100;
const SHORT: i32 = -0x103;
const LONG: i32 = -0x104;
const NARROW: i32 = -0x101;
const DELTA: i32 = 0x10;

/// Field, number and the width in a base skeleton, or `None` for a letter that
/// no date format here has.
fn field_type(letter: char, width: usize) -> Option<(usize, i32, usize)> {
    let name = match width {
        0..=3 => (SHORT, 3),
        4 => (LONG, 4),
        _ => (NARROW, 5),
    };
    let digits = |field, delta| Some((field, NUMERIC + delta + width as i32, 1));
    match letter {
        'G' => Some((ERA, name.0, name.1)),
        'y' => digits(YEAR, 0),
        'M' if width < 3 => digits(MONTH, 0),
        'L' if width < 3 => digits(MONTH, DELTA),
        'M' => Some((MONTH, name.0, name.1)),
        'L' => Some((MONTH, name.0 - DELTA, name.1)),
        'c' if width < 3 => digits(WEEKDAY, 2 * DELTA),
        'E' => Some((WEEKDAY, name.0, name.1)),
        'c' => Some((WEEKDAY, name.0 - 2 * DELTA, name.1)),
        'd' => digits(DAY, 0),
        'h' => digits(HOUR, 0),
        'K' => digits(HOUR, DELTA),
        'H' => digits(HOUR, 10 * DELTA),
        'k' => digits(HOUR, 11 * DELTA),
        'm' => digits(HOUR + 1, 0),
        's' => digits(HOUR + 2, 0),
        _ => None,
    }
}

#[derive(Clone)]
struct Skeleton {
    written: Written,
    types: [i32; FIELDS],
    base: String,
}

impl Skeleton {
    /// The fields of a skeleton or pattern. `a` and `B` do not count.
    fn of(pattern: &str) -> Option<Self> {
        let mut skeleton = Self {
            written: [('\0', 0); FIELDS],
            types: [0; FIELDS],
            base: String::new(),
        };
        let mut bases = [('\0', 0); FIELDS];
        let mut known = true;
        walk_letters(pattern, |letter, width| {
            if matches!(letter, 'a' | 'B') {
                return;
            }
            match field_type(letter, width) {
                Some((field, number, base)) => {
                    skeleton.written[field] = (letter, width);
                    skeleton.types[field] = number;
                    bases[field] = (letter, base);
                    if matches!(letter, 'h' | 'K') {
                        skeleton.types[PERIOD] = SHORT;
                    }
                }
                None => known = false,
            }
        });
        for (letter, width) in bases {
            skeleton.base.extend(std::iter::repeat_n(letter, width));
        }
        known.then_some(skeleton)
    }

    fn mask(&self) -> usize {
        (0..FIELDS)
            .filter(|&field| self.types[field] != 0)
            .fold(0, |mask, field| mask | 1 << field)
    }
}

fn walk_letters(pattern: &str, mut run: impl FnMut(char, usize)) {
    walk(pattern, |field, letter, width| {
        if field.is_some() {
            run(letter, width);
        }
    });
}

struct Entry {
    skeleton: Skeleton,
    pattern: &'static str,
    /// From `availableFormats`, which names its skeleton.
    listed: bool,
}

/// The patterns of a locale in the order ICU reads them.
struct Patterns {
    entries: Vec<Entry>,
    chain: Vec<String>,
}

impl Patterns {
    fn of(chain: Vec<String>) -> Self {
        let mut all = Self {
            entries: Vec::new(),
            chain,
        };
        for field in ["G", "y", "M", "E", "d"] {
            all.add(None, field, false);
        }
        for length in ["full", "long", "medium", "short"] {
            if let Some(style) = INTERVALS.get(&all.chain, &format!("dateFormat/{length}")) {
                all.add(None, style, false);
            }
        }
        let mut seen = Vec::new();
        for at in 0..all.chain.len() {
            let locale = all.chain[at].clone();
            for (key, pattern) in INTERVALS.entries(&locale) {
                let Some(skeleton) = key.strip_prefix("available/") else {
                    continue;
                };
                let first = !seen.contains(&skeleton);
                if first {
                    seen.push(skeleton);
                }
                all.add(Some(skeleton), pattern, first);
            }
        }
        // ICU keeps the entries by the first letter of the base skeleton.
        all.entries
            .sort_by_key(|entry| entry.skeleton.base.chars().next());
        all
    }

    /// ICU's `addPatternWithSkeleton`: a listed pattern replaces one that a style
    /// gave the same skeleton; otherwise the first one read stays.
    fn add(&mut self, skeleton: Option<&str>, pattern: &'static str, first: bool) {
        let listed = skeleton.is_some();
        let Some(skeleton) = Skeleton::of(skeleton.unwrap_or(pattern)) else {
            return;
        };
        let same_base = |entry: &&Entry| entry.skeleton.base == skeleton.base;
        if !first
            && let Some(other) = self.entries.iter().find(same_base)
            && (!other.listed || listed)
        {
            return;
        }
        let entry = Entry {
            skeleton,
            pattern,
            listed,
        };
        match self
            .entries
            .iter_mut()
            .find(|other| other.skeleton.written == entry.skeleton.written)
        {
            Some(other) if first && !other.listed => *other = entry,
            Some(_) => {}
            None => self.entries.push(entry),
        }
    }

    /// The entry closest to the fields of `wanted` in `mask`, and the mask of the
    /// fields it lacks.
    fn closest(&self, wanted: &Skeleton, mask: usize) -> Option<(&Entry, usize)> {
        const EXTRA: i32 = 0x10000;
        const MISSING: i32 = 0x1000;
        let mut best: Option<(i32, usize, &Entry)> = None;
        for entry in &self.entries {
            let (mut distance, mut missing) = (0, 0);
            for field in 0..FIELDS {
                let want = match mask >> field & 1 {
                    1 => wanted.types[field],
                    _ => 0,
                };
                let own = entry.skeleton.types[field];
                distance += match (want, own) {
                    _ if want == own => 0,
                    (0, _) => EXTRA,
                    (_, 0) => {
                        missing |= 1 << field;
                        MISSING
                    }
                    _ => (want - own).abs(),
                };
            }
            if best.is_none_or(|(least, lacks, _)| {
                distance < least || distance == least && lacks < missing
            }) {
                best = Some((distance, missing, entry));
            }
        }
        best.map(|(_, missing, entry)| (entry, missing))
    }

    /// The pattern of all fields of `wanted`.
    fn pattern(&self, wanted: &Skeleton) -> Option<String> {
        let mut mask = wanted.mask();
        let mut pattern: Option<String> = None;
        while mask != 0 {
            let (entry, missing) = self.closest(wanted, mask)?;
            let found = mask & !missing;
            if found == 0 {
                return None;
            }
            let piece = adjusted(entry, wanted);
            pattern = Some(match pattern {
                None => piece,
                Some(before) => self.appended(&before, &piece, found)?,
            });
            mask = missing;
        }
        pattern
    }

    /// `before` with `piece` in the form CLDR's `appendItems` has for its last
    /// field (`{0} {1}`, or with the field's name `{0} ({2}: {1})`).
    fn appended(&self, before: &str, piece: &str, found: usize) -> Option<String> {
        let field = match found.ilog2() as usize {
            ERA => "Era",
            YEAR => "Year",
            MONTH => "Month",
            WEEKDAY => "Day-Of-Week",
            DAY => "Day",
            _ => return None,
        };
        let get = |key: String| INTERVALS.get(&self.chain, &key);
        let form = get(format!("append/{field}"))?;
        let name = match form.contains("{2}") {
            true => get(format!("append/name/{field}"))?.replace('\'', "''"),
            false => String::new(),
        };
        // The pieces hold no braces.
        let form = form.replace("{2}", &format!("'{name}'"));
        Some(form.replace("{0}", before).replace("{1}", piece))
    }
}

/// ICU's `adjustFieldTypes`: every field of the pattern takes the width asked for,
/// but the pattern keeps its own where the skeleton has that width already, and
/// where one of the two is digits and the other a name (zh `y年M月` for `yMMM`).
fn adjusted(entry: &Entry, wanted: &Skeleton) -> String {
    let mut out = String::new();
    walk(entry.pattern, |field, letter, width| {
        let known = field.and_then(|_| field_type(letter, width));
        let Some((field, own, _)) = known.filter(|(field, ..)| wanted.types[*field] != 0) else {
            out.extend(std::iter::repeat_n(letter, width));
            return;
        };
        let (_, asked) = wanted.written[field];
        let listed = entry.skeleton.types[field];
        let keep = field > HOUR
            || entry.listed
                && (entry.skeleton.written[field].1 == asked || (own > 0) != (listed > 0));
        let width = if keep { width } else { asked };
        out.extend(std::iter::repeat_n(letter, width));
    });
    out
}

/// The options of a date, each an ECMA-402 value.
#[derive(Clone, Copy, Default)]
pub(crate) struct SpelledDate<'a> {
    pub era: Option<&'a str>,
    pub year: Option<&'a str>,
    pub month: Option<&'a str>,
    pub weekday: Option<&'a str>,
    pub day: Option<&'a str>,
}

impl SpelledDate<'_> {
    /// Whether the date is not one of digits that [`super::numeric_date`] writes.
    pub(crate) fn is_spelled(&self) -> bool {
        let names = matches!(self.month, Some("short" | "long" | "narrow"));
        let split = self.year.is_some() && self.day.is_some() && self.month.is_none();
        names || split || self.weekday.is_some() || self.era.is_some()
    }

    fn widths(&self) -> [usize; HOUR] {
        [self.era, self.year, self.month, self.weekday, self.day].map(|option| match option {
            None => 0,
            Some("numeric") => 1,
            Some("2-digit") => 2,
            Some("long") => 4,
            Some("narrow") => 5,
            Some(_) => 3,
        })
    }

    fn skeleton(&self) -> String {
        "GyMEd"
            .chars()
            .zip(self.widths())
            .flat_map(|(letter, width)| std::iter::repeat_n(letter, width))
            .collect()
    }

    fn key(&self, locale: &str, again: Again) -> Key {
        let [era, year, month, weekday, day] = self.widths();
        Key {
            locale: locale.to_string(),
            widths: [year, month, day],
            names: [era, weekday],
            time: None,
            again,
        }
    }

    /// The CLDR length of the pattern that joins this date and a time.
    fn joint_length(&self) -> &'static str {
        match (self.month, self.weekday) {
            (Some("long"), Some(_)) => "Full",
            (Some("long"), None) => "Long",
            (Some("short"), _) => "Medium",
            _ => "",
        }
    }
}

/// The parts of a Gregorian date with names. `None` in another calendar, and in
/// a locale without names.
pub(crate) fn format_spelled_date_parts(
    locale: &str,
    date: (i32, u8, u8),
    options: &SpelledDate,
) -> Option<Vec<(&'static str, String)>> {
    let kept = kept_date(locale, options, Again::No)?;
    date_parts(&kept, date)
}

/// [`format_spelled_date_parts`] beside the times of a range, `joined` when an
/// interval pattern writes them: the fields of the first pattern pick another
/// one (ja `3月5日`, but `3/5` in a range, as `Md` is `M/d`).
pub(crate) fn format_ranged_spelled_date_parts(
    locale: &str,
    date: (i32, u8, u8),
    options: &SpelledDate,
    joined: bool,
) -> Option<Vec<(&'static str, String)>> {
    let again = match joined {
        true => Again::Joined,
        false => Again::Alone,
    };
    let kept = kept_date(locale, options, again)?;
    date_parts(&kept, date)
}

/// Whether the pattern of the date has a standalone weekday (pt-PT
/// `ccc, d 'de' MMMM`).
pub(crate) fn has_standalone_weekday(locale: &str, options: &SpelledDate) -> bool {
    kept_date(locale, options, Again::No).is_some_and(|kept| kept.standalone_weekday)
}

/// Whether ICU4X has names for the locale. Without them a month is `M12`.
fn has_names(locale: &str) -> Option<()> {
    let kept = Kept::new(prefs(locale, None, None)?, "LLLL", None)?;
    let parts = kept.parts((2026, 12, 1), Time::start_of_day())?;
    let nameless = parts.iter().any(|(_, value)| is_month_code(value));
    (!nameless).then_some(())
}

/// `M12`, what ICU4X writes for a month without a name.
pub(super) fn is_month_code(value: &str) -> bool {
    value
        .strip_prefix('M')
        .is_some_and(|code| code.len() == 2 && code.bytes().all(|b| b.is_ascii_digit()))
}

fn kept_date(locale: &str, options: &SpelledDate, again: Again) -> Option<Rc<Kept>> {
    kept::pattern(options.key(locale, again), |_| {
        if default_calendar(locale)? != "gregory" {
            return None;
        }
        has_names(locale)?;
        let id: Locale = locale.parse().ok()?;
        let wanted = Skeleton::of(&options.skeleton())?;
        let patterns = Patterns::of(date_chain(&id));
        let mut pattern = patterns.pattern(&wanted)?;
        if again != Again::No {
            let mut fields = String::new();
            walk_letters(&pattern, |letter, width| {
                let digits = letter == 'd' || letter == 'M' && width < 3;
                let width = match again == Again::Alone && digits {
                    true => 1,
                    false => width,
                };
                fields.extend(std::iter::repeat_n(letter, width));
            });
            pattern = patterns.pattern(&Skeleton::of(&fields)?)?;
        }
        Kept::new(prefs(locale, None, None)?, &pattern, None)
    })
}

fn date_parts(kept: &Kept, date: (i32, u8, u8)) -> Option<Vec<(&'static str, String)>> {
    let mut parts = kept.parts(date, Time::start_of_day())?;
    for (_, value) in parts.iter_mut() {
        *value = normalize(value);
    }
    Some(parts)
}

/// A date with names and the time of `req`, joined as ICU joins them: by the
/// length of the month's name (en `March 5, 2026 at 2:07 PM`, `Mar 5, 2:07 PM`).
pub(crate) fn format_spelled_date_time_parts(
    req: &NumericTimeReq,
    options: &SpelledDate,
) -> Option<Vec<(&'static str, String)>> {
    if let Some(parts) = weekday_time_parts(req, options) {
        return Some(parts);
    }
    let time = format_numeric_time_parts(req)?;
    let date = format_spelled_date_parts(req.locale, (req.year, req.month, req.day), options)?;
    numeric_time::glue(req.locale, options.joint_length(), date, time)
}

/// A weekday and a time without another field, where CLDR lists them together
/// (de `E, HH:mm`, ja `H:mm (E)`). ICU has no such pattern with a zone.
fn weekday_time_parts(
    req: &NumericTimeReq,
    options: &SpelledDate,
) -> Option<Vec<(&'static str, String)>> {
    let [0, 0, 0, weekday, 0] = options.widths() else {
        return None;
    };
    if req.time_use != TimeUse::default() || req.hour_style.is_none() {
        return None;
    }
    let widths = [req.hour_style, req.minute_style, req.second_style].map(|option| match option {
        None => 0,
        Some("2-digit") => 2,
        Some(_) => 1,
    });
    let key = Key {
        locale: req.locale.to_string(),
        widths,
        names: [0, weekday],
        time: Some((
            icu_hour_cycle(req.hour_cycle),
            req.hour_cycle == "h24",
            req.time_use,
        )),
        again: Again::No,
    };
    let kept = kept::pattern(key, |_| {
        if default_calendar(req.locale)? != "gregory" {
            return None;
        }
        has_names(req.locale)?;
        let hour = match req.hour_cycle {
            "h11" => 'K',
            "h12" => 'h',
            // ICU4X has no `k`; `finish_time` writes its midnight.
            _ => 'H',
        };
        let fields = ['E', hour, 'm', 's'];
        let wanted: String = fields
            .into_iter()
            .zip([weekday, widths[0], widths[1], widths[2]])
            .flat_map(|(letter, width)| std::iter::repeat_n(letter, width))
            .collect();
        let wanted = Skeleton::of(&wanted)?;
        let id: Locale = req.locale.parse().ok()?;
        let patterns = Patterns::of(date_chain(&id));
        let (entry, missing) = patterns.closest(&wanted, wanted.mask())?;
        if missing != 0 || entry.skeleton.mask() != wanted.mask() {
            return None;
        }
        let mut pattern = String::new();
        walk(&adjusted(entry, &wanted), |field, letter, width| {
            let letter = match field {
                Some('h' | 'H' | 'K' | 'k') => hour,
                _ => letter,
            };
            pattern.extend(std::iter::repeat_n(letter, width));
        });
        let pattern = numeric_time::flexible_day_period_as_am_pm(&pattern).unwrap_or(pattern);
        Kept::new(prefs(req.locale, None, None)?, &pattern, None)
    })?;
    let time = Time::try_new(req.hour, req.minute, req.second, 0).ok()?;
    let parts = kept.parts((req.year, req.month, req.day), time)?;
    Some(numeric_time::finish_time(req, parts, None))
}

#[cfg(test)]
mod tests {
    use super::*;

    const N: Option<&str> = Some("numeric");
    const T: Option<&str> = Some("2-digit");
    const S: Option<&str> = Some("short");
    const L: Option<&str> = Some("long");
    const W: Option<&str> = Some("narrow");

    fn options<'a>([era, year, month, weekday, day]: [Option<&'a str>; 5]) -> SpelledDate<'a> {
        SpelledDate {
            era,
            year,
            month,
            weekday,
            day,
        }
    }

    fn text(parts: Option<Vec<(&'static str, String)>>) -> String {
        parts.map_or("none".into(), |parts| {
            parts.into_iter().map(|(_, value)| value).collect()
        })
    }

    #[test]
    fn a_date_with_names_takes_the_words_and_order_of_the_locale() {
        // Node 26.12.1, Thursday 2026-03-05. Era, year, month, weekday, day.
        for (locale, fields, want) in [
            ("zh-TW", [None, N, L, None, None], "2026年3月"),
            ("zh-TW", [None, None, L, None, None], "3月"),
            ("zh-CN", [None, None, L, None, None], "三月"),
            ("ja", [None, N, S, None, N], "2026年3月5日"),
            ("ko", [None, None, None, L, None], "목요일"),
            ("de", [None, N, S, None, N], "5. März 2026"),
            ("de", [None, N, L, None, None], "März 2026"),
            ("fr", [None, None, L, None, None], "mars"),
            ("fr", [None, None, S, S, N], "jeu. 5 mars"),
            ("es", [None, N, L, L, N], "jueves, 5 de marzo de 2026"),
            ("en-US", [None, None, S, None, T], "Mar 05"),
            ("en-US", [S, N, L, None, N], "March 5, 2026 AD"),
            ("it", [None, None, W, None, None], "M"),
            ("nl", [None, None, None, W, None], "D"),
            ("pt-BR", [None, N, S, None, None], "mar. de 2026"),
            ("zh-HK", [None, None, N, S, N], "5/3（週四）"),
            ("en-US", [None, N, None, S, None], "2026 Thu"),
            ("fa-u-ca-gregory", [None, N, None, L, None], "پنجشنبه ۲۰۲۶"),
            ("ar-EG", [None, N, L, None, N], "٥ مارس ٢٠٢٦"),
            ("de", [L, N, None, None, None], "2026 n. Chr."),
            ("ru", [None, None, L, None, N], "5 марта"),
            ("ru", [None, None, L, None, None], "март"),
        ] {
            let parts = format_spelled_date_parts(locale, (2026, 3, 5), &options(fields));
            assert_eq!(text(parts), want, "{locale} {fields:?}");
        }
    }

    #[test]
    fn a_date_with_names_and_a_time_join_by_the_length_of_the_month() {
        // Node 26.12.1, at 14:07:09.
        for (locale, fields, [hour, minute, second], want) in [
            (
                "en-US",
                [None, None, L, None, N],
                [N, N, None],
                "March 5 at 2:07 PM",
            ),
            (
                "en-US",
                [None, None, S, None, N],
                [N, N, None],
                "Mar 5, 2:07 PM",
            ),
            (
                "de",
                [None, N, L, L, N],
                [N, N, None],
                "Donnerstag, 5. März 2026 um 14:07",
            ),
            (
                "ja",
                [None, None, None, S, None],
                [N, N, None],
                "14:07 (木)",
            ),
            (
                "de",
                [None, None, None, L, None],
                [N, None, None],
                "Donnerstag, 14 Uhr",
            ),
            (
                "zh-TW",
                [None, None, None, L, None],
                [N, T, None],
                "星期四下午2:07",
            ),
            (
                "fr",
                [None, None, S, None, N],
                [N, None, None],
                "5 mars, 14 h",
            ),
        ] {
            let request = NumericTimeReq {
                locale,
                year: 2026,
                month: 3,
                day: 5,
                hour: 14,
                minute: 7,
                second: 9,
                numeric_date: None,
                era_style: None,
                hour_style: hour,
                minute_style: minute,
                second_style: second,
                hour_cycle: resolve_hour_cycle(locale, None, None),
                time_use: TimeUse::default(),
            };
            let parts = format_spelled_date_time_parts(&request, &options(fields));
            assert_eq!(text(parts), want, "{locale} {fields:?}");
        }
    }

    #[test]
    fn a_range_looks_a_date_with_names_up_again() {
        // Node 26.12.1: `formatRange` within one day, joined to the interval or not.
        for (locale, fields, joined, want) in [
            ("sk", [None, None, S, None, N], true, "5. 3."),
            ("pt-PT", [None, None, S, S, N], true, "quinta, 05/03"),
            ("ja", [None, None, S, None, N], true, "3/5"),
            ("mn", [None, None, N, None, None], true, "III"),
            ("en-US", [None, N, L, None, N], true, "March 5, 2026"),
            ("zh-TW", [None, None, S, None, T], true, "3/05"),
            ("zh-TW", [None, None, None, S, T], false, "5 週四"),
        ] {
            let options = options(fields);
            let parts = format_ranged_spelled_date_parts(locale, (2026, 3, 5), &options, joined);
            assert_eq!(text(parts), want, "{locale} {fields:?}");
        }
    }

    #[test]
    fn another_calendar_or_no_names_is_left_to_the_other_formatters() {
        let month = options([None, None, L, None, None]);
        for locale in ["gsw", "ckb", "haw", "yi"] {
            let parts = format_spelled_date_parts(locale, (2026, 3, 5), &month);
            assert_eq!(text(parts), "none", "{locale}");
        }
        assert_eq!(
            text(format_spelled_date_parts("th-TH", (2026, 3, 5), &month)),
            "none"
        );
    }
}
