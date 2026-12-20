import type { TokenPair, TokenStore } from './tokens';

const KEY = 'sign-in';

export const tokenStore: TokenStore = {
  async get() {
    const raw = globalThis.localStorage?.getItem(KEY);
    return raw ? (JSON.parse(raw) as TokenPair) : null;
  },
  async set(t) {
    globalThis.localStorage?.setItem(KEY, JSON.stringify(t));
  },
  async clear() {
    globalThis.localStorage?.removeItem(KEY);
  },
};
