import { getGraphQLEndpoint, getWooCommerceV3Base, getWordPressV2Base } from './wp-origin'

// Environment configuration
export const WC_CONSUMER_KEY = process.env.WC_CONSUMER_KEY || 'your_consumer_key_here'
export const WC_CONSUMER_SECRET = process.env.WC_CONSUMER_SECRET || 'your_consumer_secret_here'

export const SITE_CONFIG = {
  name: 'My Store',
  description: 'Your headless WordPress/WooCommerce store description goes here.',
  url: process.env.NEXT_PUBLIC_SITE_URL || 'http://localhost:3004',
  ogImage: '/og-image.jpg',
  links: {
    twitter: 'https://twitter.com',
    github: 'https://github.com',
  },
}

export const API_CONFIG = {
  graphql: getGraphQLEndpoint(),
  woocommerce: getWooCommerceV3Base(),
  wordpress: getWordPressV2Base(),
}

export const DEFAULT_CURRENCY = 'USD'
export const DEFAULT_CURRENCY_SYMBOL = '$'

export const PRODUCTS_PER_PAGE = 12
export const RELATED_PRODUCTS_COUNT = 4