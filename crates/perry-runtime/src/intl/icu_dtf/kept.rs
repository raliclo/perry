//! Patterns that were found for a locale and a set of fields, compiled and
//! kept: finding one reads the CLDR rows of every candidate skeleton, and a
//! program formats many values with one format.

use super::*;
use icu_calendar::Gregorian;
use icu_datetime::pattern::{DateTimePattern, FixedCalendarDateTimeNames};
use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;
use writeable::TryWriteable;

/// A program with more formats than this finds their patterns again.
const MOST: usize = 128;

/// What a pattern was looked up by.
#[derive(PartialEq, Eq, Hash)]
pub(super) struct Key {
    pub locale: String,
    /// Year, month and day, or hour, minute and second.
    pub widths: [usize; 3],
    /// Era and weekday, which only a date with names has.
    pub names: [usize; 2],
    /// The hour cycle and the use of a time, `None` for a date.
    pub time: Option<(HourCycle, bool, TimeUse)>,
    /// How the date is looked up again by the fields of the pattern first found.
    pub again: Again,
}

pub(super) struct Kept {
    /// The pattern writes the weekday with `c`.
    pub standalone_weekday: bool,
    pattern: DateTimePattern,
    names: RefCell<FixedCalendarDateTimeNames<Gregorian>>,
    /// The digits of the hour, when they are not the pattern's.
    pub hour_width: Option<usize>,
}

/// ICU looks the date of a range up a second time.
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub(super) enum Again {
    No,
    /// Beside a time interval, by the widths of the first pattern.
    Joined,
    /// Beside two whole times, with month and day in digits at their shortest.
    Alone,
}

crate::perry_thread_local! {
    static KEPT: RefCell<HashMap<Key, Option<Rc<Kept>>>> = RefCell::new(HashMap::new());
    /// The joint of a date and a time, by length and locale.
    static JOINTS: RefCell<HashMap<(&'static str, String), Option<Rc<str>>>> = RefCell::new(HashMap::new());
}

/// The pattern of `key`, from `find` the first time.
pub(super) fn pattern(key: Key, find: impl FnOnce(&Key) -> Option<Kept>) -> Option<Rc<Kept>> {
    if let Some(kept) = KEPT.with(|all| all.borrow().get(&key).cloned()) {
        return kept;
    }
    let kept = find(&key).map(Rc::new);
    KEPT.with(|all| {
        let mut all = all.borrow_mut();
        if all.len() >= MOST {
            all.clear();
        }
        all.insert(key, kept.clone());
    });
    kept
}

/// The joint of `length` in `locale`, from `find` the first time.
pub(super) fn joint(
    length: &'static str,
    locale: &str,
    find: impl FnOnce(&str) -> Option<Rc<str>>,
) -> Option<Rc<str>> {
    let key = (length, locale.to_string());
    if let Some(joint) = JOINTS.with(|all| all.borrow().get(&key).cloned()) {
        return joint;
    }
    let joint = find(locale);
    JOINTS.with(|all| {
        let mut all = all.borrow_mut();
        if all.len() >= MOST {
            all.clear();
        }
        all.insert(key, joint.clone());
    });
    joint
}

impl Kept {
    pub fn new(
        prefs: DateTimeFormatterPreferences,
        pattern: &str,
        hour_width: Option<usize>,
    ) -> Option<Self> {
        let mut standalone_weekday = false;
        super::numeric_date::walk(pattern, |field, letter, _| {
            standalone_weekday |= field.is_some() && letter == 'c';
        });
        Some(Self {
            standalone_weekday,
            pattern: pattern.parse().ok()?,
            names: RefCell::new(FixedCalendarDateTimeNames::try_new(prefs).ok()?),
            hour_width,
        })
    }

    /// The parts of a Gregorian date and a time of day.
    pub fn parts(
        &self,
        (year, month, day): (i32, u8, u8),
        time: Time,
    ) -> Option<Vec<(&'static str, String)>> {
        let input = DateTime {
            date: Date::try_new_gregorian(year, month, day).ok()?,
            time,
        };
        let mut sink = DatePartsSink::default();
        self.names
            .borrow_mut()
            .include_for_pattern(&self.pattern)
            .ok()?
            .format(&input)
            .try_write_to_parts(&mut sink)
            .ok()?
            .ok()?;
        Some(sink.parts)
    }
}
