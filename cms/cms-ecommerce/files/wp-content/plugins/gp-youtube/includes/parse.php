<?php
/**
 * YouTube URL parsing. No WordPress calls, so it can be tested from the CLI.
 *
 * @package GP_YouTube
 */

if (!defined('ABSPATH') && PHP_SAPI !== 'cli') {
    exit;
}

/**
 * Video id from a watch URL, youtu.be link, Shorts, embed, live, or a bare 11-character id.
 */
function gp_youtube_video_id(string $input): ?string {
    $input = trim($input);
    if ($input === '') {
        return null;
    }

    if (preg_match('/^[a-zA-Z0-9_-]{11}$/', $input)) {
        return $input;
    }

    $candidate = $input;
    if (!preg_match('#^[a-z][a-z0-9+.-]*://#i', $candidate)) {
        $candidate = 'https://' . $candidate;
    }

    $parts = parse_url($candidate);
    if (!is_array($parts) || empty($parts['host'])) {
        return null;
    }

    $host = strtolower((string) $parts['host']);
    if (str_starts_with($host, 'www.')) {
        $host = substr($host, 4);
    }

    $path = (string) ($parts['path'] ?? '');
    $query = [];
    if (!empty($parts['query'])) {
        parse_str((string) $parts['query'], $query);
    }

    $id = null;
    if ($host === 'youtu.be') {
        $segment = explode('/', trim($path, '/'))[0] ?? '';
        $id = $segment;
    } elseif (in_array($host, ['youtube.com', 'm.youtube.com', 'music.youtube.com', 'youtube-nocookie.com'], true)) {
        if (!empty($query['v']) && is_string($query['v'])) {
            $id = $query['v'];
        } elseif (preg_match('#^/(?:embed|shorts|live|v)/([^/?]+)#', $path, $matches)) {
            $id = $matches[1];
        }
    }

    if (is_string($id) && preg_match('/^[a-zA-Z0-9_-]{11}$/', $id)) {
        return $id;
    }

    return null;
}

/**
 * Public payload for REST, GraphQL, and the editor preview.
 *
 * @return array{url: string, videoId: string|null, embedUrl: string|null, watchUrl: string|null, thumbnailUrl: string|null, valid: bool}
 */
function gp_youtube_from_url(string $url): array {
    $url = trim($url);
    $video_id = gp_youtube_video_id($url);

    return [
        'url'          => $url,
        'videoId'      => $video_id,
        'embedUrl'     => $video_id ? 'https://www.youtube.com/embed/' . $video_id : null,
        'watchUrl'     => $video_id ? 'https://www.youtube.com/watch?v=' . $video_id : null,
        'thumbnailUrl' => $video_id ? 'https://i.ytimg.com/vi/' . $video_id . '/hqdefault.jpg' : null,
        'valid'        => $video_id !== null,
    ];
}
