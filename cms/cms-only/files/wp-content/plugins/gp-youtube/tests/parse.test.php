<?php
/**
 * CLI checks for the YouTube URL parser. Not loaded by WordPress.
 */

if (PHP_SAPI !== 'cli') {
    http_response_code(404);
    exit;
}

require dirname(__DIR__) . '/includes/parse.php';

$failures = 0;

function gp_youtube_assert(bool $ok, string $label): void {
    global $failures;
    if ($ok) {
        return;
    }
    $failures++;
    fwrite(STDERR, "FAIL {$label}\n");
}

$id = 'abcdefghijk';

$watch = gp_youtube_from_url("https://www.youtube.com/watch?v={$id}&t=12s");
gp_youtube_assert($watch['videoId'] === $id, 'watch videoId');
gp_youtube_assert($watch['embedUrl'] === "https://www.youtube.com/embed/{$id}", 'embedUrl');
gp_youtube_assert($watch['watchUrl'] === "https://www.youtube.com/watch?v={$id}", 'watchUrl');
gp_youtube_assert($watch['thumbnailUrl'] === "https://i.ytimg.com/vi/{$id}/hqdefault.jpg", 'thumbnailUrl');
gp_youtube_assert($watch['valid'] === true, 'watch valid');

$cases = [
    "https://youtu.be/{$id}" => $id,
    "https://youtu.be/{$id}?t=30" => $id,
    "https://www.youtube.com/shorts/{$id}" => $id,
    "https://www.youtube.com/embed/{$id}" => $id,
    "https://www.youtube.com/live/{$id}" => $id,
    "https://m.youtube.com/watch?v={$id}" => $id,
    "https://music.youtube.com/watch?v={$id}" => $id,
    "https://www.youtube-nocookie.com/embed/{$id}" => $id,
    "youtube.com/watch?v={$id}" => $id,
    $id => $id,
];

foreach ($cases as $input => $expected) {
    $parsed = gp_youtube_from_url($input);
    gp_youtube_assert($parsed['videoId'] === $expected && $parsed['valid'] === true, "parse {$input}");
}

foreach (['', 'https://example.com/watch?v=' . $id, 'https://www.youtube.com/watch?v=short', 'not a url'] as $bad) {
    $parsed = gp_youtube_from_url($bad);
    gp_youtube_assert($parsed['videoId'] === null && $parsed['valid'] === false && $parsed['embedUrl'] === null, "reject {$bad}");
}

if ($failures > 0) {
    fwrite(STDERR, "{$failures} failed\n");
    exit(1);
}

echo "ok\n";
