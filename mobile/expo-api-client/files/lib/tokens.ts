/**
 * Where the app keeps the sign-in between launches. The phone version (tokens.native.ts)
 * uses the phone's secure storage; the web version (tokens.web.ts) uses the browser.
 * Metro picks the right file for you, so import from '@/lib/tokens'.
 */
export type TokenPair = { access: string; refresh: string };

export interface TokenStore {
  get(): Promise<TokenPair | null>;
  set(t: TokenPair): Promise<void>;
  clear(): Promise<void>;
}

// The real implementation is tokens.native.ts or tokens.web.ts.
export declare const tokenStore: TokenStore;
