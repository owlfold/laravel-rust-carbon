# Changelog

## 0.1.0 — unreleased

First release.

- `diff_for_humans`, `diff_for_humans_or_english`: Carbon's `diffForHumans()` with its defaults, past and future, in 798 locales from Carbon 3.15.1.
- `interval`: PHP's `DateTime::diff()` in UTC.
- `resolve_locale`, `locales`: Carbon's locale codes and fallbacks.
- Symfony's plural rules and explicit segments, as Carbon's translator uses them.
- MiniJinja filter `diff_for_humans` (feature `minijinja`).
- `export/carbon-export.php`: regenerates the words from an installed Carbon and checks every locale against Carbon itself.
