# owlfold-laravel-carbon

**Carbon's `diffForHumans()`** for **[Laravel Rust](https://laravel.com/rust/docs)** and any Rust code: "2 weeks ago", "через 3 дня", "il y a 1 mois", "vor 5 Minuten" — in **798 of Carbon's locales**, word for word as PHP's Carbon says it.

When a Laravel Rust service renders pages a PHP Laravel application used to render, every `$date->diffForHumans()` has to read the same: the same words, the same plural forms, the same rounding of months. Laravel Rust's own `for_humans` speaks English only and counts months its own way; this crate gives you Carbon's output exactly.

This is a community package. It is not part of Laravel and is not maintained by the Laravel team.

## Installation

```toml
[dependencies]
owlfold-laravel-carbon = "0.1"
```

No dependencies. The `minijinja` feature adds a template filter for Laravel Rust's views.

## Usage

```rust
use owlfold_laravel_carbon::diff_for_humans;

let now = 1_780_000_000; // Unix seconds
assert_eq!(diff_for_humans("en", now - 3 * 86_400, now).as_deref(), Some("3 days ago"));
assert_eq!(diff_for_humans("ru", now - 14 * 86_400, now).as_deref(), Some("2 недели назад"));
assert_eq!(diff_for_humans("de", now + 5 * 60, now).as_deref(), Some("in 5 Minuten"));
```

- `diff_for_humans(locale, time, now)` — `None` when Carbon has no such locale;
- `diff_for_humans_or_english(locale, time, now)` — English for an unknown locale;
- `resolve_locale("de-CH")` — the Carbon locale used (`de_CH`, else `de`, as Carbon falls back);
- `locales()` — every locale available;
- `interval(earlier, later)` — PHP's `DateTime::diff()`: years, months, days, hours, minutes, seconds.

In a MiniJinja template (feature `minijinja`):

```rust
let mut env = minijinja::Environment::new();
owlfold_laravel_carbon::minijinja::register(&mut env);
// {{ post.created_at_timestamp|diff_for_humans('uk') }} → "2 тижні тому"
```

Locales are Carbon's codes: `uk` (not `ua`), `pt_BR`, `zh_Hans`; `-` works as `_`.

## What exactly is reproduced

Carbon's `diffForHumans()` with its defaults: relative to now, one part, long unit names.

- **The interval** is PHP's `DateTime::diff()` in UTC: whole months while adding them to the earlier time stays at or before the later one (31 January + 1 month is 3 March, as in PHP), then days, hours, minutes and seconds. The largest unit that is not zero is named; weeks are days / 7.
- **No difference** reads in the past: "0 seconds ago".
- **The words** come from Carbon's `Lang/*.php`, including per-direction lines (`year_ago`, `year_from_now`) and the declensions some languages apply around "ago" and "from now".
- **Plural forms** are chosen with Symfony's rules, as Carbon's translator does (`{0}`, `]1,Inf]` segments included).

Options such as `short`, `parts`, `JUST_NOW` or `ONE_DAY_WORDS` are not supported yet.

## How the words are made, and checked

`export/carbon-export.php` writes `src/locales.rs` from an installed Carbon:

```bash
php export/carbon-export.php /path/to/laravel-app/vendor/autoload.php > src/locales.rs && cargo fmt
```

For every Carbon locale it checks its own result against Carbon's `diffForHumans()` for every unit and every count, past and future; a locale is written only when all of them match. The 26 locales left out (their words depend on more than the plural form, for example years spelled out in words) are listed on stderr. `src/locales.rs` says which Carbon release it comes from (`CARBON_VERSION`, now 3.15.1).

`tests/fixtures/make.php` records Carbon's answers for 7 776 pairs of times in 24 locales, calendar edges included; `cargo test` compares every one.

## License

MIT. See [LICENSE.md](LICENSE.md). The words are Carbon's (MIT, © Brian Nesbitt and contributors).
