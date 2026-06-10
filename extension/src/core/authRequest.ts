import type { AuthState, LoginResponse } from './types';

type FetchLike = (input: RequestInfo | URL, init?: RequestInit) => Promise<Response>;

export interface AuthRequesterOptions {
  baseUrl: string;
  getAuth: () => AuthState;
  setAuth: (auth: AuthState) => void;
  clearAuth: () => void;
  fetchImpl?: FetchLike;
  refreshSkewMs?: number;
}

function cleanBaseUrl(baseUrl: string): string {
  return baseUrl.replace(/\/$/, '');
}

function toHeaderRecord(headers?: HeadersInit): Record<string, string> {
  if (!headers) return {};
  if (headers instanceof Headers) {
    const out: Record<string, string> = {};
    headers.forEach((value, key) => { out[key] = value; });
    return out;
  }
  if (Array.isArray(headers)) {
    return Object.fromEntries(headers);
  }
  return { ...headers };
}

function shouldRefresh(auth: AuthState, skewMs: number): boolean {
  return !!auth.refreshToken && !!auth.expiresAt && auth.expiresAt - Date.now() <= skewMs;
}

export function createAuthRequester(options: AuthRequesterOptions) {
  const fetchImpl = options.fetchImpl ?? fetch.bind(globalThis);
  const refreshSkewMs = options.refreshSkewMs ?? 2 * 60 * 1000;
  const baseUrl = cleanBaseUrl(options.baseUrl);
  let refreshPromise: Promise<boolean> | null = null;

  async function refreshToken(): Promise<boolean> {
    const auth = options.getAuth();
    if (!auth.refreshToken) return false;
    if (!refreshPromise) {
      refreshPromise = fetchImpl(`${baseUrl}/api/auth/refresh`, {
        method: 'POST',
        headers: { 'Content-Type': 'application/json' },
        body: JSON.stringify({ refresh_token: auth.refreshToken }),
      })
        .then(async (res) => {
          if (!res.ok) {
            options.clearAuth();
            return false;
          }
          const data: LoginResponse = await res.json();
          options.setAuth({
            token: data.token,
            refreshToken: data.refreshToken,
            expiresAt: data.expiresAt,
            username: auth.username,
            role: data.role || auth.role,
          });
          return true;
        })
        .catch(() => {
          options.clearAuth();
          return false;
        })
        .finally(() => {
          refreshPromise = null;
        });
    }
    return refreshPromise;
  }

  async function request(path: string, init: RequestInit = {}, retry = true): Promise<Response> {
    if (shouldRefresh(options.getAuth(), refreshSkewMs)) {
      await refreshToken();
    }

    const auth = options.getAuth();
    const headers = toHeaderRecord(init.headers);
    if (auth.token) {
      headers.Authorization = `Bearer ${auth.token}`;
    }

    const res = await fetchImpl(`${baseUrl}${path}`, {
      ...init,
      headers,
    });

    if (res.status === 401 && retry && await refreshToken()) {
      return request(path, init, false);
    }
    if (res.status === 401) {
      options.clearAuth();
    }
    return res;
  }

  return request;
}
