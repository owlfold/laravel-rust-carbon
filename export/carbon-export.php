<?php

/**
 * Writes src/locales.rs: Carbon's words for diffForHumans() in every locale this crate can answer
 * exactly as Carbon does.
 *
 *   php export/carbon-export.php /path/to/laravel-app/vendor/autoload.php > src/locales.rs
 *
 * For each Carbon locale and each unit (year … second), past and future, it takes the line Carbon
 * uses ("{unit}_ago" / "{unit}_from_now" when the locale has it, else "{unit}") and wraps every
 * form in the locale's "ago" / "from_now" line (a string with :time, or a closure, called with the
 * form). The Rust side picks a form with Symfony's rules, as Carbon's translator does, and puts
 * the number in :count.
 *
 * A locale is written only when that gives exactly Carbon's own diffForHumans() for every unit and
 * every count from 0 to 250, both ways: locales whose words depend on more than the form (alternative
 * digits, closures that read the number) are left out and listed on stderr.
 */

use Carbon\Carbon;
use Carbon\CarbonInterval;
use Composer\InstalledVersions;
use Symfony\Component\Translation\IdentityTranslator;

require $argv[1] ?? __DIR__.'/../vendor/autoload.php';

const UNITS = ['year', 'month', 'week', 'day', 'hour', 'minute', 'second'];
const COUNTS = 250;

// Carbon's translator chooses forms with Symfony's TranslatorTrait: so does the Rust side.
$selector = new IdentityTranslator;

/** Split a Carbon line into its forms, keeping "{n}" / "[a,b]" conditions in front. */
function forms(string $line): array
{
    return array_map(function (string $part): array {
        if (preg_match('/^(\s*[\{\[][^\}\]]*[\}\]])(.*)$/s', $part, $m)) {
            return [$m[1], $m[2]];
        }

        return ['', $part];
    }, explode('|', $line));
}

/** The line for one unit and direction, each form wrapped in "ago" / "from_now". */
function wrapped(Carbon $carbon, string $unit, string $direction): ?string
{
    $line = $carbon->getTranslationMessage("{$unit}_{$direction}");
    if (! is_string($line)) {
        $line = $carbon->getTranslationMessage($unit);
    }
    $around = $carbon->getTranslationMessage($direction);
    if (! is_string($line) || (! is_string($around) && ! $around instanceof Closure)) {
        return null;
    }

    $out = [];
    foreach (forms($line) as [$condition, $text]) {
        if (is_string($around)) {
            $out[] = $condition.str_replace(':time', $text, $around);

            continue;
        }
        // A closure may look at the text (a digit first, a word to decline): give it a number in
        // place of :count, then put :count back.
        $sentinel = '987654321';
        $out[] = $condition.str_replace($sentinel, ':count', $around(str_replace(':count', $sentinel, $text)));
    }

    return implode('|', $out);
}

/** What Carbon says for $count of $unit before or after now, in the locale. */
function carbon_says(string $locale, string $unit, int $count, bool $future): string
{
    $now = Carbon::create(2026, 6, 15, 12, 0, 0, 'UTC');
    Carbon::setTestNow($now);
    $seconds = ['year' => 0, 'month' => 0, 'week' => 7 * 86400, 'day' => 86400, 'hour' => 3600, 'minute' => 60, 'second' => 1][$unit];
    // Build the date from an interval of exactly one unit, so diffForHumans() names that unit.
    $date = match ($unit) {
        'year' => $future ? $now->copy()->addYears($count) : $now->copy()->subYears($count),
        'month' => $future ? $now->copy()->addMonths($count) : $now->copy()->subMonths($count),
        default => $future ? $now->copy()->addSeconds($count * $seconds) : $now->copy()->subSeconds($count * $seconds),
    };

    return $date->locale($locale)->diffForHumans();
}

$locales = [];
$skipped = [];
foreach (glob(dirname((new ReflectionClass(Carbon::class))->getFileName()).'/Lang/*.php') as $file) {
    $locale = basename($file, '.php');
    $carbon = Carbon::now()->locale($locale);
    if ($carbon->locale() !== $locale) {
        $skipped[$locale] = 'Carbon does not load it';

        continue;
    }
    $lines = ['past' => [], 'future' => []];
    foreach (['past' => 'ago', 'future' => 'from_now'] as $key => $direction) {
        foreach (UNITS as $unit) {
            $lines[$key][$unit] = wrapped($carbon, $unit, $direction);
        }
    }
    if (in_array(null, $lines['past'], true) || in_array(null, $lines['future'], true)) {
        $skipped[$locale] = 'a line is not text';

        continue;
    }

    // Check every unit and count (weeks only up to 4, months up to 11, as diffForHumans() names them).
    // ":optional-space" is a space unless the locale joins parts without one: try both.
    // Lines Carbon took from its English fallback catalogue follow English plural rules.
    foreach (array_unique([$locale, 'en']) as $plural) {
    foreach ([' ', ''] as $space) {
    $candidate = ['past' => array_map(fn ($l) => str_replace(':optional-space', $space, $l), $lines['past']),
        'future' => array_map(fn ($l) => str_replace(':optional-space', $space, $l), $lines['future'])];
    $wrong = null;
    foreach (UNITS as $unit) {
        $max = ['week' => 4, 'month' => 11, 'day' => 6, 'hour' => 23, 'minute' => 59, 'second' => 59][$unit] ?? COUNTS;
        foreach ([false, true] as $future) {
            // No difference at all reads in the past ("0 seconds ago"), as in Carbon.
            for ($n = ($unit === 'second' && ! $future ? 0 : 1); $n <= $max; $n++) {
                $line = $candidate[$future ? 'future' : 'past'][$unit];
                try {
                    $ours = str_replace(':count', (string) $n, $selector->trans($line, ['%count%' => $n], null, $plural));
                } catch (InvalidArgumentException) {
                    $ours = '(no form)';
                }
                $theirs = carbon_says($locale, $unit, $n, $future);
                if ($ours !== $theirs) {
                    $wrong = "{$unit} {$n} ".($future ? 'future' : 'past').": {$ours} ≠ {$theirs}";
                    break 3;
                }
            }
        }
    }
    if ($wrong === null) {
        break 2;
    }
    }
    }
    if ($wrong !== null) {
        $skipped[$locale] = $wrong;

        continue;
    }
    $locales[$locale] = $candidate + ['plural' => $plural];
}
Carbon::setTestNow();

function rust_string(string $value): string
{
    $json = json_encode($value, JSON_UNESCAPED_UNICODE | JSON_UNESCAPED_SLASHES | JSON_THROW_ON_ERROR);

    // JSON's \uXXXX (control characters only, with JSON_UNESCAPED_UNICODE) → Rust's \u{XXXX}.
    return preg_replace('/\\\\u([0-9a-fA-F]{4})/', '\\u{$1}', $json);
}

ksort($locales, SORT_STRING);
$version = InstalledVersions::getPrettyVersion('nesbot/carbon');
echo "// Generated by export/carbon-export.php from Carbon {$version}: do not edit.\n";
echo "// Each locale: the past and the future lines for year, month, week, day, hour, minute, second.\n\n";
echo "/// The Carbon release the words come from.\n";
echo 'pub const CARBON_VERSION: &str = '.rust_string((string) $version).";\n\n";
echo "/// (locale, the locale of its plural rules, past lines, future lines), sorted by locale.\n";
echo "pub(crate) static LOCALES: &[(&str, &str, [&str; 7], [&str; 7])] = &[\n";
foreach ($locales as $locale => $lines) {
    $past = implode(', ', array_map('rust_string', array_values($lines['past'])));
    $future = implode(', ', array_map('rust_string', array_values($lines['future'])));
    echo '    ('.rust_string($locale).', '.rust_string($lines['plural']).", [{$past}], [{$future}]),\n";
}
echo "];\n";

fwrite(STDERR, count($locales).' locales written, '.count($skipped)." left out\n");
foreach ($skipped as $locale => $why) {
    fwrite(STDERR, "  {$locale}: {$why}\n");
}
