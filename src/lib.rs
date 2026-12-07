//! **Carbon's `diffForHumans()`** for Laravel Rust and any Rust code: "2 weeks ago", "через 3 дня",
//! "il y a 1 mois", "vor 5 Minuten" — in 798 of Carbon's locales, word for word as PHP's Carbon says
//! it with its defaults (relative to now, one part, long units).
//!
//! ```
//! use owlfold_laravel_carbon::diff_for_humans;
//!
//! let now = 1_780_000_000; // Unix seconds
//! assert_eq!(diff_for_humans("en", now - 3 * 86_400, now).as_deref(), Some("3 days ago"));
//! assert_eq!(diff_for_humans("ru", now - 14 * 86_400, now).as_deref(), Some("2 недели назад"));
//! assert_eq!(diff_for_humans("de", now + 5 * 60, now).as_deref(), Some("in 5 Minuten"));
//! assert_eq!(diff_for_humans("xx", now, now), None); // a locale Carbon does not have
//! ```
//!
//! **The interval** is PHP's `DateTime::diff()` in UTC: whole months while adding them to the
//! earlier time stays at or before the later one (31 January + 1 month is 3 March, as in PHP), then
//! days, hours, minutes and seconds. Carbon names the largest unit that is not zero (weeks are
//! days / 7); no difference at all is "0 seconds ago".
//!
//! **The words** are Carbon's own `Lang/*.php` lines, exported by `export/carbon-export.php`. A
//! locale is included only when the export reproduces Carbon exactly for every unit and count, both
//! ways (see [`CARBON_VERSION`]); the few locales whose words depend on more than the plural form
//! (alternative digits, number words) are left out.
//!
//! **Locales** are Carbon's codes (`uk`, `pt_BR`, `zh_Hans`); `-` works as `_`. A regional code
//! Carbon does not have falls back to its language, as in Carbon: `de_CH` → `de`.

mod choice;
// Carbon's words byte for byte: some are not in Unicode NFC, and must stay as Carbon has them.
#[allow(clippy::unicode_not_nfc)]
mod locales;

pub use locales::CARBON_VERSION;

#[cfg(feature = "minijinja")]
pub mod minijinja;

/// Seconds since 1970-01-01 of a civil date (proleptic Gregorian) at midnight UTC, in days.
fn days_from_civil(y: i64, m: i64, d: i64) -> i64 {
    let y = if m <= 2 { y - 1 } else { y };
    let era = y.div_euclid(400);
    let yoe = y - era * 400;
    let doy = (153 * (if m > 2 { m - 3 } else { m + 9 }) + 2) / 5 + d - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146_097 + doe - 719_468
}

/// The civil date (year, month, day) of Unix seconds, UTC.
fn civil(ts: i64) -> (i64, i64, i64) {
    let z = ts.div_euclid(86_400) + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1_460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    (yoe + era * 400 + i64::from(m <= 2), m, d)
}

/// `ts` plus `months` calendar months, PHP style: the day of month is kept and overflows.
fn add_months(ts: i64, months: i64) -> i64 {
    let (y, m, d) = civil(ts);
    let total = y * 12 + m - 1 + months;
    let (ny, nm) = (total.div_euclid(12), total.rem_euclid(12) + 1);
    (days_from_civil(ny, nm, 1) + d - 1) * 86_400 + ts.rem_euclid(86_400)
}

/// The interval from `earlier` to `later` (`earlier <= later`, Unix seconds): years, months, days,
/// hours, minutes, seconds — PHP's `DateTime::diff()` in UTC.
pub fn interval(earlier: i64, later: i64) -> [i64; 6] {
    let (ey, em, _) = civil(earlier);
    let (ly, lm, _) = civil(later);
    let mut months = ((ly - ey) * 12 + lm - em).max(0);
    while months > 0 && add_months(earlier, months) > later {
        months -= 1;
    }
    let rest = later - add_months(earlier, months);
    [
        months / 12,
        months % 12,
        rest / 86_400,
        rest % 86_400 / 3_600,
        rest % 3_600 / 60,
        rest % 60,
    ]
}

/// The Carbon locale used for `locale`: the code itself (`-` read as `_`), else its language part
/// by part (`de_CH` → `de`). `None` when Carbon has neither.
///
/// ```
/// use owlfold_laravel_carbon::resolve_locale;
///
/// assert_eq!(resolve_locale("pt-BR"), Some("pt_BR"));
/// assert_eq!(resolve_locale("en_XX"), Some("en"));
/// assert_eq!(resolve_locale("klingon"), None);
/// ```
pub fn resolve_locale(locale: &str) -> Option<&'static str> {
    let mut code = locale.trim().replace('-', "_");
    loop {
        if let Ok(i) = locales::LOCALES.binary_search_by(|entry| entry.0.cmp(code.as_str())) {
            return Some(locales::LOCALES[i].0);
        }
        let cut = code.rfind('_')?;
        code.truncate(cut);
    }
}

/// Every locale this crate answers for, sorted.
pub fn locales() -> impl Iterator<Item = &'static str> {
    locales::LOCALES.iter().map(|entry| entry.0)
}

/// `Carbon::createFromTimestamp($time)->locale($locale)->diffForHumans()` with Carbon's "now" at
/// `now` (both Unix seconds). `None` when Carbon has no such locale (see [`resolve_locale`]).
pub fn diff_for_humans(locale: &str, time: i64, now: i64) -> Option<String> {
    let code = resolve_locale(locale)?;
    let i = locales::LOCALES
        .binary_search_by(|entry| entry.0.cmp(code))
        .ok()?;
    let (_, plural, past, future) = &locales::LOCALES[i];

    let is_future = time > now;
    let [years, months, days, hours, minutes, seconds] = interval(time.min(now), time.max(now));
    let units = [years, months, days / 7, days, hours, minutes, seconds];
    let (unit, count) = units
        .iter()
        .enumerate()
        .find(|(_, n)| **n > 0)
        .map_or((6, 0), |(i, n)| (i, *n));
    let line = if is_future { future[unit] } else { past[unit] };
    let form = choice::choose(line, count, plural);
    Some(form.replace(":count", &count.to_string()))
}

/// [`diff_for_humans`] in `locale`, or in English when Carbon does not have it.
pub fn diff_for_humans_or_english(locale: &str, time: i64, now: i64) -> String {
    diff_for_humans(locale, time, now)
        .or_else(|| diff_for_humans("en", time, now))
        .unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn months_overflow_like_php() {
        let jan31 = days_from_civil(2026, 1, 31) * 86_400 + 12 * 3_600;
        assert_eq!(civil(add_months(jan31, 1)), (2026, 3, 3));
        assert_eq!(civil(0), (1970, 1, 1));
        assert_eq!(civil(days_from_civil(2024, 2, 29) * 86_400), (2024, 2, 29));
    }

    #[test]
    fn locales_are_sorted_for_lookup() {
        let codes: Vec<&str> = locales().collect();
        assert!(codes.windows(2).all(|w| w[0] < w[1]));
        assert!(codes.len() > 700);
    }
}
