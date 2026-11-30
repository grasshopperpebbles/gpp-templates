/**
 * WordPress address for the headless Next.js packs.
 *
 * Order: `NEXT_PUBLIC_WP_API_URL` (WooCommerce REST base), then
 * `NEXT_PUBLIC_WORDPRESS_URL` (the origin `next_to_wordpress` already writes),
 * then the GraphQL endpoint's origin. The fallback is port 8081, which is
 * what the CMS packs publish (`WP_PORT` default). Paths are stripped off the
 * configured URL so a subdirectory install keeps its prefix.
 */

const FALLBACK_ORIGIN = 'http://localhost:8081'

function stripApiPath(value: string): string | null {
  try {
    const url = new URL(value)
    const path = url.pathname
      .replace(/\/$/, '')
      .replace(/\/wc\/v3$/, '')
      .replace(/\/wp\/v2$/, '')
      .replace(/\/graphql$/, '')
      .replace(/\/$/, '')
    return `${url.origin}${path}`
  } catch {
    return null
  }
}

/** `http://host:port` or `https://host`, with no path. */
export function getWordPressOrigin(): string {
  try {
    return new URL(getWordPressJsonBase()).origin
  } catch {
    return FALLBACK_ORIGIN
  }
}

/** REST root, for example `http://localhost:8081/wp-json`. */
export function getWordPressJsonBase(): string {
  const fromWc = process.env.NEXT_PUBLIC_WP_API_URL
  if (fromWc) {
    const stripped = stripApiPath(fromWc)
    if (stripped) return stripped
  }

  const fromOrigin = process.env.NEXT_PUBLIC_WORDPRESS_URL
  if (fromOrigin) {
    try {
      return `${new URL(fromOrigin).origin}/wp-json`
    } catch {
      // Ignore a malformed origin and try the GraphQL URL.
    }
  }

  const fromGraphql = process.env.NEXT_PUBLIC_GRAPHQL_ENDPOINT
  if (fromGraphql) {
    try {
      return `${new URL(fromGraphql).origin}/wp-json`
    } catch {
      // Ignore a malformed GraphQL URL and use the fallback.
    }
  }

  return `${FALLBACK_ORIGIN}/wp-json`
}

/** WordPress core REST base, always ending in `/wp/v2`. */
export function getWordPressV2Base(): string {
  return `${getWordPressJsonBase()}/wp/v2`
}

/**
 * WooCommerce REST base. When `NEXT_PUBLIC_WP_API_URL` is set it is used as
 * given. Otherwise it is built from the JSON root.
 */
export function getWooCommerceV3Base(): string {
  const configured = process.env.NEXT_PUBLIC_WP_API_URL
  if (configured) {
    try {
      const url = new URL(configured)
      return `${url.origin}${url.pathname}`.replace(/\/$/, '')
    } catch {
      // Fall through to the constructed base.
    }
  }
  return `${getWordPressJsonBase()}/wc/v3`
}

/** WPGraphQL URL. Uses the env value when set, otherwise the WordPress origin. */
export function getGraphQLEndpoint(): string {
  const configured = process.env.NEXT_PUBLIC_GRAPHQL_ENDPOINT
  if (configured) return configured.replace(/\/$/, '')
  return `${getWordPressOrigin()}/graphql`
}
