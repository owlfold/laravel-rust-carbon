//! Carbon's own answers (tests/fixtures/make.php), past and future, in 24 locales.

use owlfold_laravel_carbon::diff_for_humans;

/// "2026-12-06 19:00:00" (UTC) → Unix seconds.
fn ts(text: &str) -> i64 {
    let (date, time) = text.split_once(' ').unwrap();
    let d: Vec<i64> = date.split('-').map(|p| p.parse().unwrap()).collect();
    let t: Vec<i64> = time.split(':').map(|p| p.parse().unwrap()).collect();
    let (y, m) = if d[1] <= 2 {
        (d[0] - 1, d[1] + 9)
    } else {
        (d[0], d[1] - 3)
    };
    let era = y.div_euclid(400);
    let yoe = y - era * 400;
    let doy = (153 * m + 2) / 5 + d[2] - 1;
    let days = era * 146_097 + yoe * 365 + yoe / 4 - yoe / 100 + doy - 719_468;
    days * 86_400 + t[0] * 3_600 + t[1] * 60 + t[2]
}

#[test]
fn every_case_reads_as_carbon_says() {
    let data: serde_json::Value =
        serde_json::from_str(include_str!("fixtures/carbon.json")).unwrap();
    let cases = data["cases"].as_array().unwrap();
    assert!(cases.len() > 5_000);
    let mut wrong = Vec::new();
    for case in cases {
        let [locale, now, time, expected] = [0, 1, 2, 3].map(|i| case[i].as_str().unwrap());
        let got = diff_for_humans(locale, ts(time), ts(now));
        if got.as_deref() != Some(expected) {
            wrong.push(format!("{locale} {now} ← {time}: {got:?} ≠ {expected}"));
        }
    }
    assert!(
        wrong.is_empty(),
        "{} of {}:\n{}",
        wrong.len(),
        cases.len(),
        wrong
            .iter()
            .take(40)
            .cloned()
            .collect::<Vec<_>>()
            .join("\n")
    );
}
