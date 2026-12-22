//! The CLDR percent pattern and percent sign of a locale and numbering system
//! (`intl-display-names`), as the affixes the built-in NumberFormat writes
//! around a percent: `-1'235%` in `de-CH`, `-1 235 %` in `fr`, `-%1.235` in
//! `tr`, `١٢٪` in `ar-EG`.

use super::cldr::{self, PERCENT};

type Parts = Vec<(&'static str, String)>;

/// `(prefix, suffix)` around the signed number. `None` for a pattern with an
/// explicit negative subpattern, which this path does not write.
pub(crate) fn affixes(locale: &str, system: &str) -> Option<(Parts, Parts)> {
    let chain = cldr::chain(locale);
    let get = |key: &str| {
        PERCENT
            .get(&chain, &format!("{system}/{key}"))
            .or_else(|| PERCENT.get(&chain, &format!("latn/{key}")))
    };
    let pattern = get("percent")?;
    if pattern.contains(';') {
        return None;
    }
    let sign = get("sym/percentSign").unwrap_or("%");
    let start = pattern.find(['#', '0'])?;
    let end = pattern.rfind(['#', '0'])? + 1;
    Some((affix(&pattern[..start], sign), affix(&pattern[end..], sign)))
}

/// An affix as typed parts. The sign's bidi marks are literals (`ar-EG`
/// `٪` then U+061C), as ICU reports them.
fn affix(text: &str, sign: &str) -> Parts {
    let mut parts: Parts = Vec::new();
    let mut push = |kind: &'static str, ch: char| match parts.last_mut() {
        Some((last, value)) if *last == kind => value.push(ch),
        _ => parts.push((kind, ch.to_string())),
    };
    for ch in text.chars() {
        match ch {
            '\'' => {}
            '%' => {
                for c in sign.chars() {
                    let bidi = matches!(c, '\u{200e}' | '\u{200f}' | '\u{61c}');
                    push(if bidi { "literal" } else { "percentSign" }, c);
                }
            }
            _ => push("literal", ch),
        }
    }
    parts
}
