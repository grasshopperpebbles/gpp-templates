import { createApi, SignedOut } from './api';
import type { TokenPair, TokenStore } from './tokens';

function memoryStore(initial: TokenPair | null): TokenStore & { value: TokenPair | null } {
  const s = {
    value: initial,
    get: async () => s.value,
    set: async (t: TokenPair) => {
      s.value = t;
    },
    clear: async () => {
      s.value = null;
    },
  };
  return s;
}

type Call = { url: string; init: RequestInit };
const json = (status: number, body: unknown) =>
  new Response(JSON.stringify(body), { status, headers: { 'Content-Type': 'application/json' } });
const auth = (c: Call) => (c.init.headers as Record<string, string>).Authorization;

function setup(initial: TokenPair | null, responder: (c: Call, n: number) => Response | Promise<Response>) {
  const calls: Call[] = [];
  const fetchFn = (async (url: string, init: RequestInit = {}) => {
    const call = { url, init };
    calls.push(call);
    return responder(call, calls.length);
  }) as unknown as typeof fetch;
  const tokens = memoryStore(initial);
  const api = createApi({ baseUrl: 'http://x/api/v1', tokens, fetch: fetchFn });
  return { api, tokens, calls };
}

const A1R1 = { access: 'A1', refresh: 'R1' };

test('request sends the access token', async () => {
  const { api, calls } = setup(A1R1, () => json(200, { success: true, data: { id: '1' } }));
  await api.request('/auth/me');
  expect(calls[0].url).toBe('http://x/api/v1/auth/me');
  expect(auth(calls[0])).toBe('Bearer A1');
});

test('a 401 refreshes once, stores the new pair and retries', async () => {
  const { api, tokens, calls } = setup(A1R1, (c, n) => {
    if (n === 1) return json(401, { success: false, error: { message: 'Expired' } });
    if (c.url.endsWith('/auth/refresh'))
      return json(200, { success: true, data: { access_token: 'A2', refresh_token: 'R2', token_type: 'bearer' } });
    return json(200, { success: true, data: { name: 'Sam' } });
  });
  const result = await api.request<{ name: string }>('/auth/me');
  expect(result).toEqual({ name: 'Sam' });
  expect(calls).toHaveLength(3);
  expect(calls[1].url).toBe('http://x/api/v1/auth/refresh');
  expect(JSON.parse(calls[1].init.body as string)).toEqual({ refresh_token: 'R1' });
  expect(auth(calls[2])).toBe('Bearer A2');
  expect(tokens.value).toEqual({ access: 'A2', refresh: 'R2' });
});

test('a refused refresh signs the person out and does not loop', async () => {
  const { api, tokens, calls } = setup(A1R1, () => json(401, { success: false, error: { message: 'No' } }));
  await expect(api.request('/auth/me')).rejects.toBeInstanceOf(SignedOut);
  await expect(api.request('/auth/me')).rejects.toThrow('Please sign in again.');
  expect(calls.filter((c) => c.url.endsWith('/auth/refresh'))).toHaveLength(1);
  expect(tokens.value).toBeNull();
});

test('a network failure gives a friendly message and keeps the sign-in', async () => {
  const { api, tokens } = setup(A1R1, () => {
    throw new TypeError('Network request failed');
  });
  await expect(api.request('/auth/me')).rejects.toThrow(
    "Can't reach your app's sign-in right now. Check that this phone is on the same Wi-Fi as your computer."
  );
  expect(tokens.value).toEqual(A1R1);
});

test('signOut sends the refresh token and clears even if that fails', async () => {
  const { api, tokens, calls } = setup(A1R1, () => {
    throw new TypeError('Network request failed');
  });
  await api.signOut();
  expect(calls[0].url).toBe('http://x/api/v1/auth/logout');
  expect(JSON.parse(calls[0].init.body as string)).toEqual({ refresh_token: 'R1' });
  expect(tokens.value).toBeNull();
});

test('signIn stores the pair; createAccount sends name, email and password', async () => {
  const pair = { access_token: 'A9', refresh_token: 'R9', token_type: 'bearer' };
  const { api, tokens, calls } = setup(null, (c) =>
    json(200, { success: true, data: c.url.endsWith('/register') ? { user: { id: '1' }, ...pair } : pair })
  );
  await api.signIn('a@b.co', 'pw123456');
  expect(JSON.parse(calls[0].init.body as string)).toEqual({ email: 'a@b.co', password: 'pw123456' });
  expect(tokens.value).toEqual({ access: 'A9', refresh: 'R9' });
  await tokens.clear();
  await api.createAccount('Sam', 'a@b.co', 'pw123456');
  expect(calls[1].url).toBe('http://x/api/v1/auth/register');
  expect(JSON.parse(calls[1].init.body as string)).toEqual({ name: 'Sam', email: 'a@b.co', password: 'pw123456' });
  expect(tokens.value).toEqual({ access: 'A9', refresh: 'R9' });
});

test('a wrong password shows the server message', async () => {
  const { api } = setup(null, () =>
    json(401, { success: false, error: { message: 'Invalid email or password', statusCode: 401 } })
  );
  await expect(api.signIn('a@b.co', 'x')).rejects.toThrow('Invalid email or password');
});

test('a turned-down form shows the reason, not the general message', async () => {
  const { api } = setup(null, () =>
    json(400, {
      success: false,
      error: {
        message: 'Validation failed. Please check your input.',
        details: { validation: [{ field: 'password', message: 'Password must be at least 8 characters' }] },
      },
    })
  );
  await expect(api.createAccount('Sam', 'a@b.co', 'test12')).rejects.toThrow(
    'Password must be at least 8 characters'
  );
});

test('a refresh that fails for another reason keeps the sign-in', async () => {
  const { api, tokens } = setup(A1R1, (c) =>
    c.url.endsWith('/auth/refresh')
      ? json(503, { success: false, error: { message: 'Unavailable' } })
      : json(401, { success: false, error: { message: 'Expired' } })
  );
  await expect(api.request('/auth/me')).rejects.toThrow(
    "Can't reach your app's sign-in right now. Check that this phone is on the same Wi-Fi as your computer."
  );
  expect(tokens.value).toEqual(A1R1);
});
