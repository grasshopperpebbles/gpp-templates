<?php
/**
 * Plugin Name: GP YouTube
 * Description: Attach a YouTube URL to any post type. Headless clients receive the video id, embed URL, watch URL, and thumbnail.
 * Version: 1.0.0
 * Author: GrasshopperPebbles
 * Requires at least: 6.0
 * Requires PHP: 8.0
 * Text Domain: gp-youtube
 * License: GPL v2 or later
 *
 * @package GP_YouTube
 */

if (!defined('ABSPATH')) {
    exit;
}

define('GP_YOUTUBE_VERSION', '1.0.0');

require __DIR__ . '/includes/parse.php';

/**
 * Stored attachments, keyed by post type.
 *
 * @var array<string, array{meta_key: string, label: string, graphql_field: string, rest_field: string}>
 */
$GLOBALS['gp_youtube_attachments'] = [];

/**
 * One YouTube URL on a post type: a meta box, post meta, a read-only REST field, and a GraphQL field.
 *
 * Call this from the `gp_youtube_register` action, or list the post type on the
 * `gp_youtube_post_types` filter (added at load time, before `init` priority 20).
 *
 * @param array{meta_key?: string, label?: string, graphql_field?: string, rest_field?: string} $args
 */
function gp_youtube_attach(string $post_type, array $args = []): void {
    $post_type = sanitize_key($post_type);
    if ($post_type === '' || isset($GLOBALS['gp_youtube_attachments'][$post_type])) {
        return;
    }

    $meta_key = isset($args['meta_key']) ? sanitize_key((string) $args['meta_key']) : 'gp_youtube_url';
    if ($meta_key === '') {
        $meta_key = 'gp_youtube_url';
    }

    $GLOBALS['gp_youtube_attachments'][$post_type] = [
        'meta_key'       => $meta_key,
        'label'          => isset($args['label']) ? (string) $args['label'] : __('YouTube URL', 'gp-youtube'),
        'graphql_field'  => isset($args['graphql_field']) ? (string) $args['graphql_field'] : 'youtube',
        'rest_field'     => isset($args['rest_field']) ? (string) $args['rest_field'] : 'youtube',
    ];

    register_post_meta($post_type, $meta_key, [
        'type'              => 'string',
        'single'            => true,
        'show_in_rest'      => true,
        'auth_callback'     => '__return_true',
        'sanitize_callback' => 'gp_youtube_sanitize_url',
    ]);
}

/**
 * Keep a pasted URL. Parsing happens when the payload is built, so an unrecognized
 * value stays visible in the editor instead of being wiped.
 */
function gp_youtube_sanitize_url($value): string {
    $value = trim(wp_strip_all_tags((string) $value));
    if (strlen($value) > 500) {
        $value = substr($value, 0, 500);
    }
    return $value;
}

/**
 * Parsed video for a saved post.
 *
 * @return array{url: string, videoId: string|null, embedUrl: string|null, watchUrl: string|null, thumbnailUrl: string|null, valid: bool}
 */
function gp_youtube_for_post(int $post_id, ?string $meta_key = null): array {
    if ($meta_key === null) {
        $post_type = get_post_type($post_id);
        $meta_key = (is_string($post_type) && isset($GLOBALS['gp_youtube_attachments'][$post_type]))
            ? $GLOBALS['gp_youtube_attachments'][$post_type]['meta_key']
            : 'gp_youtube_url';
    }

    return gp_youtube_from_url((string) get_post_meta($post_id, $meta_key, true));
}

/**
 * Attach post types from the filter, then let other plugins call gp_youtube_attach().
 */
function gp_youtube_boot(): void {
    $types = apply_filters('gp_youtube_post_types', []);
    if (is_array($types)) {
        foreach ($types as $type) {
            if (is_string($type)) {
                gp_youtube_attach($type);
            }
        }
    }

    do_action('gp_youtube_register');
}
add_action('init', 'gp_youtube_boot', 20);

/**
 * Read-only `youtube` object on the post type's REST response.
 */
function gp_youtube_register_rest(): void {
    foreach ($GLOBALS['gp_youtube_attachments'] as $post_type => $attachment) {
        register_rest_field($post_type, $attachment['rest_field'], [
            'get_callback' => static function (array $post) use ($attachment): array {
                return gp_youtube_for_post((int) $post['id'], $attachment['meta_key']);
            },
            'schema' => [
                'description' => __('YouTube video parsed from the stored URL.', 'gp-youtube'),
                'type'        => 'object',
                'context'     => ['view', 'edit'],
                'readonly'    => true,
            ],
        ]);
    }
}
add_action('rest_api_init', 'gp_youtube_register_rest');

/**
 * GraphQL type and one field per attached post type that is exposed to WPGraphQL.
 */
function gp_youtube_register_graphql(): void {
    if (!function_exists('register_graphql_object_type') || !function_exists('register_graphql_field')) {
        return;
    }

    static $type_registered = false;
    if (!$type_registered) {
        $type_registered = true;
        register_graphql_object_type('GpYouTubeVideo', [
            'description' => __('A YouTube video parsed from a stored URL.', 'gp-youtube'),
            'fields' => [
                'url'          => ['type' => 'String'],
                'videoId'      => ['type' => 'String'],
                'embedUrl'     => ['type' => 'String'],
                'watchUrl'     => ['type' => 'String'],
                'thumbnailUrl' => ['type' => 'String'],
                'valid'        => ['type' => 'Boolean'],
            ],
        ]);
    }

    foreach ($GLOBALS['gp_youtube_attachments'] as $post_type => $attachment) {
        $object = get_post_type_object($post_type);
        $graphql_type = ($object && !empty($object->graphql_single_name)) ? (string) $object->graphql_single_name : '';
        if ($graphql_type === '') {
            continue;
        }

        $meta_key = $attachment['meta_key'];
        register_graphql_field($graphql_type, $attachment['graphql_field'], [
            'type'        => 'GpYouTubeVideo',
            'description' => __('YouTube video attached to this content.', 'gp-youtube'),
            'resolve'     => static function ($post) use ($meta_key): array {
                $post_id = 0;
                if (is_object($post) && isset($post->databaseId)) {
                    $post_id = (int) $post->databaseId;
                } elseif (is_object($post) && isset($post->ID)) {
                    $post_id = (int) $post->ID;
                }
                return gp_youtube_for_post($post_id, $meta_key);
            },
        ]);
    }
}
add_action('graphql_register_types', 'gp_youtube_register_graphql');

/**
 * Editor box: paste a URL, see the video id or an error, and a small preview.
 */
function gp_youtube_meta_boxes(): void {
    foreach ($GLOBALS['gp_youtube_attachments'] as $post_type => $attachment) {
        add_meta_box(
            'gp-youtube-' . $post_type,
            __('YouTube', 'gp-youtube'),
            'gp_youtube_render_meta_box',
            $post_type,
            'normal',
            'high',
            $attachment
        );
    }
}
add_action('add_meta_boxes', 'gp_youtube_meta_boxes');

/**
 * @param WP_Post $post
 * @param array{args: array{meta_key: string, label: string}} $box
 */
function gp_youtube_render_meta_box($post, array $box): void {
    $meta_key = $box['args']['meta_key'];
    $payload = gp_youtube_for_post((int) $post->ID, $meta_key);
    wp_nonce_field('gp_youtube_save', 'gp_youtube_nonce');
    ?>
    <p>
        <label for="<?php echo esc_attr($meta_key); ?>"><strong><?php echo esc_html($box['args']['label']); ?></strong></label>
    </p>
    <input
        type="url"
        class="widefat"
        id="<?php echo esc_attr($meta_key); ?>"
        name="<?php echo esc_attr($meta_key); ?>"
        value="<?php echo esc_attr($payload['url']); ?>"
        placeholder="https://www.youtube.com/watch?v=…"
    />
    <p class="description">
        <?php echo esc_html__('youtube.com/watch, youtu.be, Shorts, or an embed URL.', 'gp-youtube'); ?>
    </p>
    <?php if ($payload['url'] !== '' && !$payload['valid']) : ?>
        <p><strong><?php echo esc_html__('That URL does not contain a YouTube video id.', 'gp-youtube'); ?></strong></p>
    <?php elseif ($payload['valid']) : ?>
        <p class="description">
            <?php echo esc_html__('Video ID:', 'gp-youtube'); ?>
            <code><?php echo esc_html((string) $payload['videoId']); ?></code>
        </p>
        <div style="max-width:480px;aspect-ratio:16/9;background:#000;margin-top:8px;">
            <iframe
                src="<?php echo esc_url((string) $payload['embedUrl']); ?>"
                title="<?php echo esc_attr__('YouTube preview', 'gp-youtube'); ?>"
                allow="accelerometer; autoplay; clipboard-write; encrypted-media; gyroscope; picture-in-picture; web-share"
                allowfullscreen
                loading="lazy"
                style="display:block;width:100%;height:100%;border:0;"
            ></iframe>
        </div>
    <?php endif; ?>
    <?php
}

/**
 * Save the URL from the meta box. REST and GraphQL writes use registered post meta.
 *
 * @param int $post_id
 */
function gp_youtube_save($post_id): void {
    if (defined('DOING_AUTOSAVE') && DOING_AUTOSAVE) {
        return;
    }
    if (wp_is_post_revision($post_id) || wp_is_post_autosave($post_id)) {
        return;
    }
    $nonce = $_POST['gp_youtube_nonce'] ?? '';
    if (!is_string($nonce) || !wp_verify_nonce(sanitize_text_field(wp_unslash($nonce)), 'gp_youtube_save')) {
        return;
    }
    if (!current_user_can('edit_post', $post_id)) {
        return;
    }

    $post_type = get_post_type($post_id);
    if (!is_string($post_type) || !isset($GLOBALS['gp_youtube_attachments'][$post_type])) {
        return;
    }

    $meta_key = $GLOBALS['gp_youtube_attachments'][$post_type]['meta_key'];
    $raw = $_POST[$meta_key] ?? '';
    update_post_meta($post_id, $meta_key, gp_youtube_sanitize_url(is_string($raw) ? wp_unslash($raw) : ''));
}
add_action('save_post', 'gp_youtube_save');
