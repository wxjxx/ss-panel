import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { dirname, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';
import { createRequire } from 'node:module';
import vm from 'node:vm';
import ts from 'typescript';

const root = resolve(dirname(fileURLToPath(import.meta.url)), '..');
const require = createRequire(import.meta.url);

function loadTsModule(path) {
  const filename = resolve(root, path);
  const source = readFileSync(filename, 'utf8');
  const compiled = ts.transpileModule(source, {
    compilerOptions: {
      module: ts.ModuleKind.CommonJS,
      target: ts.ScriptTarget.ES2022,
      esModuleInterop: true,
    },
    fileName: filename,
  }).outputText;
  const exports = {};
  const context = vm.createContext({
    exports,
    module: { exports },
    require,
    console,
    Headers,
    Response,
  });
  vm.runInContext(compiled, context, { filename });
  return context.module.exports;
}

const { createAuthRequester } = loadTsModule('src/core/authRequest.ts');

async function testRefreshesBeforeExpiry() {
  const calls = [];
  let auth = {
    token: 'old-token',
    refreshToken: 'refresh-token',
    expiresAt: Date.now() + 10_000,
    username: 'admin',
    role: 'admin',
  };

  const requester = createAuthRequester({
    baseUrl: 'http://server.test',
    getAuth: () => auth,
    setAuth: (next) => { auth = next; },
    clearAuth: () => { auth = { token: null, refreshToken: null, expiresAt: null, username: null, role: null }; },
    refreshSkewMs: 60_000,
    fetchImpl: async (url, init = {}) => {
      calls.push({ url: String(url), auth: init.headers?.Authorization });
      if (String(url).endsWith('/api/auth/refresh')) {
        return Response.json({
          token: 'new-token',
          refreshToken: 'refresh-token-2',
          expiresAt: Date.now() + 300_000,
          role: 'admin',
        });
      }
      return Response.json({ ok: true });
    },
  });

  const res = await requester('/api/items');
  assert.deepEqual(await res.json(), { ok: true });
  assert.deepEqual(calls.map((call) => call.url), [
    'http://server.test/api/auth/refresh',
    'http://server.test/api/items',
  ]);
  assert.equal(calls[1].auth, 'Bearer new-token');
  assert.equal(auth.token, 'new-token');
}

async function testRetriesOnceAfter401() {
  const calls = [];
  let itemCalls = 0;
  let auth = {
    token: 'expired-token',
    refreshToken: 'refresh-token',
    expiresAt: Date.now() + 300_000,
    username: 'admin',
    role: 'admin',
  };

  const requester = createAuthRequester({
    baseUrl: 'http://server.test/',
    getAuth: () => auth,
    setAuth: (next) => { auth = next; },
    clearAuth: () => { auth = { token: null, refreshToken: null, expiresAt: null, username: null, role: null }; },
    fetchImpl: async (url, init = {}) => {
      calls.push({ url: String(url), auth: init.headers?.Authorization });
      if (String(url).endsWith('/api/auth/refresh')) {
        return Response.json({
          token: 'retry-token',
          refreshToken: 'refresh-token-2',
          expiresAt: Date.now() + 300_000,
          role: 'admin',
        });
      }
      itemCalls += 1;
      return itemCalls === 1
        ? new Response(JSON.stringify({ error: 'Invalid or expired token' }), { status: 401 })
        : Response.json([{ id: 'ok' }]);
    },
  });

  const res = await requester('/api/items');
  assert.deepEqual(await res.json(), [{ id: 'ok' }]);
  assert.deepEqual(calls.map((call) => call.url), [
    'http://server.test/api/items',
    'http://server.test/api/auth/refresh',
    'http://server.test/api/items',
  ]);
  assert.equal(calls[2].auth, 'Bearer retry-token');
}

await testRefreshesBeforeExpiry();
await testRetriesOnceAfter401();

console.log('auth refresh tests passed');
