'use strict';
const nodeTest = require('node:test');
const assert = require('node:assert');
const { createFakeApi } = require('./storage-fake-http-api.js');

const COURSE = 'c1';
const KEY = 'progress';
const DOC = '/api/' + COURSE + '/docs/' + KEY;
const SESSION = '/api/session';

function setup(opts) {
  const api = createFakeApi(Object.assign({ course: COURSE }, opts || {}));
  return api;
}

async function token(api) {
  const s = await api.fetch(SESSION);
  return (await s.json()).csrfToken;
}

function put(api, body, ifMatch, csrf) {
  const headers = { 'content-type': 'application/json' };
  if (ifMatch !== undefined) headers['If-Match'] = '"' + ifMatch + '"';
  if (csrf !== undefined) headers['X-CSRF-Token'] = csrf;
  return api.fetch(DOC, { method: 'PUT', headers: headers, body: JSON.stringify(body) });
}

nodeTest('GET doc: 200 with ETag v0 for a missing doc', async () => {
  const api = setup();
  const r = await api.fetch(DOC);
  assert.strictEqual(r.status, 200);
  assert.strictEqual(r.ok, true);
  assert.strictEqual(r.headers.get('ETag'), '"v0"');
  assert.deepStrictEqual((await r.json()).body, null);
});

nodeTest('PUT doc: 200 with the new ETag, then GET returns the stored body', async () => {
  const api = setup();
  const csrf = await token(api);
  const r = await put(api, { lessons: 2 }, 'v0', csrf);
  assert.strictEqual(r.status, 200);
  assert.strictEqual(r.headers.get('etag'), '"v1"');
  const g = await api.fetch(DOC);
  assert.strictEqual(g.headers.get('etag'), '"v1"');
  assert.deepStrictEqual((await g.json()).body, { lessons: 2 });
});

nodeTest('PUT with stale If-Match: 412 conflict with current_version', async () => {
  const api = setup();
  const csrf = await token(api);
  await put(api, { a: 1 }, 'v0', csrf);
  const r = await put(api, { a: 2 }, 'v0', csrf);
  assert.strictEqual(r.status, 412);
  assert.strictEqual(r.ok, false);
  assert.deepStrictEqual(await r.json(), { error: 'conflict', current_version: 1 });
});

nodeTest('PUT without If-Match: 428', async () => {
  const api = setup();
  const csrf = await token(api);
  const r = await put(api, { a: 1 }, undefined, csrf);
  assert.strictEqual(r.status, 428);
  assert.strictEqual((await r.json()).error, 'precondition-required');
});

nodeTest('PUT with malformed If-Match: 400', async () => {
  const api = setup();
  const csrf = await token(api);
  const r = await put(api, { a: 1 }, 'bad', csrf);
  assert.strictEqual(r.status, 400);
  assert.strictEqual((await r.json()).error, 'bad-if-match');
});

nodeTest('key not matching the pattern: 404 on GET and PUT', async () => {
  const api = setup();
  const csrf = await token(api);
  const bad = '/api/' + COURSE + '/docs/-bad';
  assert.strictEqual((await api.fetch(bad)).status, 404);
  const r = await api.fetch(bad, { method: 'PUT', headers: { 'X-CSRF-Token': csrf, 'If-Match': '"v0"' }, body: '{}' });
  assert.strictEqual(r.status, 404);
  const long = '/api/' + COURSE + '/docs/' + 'a'.repeat(129);
  assert.strictEqual((await api.fetch(long)).status, 404);
});

nodeTest('signed out: 401 on doc requests', async () => {
  const api = setup();
  const csrf = await token(api);
  api.setSession(false);
  const r = await api.fetch(DOC);
  assert.strictEqual(r.status, 401);
  assert.strictEqual((await put(api, {}, 'v0', csrf)).status, 401);
});

nodeTest('PUT without X-CSRF-Token: 403 csrf', async () => {
  const api = setup();
  const r = await put(api, { a: 1 }, 'v0', undefined);
  assert.strictEqual(r.status, 403);
  assert.strictEqual((await r.json()).error, 'csrf');
});

nodeTest('PUT with stale X-CSRF-Token after re-sign-in: 403 csrf', async () => {
  const api = setup();
  const old = await token(api);
  api.setSession(true);
  const r = await put(api, { a: 1 }, 'v0', old);
  assert.strictEqual(r.status, 403);
  assert.strictEqual((await r.json()).error, 'csrf');
});

nodeTest('injected 412 conflict on the next PUT', async () => {
  const api = setup();
  const csrf = await token(api);
  api.inject('conflict', 1);
  const r = await put(api, { a: 1 }, 'v0', csrf);
  assert.strictEqual(r.status, 412);
  assert.strictEqual((await put(api, { a: 1 }, 'v0', csrf)).status, 200);
});

nodeTest('injected 403 csrf on the next request', async () => {
  const api = setup();
  const csrf = await token(api);
  api.inject('csrf', 1);
  const r = await put(api, { a: 1 }, 'v0', csrf);
  assert.strictEqual(r.status, 403);
  assert.strictEqual((await r.json()).error, 'csrf');
});

nodeTest('injected 429 rate limit', async () => {
  const api = setup();
  api.inject('rate', 1);
  const r = await api.fetch(DOC);
  assert.strictEqual(r.status, 429);
  assert.strictEqual(r.ok, false);
});

nodeTest('injected 5xx server error', async () => {
  const api = setup();
  api.inject('server', 1);
  const r = await api.fetch(DOC);
  assert.strictEqual(r.status, 503);
  assert.strictEqual((await r.json()).error, 'unavailable');
});

nodeTest('injected network failure: fetch rejects', async () => {
  const api = setup();
  api.inject('network', 1);
  await assert.rejects(api.fetch(DOC), TypeError);
  assert.strictEqual((await api.fetch(DOC)).status, 200);
});

nodeTest('PUT body over maxBytes: 413', async () => {
  const api = setup({ maxBytes: 16 });
  const csrf = await token(api);
  const r = await put(api, { text: 'x'.repeat(64) }, 'v0', csrf);
  assert.strictEqual(r.status, 413);
  assert.strictEqual((await r.json()).error, 'too-large');
});

nodeTest('injected 413 on the next PUT', async () => {
  const api = setup();
  const csrf = await token(api);
  api.inject('too-large', 1);
  assert.strictEqual((await put(api, { a: 1 }, 'v0', csrf)).status, 413);
});

nodeTest('calls records method, url, headers and body of each request', async () => {
  const api = setup();
  const csrf = await token(api);
  await put(api, { a: 1 }, 'v0', csrf);
  assert.strictEqual(api.calls.length, 2);
  assert.strictEqual(api.calls[1].method, 'PUT');
  assert.strictEqual(api.calls[1].url, DOC);
  assert.strictEqual(api.calls[1].headers['if-match'], '"v0"');
  assert.strictEqual(api.calls[1].body, '{"a":1}');
});
