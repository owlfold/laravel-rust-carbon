//! Symfony's `TranslatorTrait::trans()` choice, which Carbon's translator uses: which form of
//! `"one|many"`, `"{0} none|]1,Inf] many"` fits a number, with Symfony's plural rules.

/// The form of `line` for `number` in `locale`: an explicit `{n,…}` or interval segment first,
/// otherwise the form the locale's plural rule picks (`"one: …"` labels are dropped).
pub(crate) fn choose(line: &str, number: i64, locale: &str) -> String {
    let parts = split(line);
    let mut standard: Vec<String> = Vec::new();
    for part in &parts {
        let part = part.replace("||", "|");
        let part = part.trim();
        if let Some((matches, message)) = explicit(part, number) {
            if matches {
                return message.to_owned();
            }
            continue;
        }
        standard.push(labelled(part).unwrap_or(part).to_owned());
    }
    let position = plural_position(number, locale);
    standard
        .get(position)
        .or_else(|| standard.first())
        .cloned()
        .unwrap_or_default()
}

/// `preg_match_all('/(?:\|\||[^\|])++/')`: segments split on `|`, with `||` kept inside.
fn split(line: &str) -> Vec<String> {
    if !line.is_empty() && line.bytes().all(|b| b == b'|') {
        return line.split('|').map(str::to_owned).collect();
    }
    let mut parts = Vec::new();
    let mut current = String::new();
    let mut chars = line.chars().peekable();
    while let Some(c) = chars.next() {
        if c == '|' {
            if chars.peek() == Some(&'|') {
                chars.next();
                current.push_str("||");
            } else {
                parts.push(std::mem::take(&mut current));
            }
        } else {
            current.push(c);
        }
    }
    parts.push(current);
    parts.retain(|p| !p.is_empty());
    parts
}

/// `"word: message"` → `message`.
fn labelled(part: &str) -> Option<&str> {
    let (label, rest) = part.split_once(':')?;
    (!label.is_empty() && label.chars().all(|c| c.is_alphanumeric() || c == '_'))
        .then(|| rest.trim_start())
}

fn number_of(text: &str) -> Option<f64> {
    let text = text.trim();
    match text {
        "-Inf" => Some(f64::NEG_INFINITY),
        "Inf" | "+Inf" => Some(f64::INFINITY),
        _ => text.parse().ok(),
    }
}

/// An explicit segment: `{1,2}` or `[a,b]`, `]a,b[` and the like. `None` when the part has none;
/// otherwise whether `number` matches, and the message after it.
#[allow(clippy::cast_precision_loss)]
fn explicit(part: &str, number: i64) -> Option<(bool, &str)> {
    let n = number as f64;
    let first = part.chars().next()?;
    if first == '{' {
        let close = part.find('}')?;
        let values: Vec<f64> = part[1..close]
            .split(',')
            .map(number_of)
            .collect::<Option<_>>()?;
        let message = part[close + 1..].trim_start();
        #[allow(clippy::float_cmp)]
        return Some((values.contains(&n), message));
    }
    if first == '[' || first == ']' {
        let close = part[1..].find([']', '['])? + 1;
        let (left, right) = part[1..close].split_once(',')?;
        let (left, right) = (number_of(left)?, number_of(right)?);
        let right_inclusive = part.as_bytes()[close] == b']';
        let left_ok = if first == '[' { n >= left } else { n > left };
        let right_ok = if right_inclusive {
            n <= right
        } else {
            n < right
        };
        return Some((left_ok && right_ok, part[close + 1..].trim_start()));
    }
    None
}

/// Symfony's `getPluralizationRule()`: the language part of the locale (except `pt_BR`).
#[allow(clippy::too_many_lines)]
fn plural_position(number: i64, locale: &str) -> usize {
    let language = if locale != "pt_BR" && locale != "en_US_POSIX" && locale.len() > 3 {
        locale.rfind('_').map_or(locale, |i| &locale[..i])
    } else {
        locale
    };
    let n = number.unsigned_abs();
    let (n10, n100) = (n % 10, n % 100);
    match language {
        "af" | "bn" | "bg" | "ca" | "da" | "de" | "el" | "en" | "en_US_POSIX" | "eo" | "es"
        | "et" | "eu" | "fa" | "fi" | "fo" | "fur" | "fy" | "gl" | "gu" | "ha" | "he" | "hu"
        | "is" | "it" | "ku" | "lb" | "ml" | "mn" | "mr" | "nah" | "nb" | "ne" | "nl" | "nn"
        | "no" | "oc" | "om" | "or" | "pa" | "pap" | "ps" | "pt" | "so" | "sq" | "sv" | "sw"
        | "ta" | "te" | "tk" | "ur" | "zu" => usize::from(n != 1),
        "am" | "bh" | "fil" | "fr" | "gun" | "hi" | "hy" | "ln" | "mg" | "nso" | "pt_BR" | "ti"
        | "wa" => usize::from(n >= 2),
        "be" | "bs" | "hr" | "ru" | "sh" | "sr" | "uk" => {
            if n10 == 1 && n100 != 11 {
                0
            } else if (2..=4).contains(&n10) && !(10..20).contains(&n100) {
                1
            } else {
                2
            }
        }
        "cs" | "sk" => match n {
            1 => 0,
            2..=4 => 1,
            _ => 2,
        },
        "ga" => match n {
            1 => 0,
            2 => 1,
            _ => 2,
        },
        "lt" => {
            if n10 == 1 && n100 != 11 {
                0
            } else if n10 >= 2 && !(10..20).contains(&n100) {
                1
            } else {
                2
            }
        }
        "sl" => match n100 {
            1 => 0,
            2 => 1,
            3 | 4 => 2,
            _ => 3,
        },
        "mk" => usize::from(n10 != 1),
        "mt" => {
            if n == 1 {
                0
            } else if n == 0 || (2..11).contains(&n100) {
                1
            } else if (11..20).contains(&n100) {
                2
            } else {
                3
            }
        }
        "lv" => {
            if n == 0 {
                0
            } else if n10 == 1 && n100 != 11 {
                1
            } else {
                2
            }
        }
        "pl" => {
            if n == 1 {
                0
            } else if (2..=4).contains(&n10) && !(12..=14).contains(&n100) {
                1
            } else {
                2
            }
        }
        "cy" => match n {
            1 => 0,
            2 => 1,
            8 | 11 => 2,
            _ => 3,
        },
        "ro" => {
            if n == 1 {
                0
            } else if n == 0 || (1..20).contains(&n100) {
                1
            } else {
                2
            }
        }
        "ar" => match (n, n100) {
            (0, _) => 0,
            (1, _) => 1,
            (2, _) => 2,
            (_, 3..=10) => 3,
            (_, 11..=99) => 4,
            _ => 5,
        },
        _ => 0,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn explicit_segments_win() {
        assert_eq!(choose("{0} none|]1,Inf] many|one", 0, "en"), "none");
        assert_eq!(choose("{0} none|]1,Inf] many|one", 5, "en"), "many");
        assert_eq!(choose("[-Inf,Inf]2 years", 7, "kn"), "2 years");
        assert_eq!(choose("год|года|лет", 22, "ru"), "года");
        assert_eq!(choose("one: an|other: ans", 2, "fr"), "ans");
        assert_eq!(choose("segundo|segundos", 0, "pt_BR"), "segundo");
        assert_eq!(choose("segundo|segundos", 0, "pt_PT"), "segundos");
    }
}
