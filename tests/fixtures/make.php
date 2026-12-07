<?php

/**
 * Makes tests/fixtures/carbon.json: Carbon's diffForHumans() for fixed pairs of times, past and
 * future, in a set of locales — calendar edges included (month overflow, leap years).
 *
 *   php tests/fixtures/make.php /path/to/laravel-app/vendor/autoload.php > tests/fixtures/carbon.json
 */

use Carbon\Carbon;
use Composer\InstalledVersions;

require $argv[1] ?? __DIR__.'/../../vendor/autoload.php';

$locales = ['en', 'ru', 'uk', 'bg', 'de', 'fr', 'es', 'it', 'pl', 'cs', 'pt_BR', 'ar', 'ja', 'zh_Hans', 'tr', 'nl', 'sv', 'ko', 'de_AT', 'en_GB', 'lt', 'ro', 'hi', 'id'];
$nows = ['2026-12-06 19:00:00', '2026-03-01 00:00:00', '2026-03-31 10:00:00', '2024-03-01 12:00:00', '2026-01-01 00:00:05'];
$offsets = [0, 1, 59, 60, 61, 3599, 3600, 7199, 86399, 86400, 172799, 601200, 604800, 1123200, 1209600, 1814400, 2332800, 2419200, 2505600, 2592000, 2678400, 3888000, 5097600, 5184000, 5270400, 25920000, 31449600, 31536000, 31622400, 63072000, 95040000, 315360000];

$pairs = [];
foreach ($nows as $now) {
    foreach ($offsets as $o) {
        $pairs[] = [$now, Carbon::parse($now, 'UTC')->subSeconds($o)->format('Y-m-d H:i:s')];
        if ($o > 0) {
            $pairs[] = [$now, Carbon::parse($now, 'UTC')->addSeconds($o)->format('Y-m-d H:i:s')];
        }
    }
}
// Calendar edges.
foreach ([
    ['2026-03-01 00:00:00', '2026-01-31 12:00:00'],
    ['2026-03-01 00:00:00', '2026-01-29 00:00:00'],
    ['2026-05-31 00:00:00', '2026-04-30 00:00:00'],
    ['2026-05-30 23:59:59', '2026-04-30 00:00:00'],
    ['2026-12-31 23:00:00', '2025-12-31 23:00:01'],
    ['2027-01-01 00:00:00', '2026-12-31 23:00:00'],
    ['2026-02-28 10:00:00', '2026-01-31 11:00:00'],
    ['2026-01-31 11:00:00', '2026-02-28 10:00:00'],
    ['2024-02-29 00:00:00', '2025-02-28 00:00:00'],
] as $pair) {
    $pairs[] = $pair;
}

$cases = [];
foreach ($locales as $locale) {
    foreach ($pairs as [$now, $time]) {
        Carbon::setTestNow(Carbon::parse($now, 'UTC'));
        $cases[] = [$locale, $now, $time, Carbon::parse($time, 'UTC')->locale($locale)->diffForHumans()];
    }
}
Carbon::setTestNow();

echo json_encode([
    'carbon' => InstalledVersions::getPrettyVersion('nesbot/carbon'),
    'cases' => $cases,
], JSON_UNESCAPED_UNICODE | JSON_UNESCAPED_SLASHES | JSON_PRETTY_PRINT).PHP_EOL;
