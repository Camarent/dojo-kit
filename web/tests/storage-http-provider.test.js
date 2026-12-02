'use strict';
const nodeTest = require('node:test');
const assert = require('node:assert');
const { createFakeApi } = require('./storage-fake-http-api.js');
const http = require('../storage/http.js');
const parts = require('../storage/parts.js');
const adapters = require('../storage/adapters.js');

const COURSE = 'http-extra-course';
const KEY = 'progress';
const LOGIN = '/auth/login?return_to=';

/*
 * Harness over the fake host HTTP API. Every request is logged in h.calls. failNext(h, method, status, body)
 * and networkFail(h, method) answer the next request with that method instead of the fake (the fake has no 500,
 * no 401-on-write injection and no per-method filter), so each HTTP status row is exact.
 */
function harness(apiBase) {
  const api = createFakeApi({ course: COURSE, apiBase: apiBase, sessionUrl: apiBase + '/session' });
  const calls = [];
  const queue = [];
  function fetch(url, init) {
    const method = String((init && init.method) || 'GET').toUpperCase();
    calls.push({ method: method, url: String(url), headers: (init && init.headers) || {} });
    const i = queue.findIndex((q) => q.method === method);
    if (i !== -1) return queue.splice(i, 1)[0].make();
    return api.fetch(url, init);
  }
  return { api: api, calls: calls, queue: queue, fetch: fetch, apiBase: apiBase, sessionUrl: apiBase + '/session' };
}

function response(status, body) {
  return { ok: status >= 200 && status < 300, status: status, headers: { get: () => null }, json: () => Promise.resolve(body) };
}

function failNext(h, method, status, body) {
  h.queue.push({ method: method, make: () => Promise.resolve(response(status, body)) });
}

function networkFail(h, method) {
  h.queue.push({ method: method, make: () => Promise.reject(new TypeError('network down')) });
}

function countCalls(h, method, url) {
  return h.calls.filter((c) => c.method === method && (url === undefined || c.url === url)).length;
}

function makeProvider(h, extra) {
  return http.create(Object.assign({ apiBase: h.apiBase, sessionUrl: h.sessionUrl, fetch: h.fetch, currentPath: () => '/course' }, extra));
}

/** Opens KEY, then writes once: the CSRF token is cached and the doc sits at v1. */
async function primed(extra) {
  const h = harness('/api');
  const provider = makeProvider(h, extra);
  const opened = await provider.openRef({ courseId: COURSE, key: KEY });
  await opened.ref.set({ a: 1 }, 0);
  return { h: h, provider: provider, ref: opened.ref };
}

/** Replaces globalThis.location for one test; restored when the test ends. */
function stubLocation(t, pathname) {
  const had = Object.getOwnPropertyDescriptor(globalThis, 'location');
  Object.defineProperty(globalThis, 'location', { value: { pathname: pathname }, configurable: true, writable: true });
  t.after(() => {
    if (had) Object.defineProperty(globalThis, 'location', had);
    else delete globalThis.location;
  });
}

const isUnavailableBare = (e) => e.code === 'unavailable' && !('detail' in e);

nodeTest('http: 412 on a stale write is refused as a conflict', async () => {
  const { ref } = await primed();
  await assert.rejects(ref.set({ a: 2 }, 0), (e) => e.kind === 'refused' && e.code === 'conflict');
});

nodeTest('http: 401 on a write is absent (signed-out) with a login URL for the current path', async () => {
  const { h, ref, provider } = await primed();
  h.api.setSession(false);
  const want = LOGIN + encodeURIComponent('/course');
  await assert.rejects(ref.set({ a: 2 }, 1), (e) => e.kind === 'absent' && e.step === 'signed-out' && e.loginUrl === want);
  assert.strictEqual(provider.loginUrl(), want);
});

nodeTest('http: 401 login URL reads the current path from the stubbed location when no currentPath is given', async (t) => {
  stubLocation(t, '/course/unit 2');
  const { h, ref, provider } = await primed({ currentPath: undefined });
  h.api.setSession(false);
  const want = LOGIN + encodeURIComponent('/course/unit 2');
  await assert.rejects(ref.set({ a: 2 }, 1), (e) => e.kind === 'absent' && e.step === 'signed-out' && e.loginUrl === want);
  assert.strictEqual(provider.loginUrl(), want);
});

nodeTest('http: a network failure on a write is unavailable with no detail', async () => {
  const { h, ref } = await primed();
  networkFail(h, 'PUT');
  await assert.rejects(ref.set({ a: 2 }, 1), isUnavailableBare);
});

nodeTest('http: 500 on a write is unavailable with no detail', async () => {
  const { h, ref } = await primed();
  failNext(h, 'PUT', 500, { error: 'internal' });
  await assert.rejects(ref.set({ a: 2 }, 1), isUnavailableBare);
});

nodeTest('http: 429 on a write is unavailable with no detail', async () => {
  const { h, ref } = await primed();
  failNext(h, 'PUT', 429, { error: 'rate-limited' });
  await assert.rejects(ref.set({ a: 2 }, 1), isUnavailableBare);
});

for (const [status, error] of [[400, 'bad-if-match'], [404, 'not-found'], [413, 'too-large'], [428, 'precondition-required']]) {
  nodeTest(`http: ${status} on a write is unavailable with detail = server code ${error}`, async () => {
    const { h, ref } = await primed();
    failNext(h, 'PUT', status, { error: error });
    await assert.rejects(ref.set({ a: 2 }, 1), (e) => e.code === 'unavailable' && e.detail === error);
  });
}

nodeTest('http: a 403 csrf on a write refetches the session once, and the retry succeeds', async () => {
  const h = harness('/api');
  const provider = makeProvider(h);
  const opened = await provider.openRef({ courseId: COURSE, key: KEY });
  failNext(h, 'PUT', 403, { error: 'csrf' });
  await opened.ref.set({ a: 1 }, 0);
  assert.strictEqual(countCalls(h, 'GET', h.sessionUrl), 2);
  assert.strictEqual(countCalls(h, 'PUT'), 2);
  const again = await provider.openRef({ courseId: COURSE, key: KEY });
  assert.deepStrictEqual(again.snap.data(), { a: 1 });
});

nodeTest('http: two 403 csrf in a row on a write are unavailable with no detail', async () => {
  const h = harness('/api');
  const provider = makeProvider(h);
  const opened = await provider.openRef({ courseId: COURSE, key: KEY });
  failNext(h, 'PUT', 403, { error: 'csrf' });
  failNext(h, 'PUT', 403, { error: 'csrf' });
  await assert.rejects(opened.ref.set({ a: 1 }, 0), isUnavailableBare);
  assert.strictEqual(countCalls(h, 'GET', h.sessionUrl), 2);
  assert.strictEqual(countCalls(h, 'PUT'), 2);
});

nodeTest('http: a second create on another apiBase leaves the first provider unchanged', async () => {
  const a = harness('/api');
  const b = harness('/other');
  const p1 = makeProvider(a);
  const p2 = makeProvider(b);
  const o1 = await p1.openRef({ courseId: COURSE, key: KEY });
  await o1.ref.set({ a: 1 }, 0);
  const o2 = await p2.openRef({ courseId: COURSE, key: KEY });
  await o2.ref.set({ b: 2 }, 0);
  const again = await p1.openRef({ courseId: COURSE, key: KEY });
  assert.deepStrictEqual(again.snap.data(), { a: 1 });
  assert.ok(a.calls.every((c) => c.url.indexOf('/api/') === 0));
  assert.ok(b.calls.every((c) => c.url.indexOf('/other/') === 0));
  assert.strictEqual(p1.loginUrl(), LOGIN + encodeURIComponent('/course'));
});

nodeTest('http: a split body round-trips through part docs, and every PUT carries If-Match', async () => {
  const h = harness('/api');
  const provider = makeProvider(h);
  const body = {
    v: 1, course: COURSE, t: 7, resetAt: 0, settings: {},
    items: { a: { s: 'x'.repeat(40) }, b: { s: 'y'.repeat(40) }, c: { s: 'z'.repeat(40) } }
  };
  const split = parts.splitItems(body, 130);
  assert.ok(split && split.parts.length > 1);
  const opened = await provider.openRef({ courseId: COURSE, key: KEY });
  for (let k = 0; k < split.parts.length; k++) await opened.partRef(k + 1).set(split.parts[k], 0);
  await opened.ref.set(split.main, 0);
  const again = await provider.openRef({ courseId: COURSE, key: KEY });
  assert.strictEqual(again.partSnaps.length, split.parts.length);
  const merged = parts.assemble(again.snap.data(), again.partSnaps.map((s) => s.data()), (acc, p) => {
    Object.assign(acc.items, p.items);
    return acc;
  });
  assert.deepStrictEqual(merged, body);
  const puts = h.calls.filter((c) => c.method === 'PUT');
  assert.strictEqual(puts.length, split.parts.length + 1);
  assert.ok(puts.every((c) => 'If-Match' in c.headers));
});

nodeTest('http: setWithRetry retries an injected 503 on the http ref and then saves', async () => {
  const h = harness('/api');
  const provider = makeProvider(h);
  const opened = await provider.openRef({ courseId: COURSE, key: KEY });
  failNext(h, 'PUT', 503, { error: 'unavailable' });
  // setWithRetry writes with no version; this ref binds the version the writer read, as the provider requires.
  const ref = { set: (body) => opened.ref.set(body, opened.snap.version) };
  const store = {
    courseId: COURSE,
    random: () => 0,
    setTimer: (fn) => setImmediate(fn),
    clearTimer: (hd) => clearImmediate(hd),
    retryTimer: null,
    retryCancel: null,
    ref: ref,
    warn() {},
  };
  await adapters.dbAdapter(store).setWithRetry(ref, { v: 1, t: 9 });
  const again = await provider.openRef({ courseId: COURSE, key: KEY });
  assert.deepStrictEqual(again.snap.data(), { v: 1, t: 9 });
  assert.strictEqual(countCalls(h, 'PUT'), 2);
});

nodeTest('http: learn-platform session shape {user, csrf_token} gives the CSRF token and the write succeeds', async () => {
  const h = harness('/api');
  const sent = [];
  const fetch = (url, init) => {
    if (String(url) === h.sessionUrl) return Promise.resolve(response(200, { user: { sub: 's' }, csrf_token: 'srv-tok' }));
    if (init && init.method === 'PUT') {
      sent.push(init.headers);
      return Promise.resolve(response(200, { version: 1 }));
    }
    return h.fetch(url, init);
  };
  const provider = makeProvider(h, { fetch: fetch });
  const opened = await provider.openRef({ courseId: COURSE, key: KEY });
  await opened.ref.set({ a: 1 }, 0);
  assert.strictEqual(sent[sent.length - 1]['X-CSRF-Token'], 'srv-tok');
});
