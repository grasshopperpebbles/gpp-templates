# GP YouTube

Attach one YouTube URL to a post type. The editor stores the URL you paste. REST and WPGraphQL return the parsed video: id, embed URL, watch URL, and thumbnail.

This plugin does not create a post type. Another plugin opts a post type in.

## Requirements

- WordPress 6.0+
- PHP 8.0+
- WPGraphQL, when you want the GraphQL field (REST works without it)

## Opt in

Add the filter when your plugin loads, before `init` priority 20:

```php
add_filter('gp_youtube_post_types', function (array $types): array {
    $types[] = 'route';
    return $types;
});
```

Or attach it yourself once the post type exists:

```php
add_action('gp_youtube_register', function (): void {
    gp_youtube_attach('route');
});
```

`gp_youtube_attach()` accepts `meta_key` (default `gp_youtube_url`), `label`, `rest_field` (default `youtube`), and `graphql_field` (default `youtube`).

The post type needs `show_in_rest` for the REST field, and `show_in_graphql` plus `graphql_single_name` for the GraphQL field.

## Editor

The post type gains a YouTube box. Paste a watch URL, a youtu.be link, a Shorts URL, or an embed URL. A recognized video shows its id and a preview. An unrecognized URL is kept and marked invalid so it is not thrown away.

## REST

`GET /wp-json/wp/v2/{rest_base}/{id}` includes:

```json
{
  "youtube": {
    "url": "https://www.youtube.com/watch?v=abcdefghijk",
    "videoId": "abcdefghijk",
    "embedUrl": "https://www.youtube.com/embed/abcdefghijk",
    "watchUrl": "https://www.youtube.com/watch?v=abcdefghijk",
    "thumbnailUrl": "https://i.ytimg.com/vi/abcdefghijk/hqdefault.jpg",
    "valid": true
  }
}
```

The raw URL is also post meta (`gp_youtube_url` unless you set `meta_key`) and can be written with the post.

## GraphQL

```graphql
{
  route(id: "…", idType: SLUG) {
    youtube {
      videoId
      embedUrl
      watchUrl
      thumbnailUrl
      valid
    }
  }
}
```

The type name follows the post type's `graphql_single_name`. The field is `youtube`.

## PHP

```php
$video = gp_youtube_from_url('https://youtu.be/abcdefghijk');
$video = gp_youtube_for_post($post_id);
```

`gp_youtube_from_url()` needs no WordPress. It accepts `youtube.com/watch`, `youtu.be`, Shorts, embed, live, `m.youtube.com`, `music.youtube.com`, `youtube-nocookie.com`, a URL without a scheme, and a bare 11-character id.
