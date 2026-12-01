import { createHmac, randomBytes } from 'node:crypto'

/**
 * Authenticate a WooCommerce REST request (server only: it uses the consumer secret).
 *
 * WooCommerce takes the key and secret directly only over HTTPS. Over plain HTTP
 * (local development) it requires a one-legged OAuth 1.0a signature, so a
 * key/secret sent in the URL gets 401 there. This signs http: requests and sends
 * an Authorization header for https: ones.
 *
 * The signature is built the way WooCommerce checks it (WC_REST_Authentication):
 * query parameters sorted by name, each `name=value` (both RFC 3986 encoded)
 * encoded again and joined with %26. Sign the URL WordPress knows as its home
 * (NEXT_PUBLIC_WP_API_URL at the site address); a different host or port gives
 * "Invalid signature".
 */
export function wcAuth(
  input: string | URL,
  method: string,
  consumerKey: string,
  consumerSecret: string,
): { url: string; headers: Record<string, string> } {
  const url = new URL(input)

  if (url.protocol === 'https:') {
    const token = Buffer.from(`${consumerKey}:${consumerSecret}`).toString('base64')
    return { url: url.toString(), headers: { Authorization: `Basic ${token}` } }
  }

  const oauth: Record<string, string> = {
    oauth_consumer_key: consumerKey,
    oauth_nonce: randomBytes(16).toString('hex'),
    oauth_signature_method: 'HMAC-SHA256',
    oauth_timestamp: String(Math.floor(Date.now() / 1000)),
  }
  for (const [name, value] of Object.entries(oauth)) url.searchParams.set(name, value)

  const params = [...url.searchParams.entries()]
    .sort(([a], [b]) => (a < b ? -1 : a > b ? 1 : 0))
    .map(([name, value]) => encode(`${encode(name)}=${encode(value)}`))
    .join('%26')
  const base = `${url.origin}${url.pathname}`
  const toSign = `${method.toUpperCase()}&${encode(base)}&${params}`
  const signature = createHmac('sha256', `${consumerSecret}&`).update(toSign).digest('base64')
  url.searchParams.set('oauth_signature', signature)

  return { url: url.toString(), headers: {} }
}

/** PHP rawurlencode: everything but A-Z a-z 0-9 - _ . ~ */
function encode(value: string): string {
  return encodeURIComponent(value).replace(/[!'()*]/g, (c) => `%${c.charCodeAt(0).toString(16).toUpperCase()}`)
}
