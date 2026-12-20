import type { TokenPair, TokenStore } from './tokens';

/** Thrown when the person has to sign in again. */
export class SignedOut extends Error {
  constructor() {
    super('Please sign in again.');
    this.name = 'SignedOut';
  }
}

export const CANT_REACH =
  "Can't reach your app's sign-in right now. Check that this phone is on the same Wi-Fi as your computer.";

export type User = { id: string; email: string; name: string };

type Options = { baseUrl: string; tokens: TokenStore; fetch?: typeof fetch };
type ServerPair = { access_token: string; refresh_token: string };

export function createApi({ baseUrl, tokens, fetch: fetchFn = fetch }: Options) {
  async function send(path: string, init: RequestInit, access?: string): Promise<Response> {
    const headers: Record<string, string> = {
      'Content-Type': 'application/json',
      ...((init.headers as Record<string, string>) ?? {}),
    };
    if (access) headers.Authorization = `Bearer ${access}`;
    try {
      return await fetchFn(`${baseUrl}${path}`, { ...init, headers });
    } catch {
      throw new Error(CANT_REACH);
    }
  }

  async function read<T>(res: Response): Promise<T> {
    const body = await res.json().catch(() => null);
    if (!res.ok) {
      throw new Error(body?.error?.message ?? 'Something went wrong. Please try again.');
    }
    return body?.data as T;
  }

  const post = (path: string, body: unknown) =>
    send(path, { method: 'POST', body: JSON.stringify(body) });

  async function saveFrom(res: Response): Promise<void> {
    const data = await read<ServerPair>(res);
    await tokens.set({ access: data.access_token, refresh: data.refresh_token });
  }

  async function refresh(current: TokenPair): Promise<TokenPair> {
    const res = await post('/auth/refresh', { refresh_token: current.refresh });
    if (!res.ok) {
      await tokens.clear();
      throw new SignedOut();
    }
    const data = await read<ServerPair>(res);
    const next = { access: data.access_token, refresh: data.refresh_token };
    await tokens.set(next);
    return next;
  }

  async function request<T>(path: string, init: RequestInit = {}): Promise<T> {
    const current = await tokens.get();
    if (!current) throw new SignedOut();
    let res = await send(path, init, current.access);
    if (res.status === 401) {
      const next = await refresh(current);
      res = await send(path, init, next.access);
      if (res.status === 401) {
        await tokens.clear();
        throw new SignedOut();
      }
    }
    return read<T>(res);
  }

  return {
    request,
    async signIn(email: string, password: string) {
      await saveFrom(await post('/auth/login', { email, password }));
    },
    async createAccount(name: string, email: string, password: string) {
      await saveFrom(await post('/auth/register', { name, email, password }));
    },
    async signOut() {
      const current = await tokens.get();
      try {
        if (current) await post('/auth/logout', { refresh_token: current.refresh });
      } catch {
        // Signing out on this phone works even when the server can't be reached.
      }
      await tokens.clear();
    },
    me: () => request<User>('/auth/me'),
    hasSignIn: async () => (await tokens.get()) !== null,
  };
}

export type Api = ReturnType<typeof createApi>;
