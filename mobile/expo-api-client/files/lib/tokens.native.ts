import * as SecureStore from 'expo-secure-store';
import type { TokenPair, TokenStore } from './tokens';

const KEY = 'sign-in';

export const tokenStore: TokenStore = {
  async get() {
    const raw = await SecureStore.getItemAsync(KEY);
    return raw ? (JSON.parse(raw) as TokenPair) : null;
  },
  async set(t) {
    await SecureStore.setItemAsync(KEY, JSON.stringify(t));
  },
  async clear() {
    await SecureStore.deleteItemAsync(KEY);
  },
};
