'use strict';
const test = require('node:test');
const assert = require('node:assert');
const fs = require('node:fs');
const DojoWasm = require('../dojo-wasm.js');
const DojoStorage = require('../storage.js');
const http = require('../storage/http.js');
const { createFakeApi } = require('./storage-fake-http-api.js');
const { checkWasmFresh } = require('./loader.js');

const COURSE = 'demo';
const API_BASE = '/api/v1/progress';
let dojo;

test.before(async () => {
  dojo = await DojoWasm.load(fs.readFileSync(checkWasmFresh()));
});

function makeStore(api) {
  const provider = http.create({ apiBase: API_BASE, sessionUrl: '/api/v1/session', fetch: api.fetch });
  const warnings = [];
  const store = DojoStorage.createStore({
    courseId: COURSE,
    dojo: dojo,
    now: () => 1000000,
    localStorage: mockLocal(),
    storageProvider: provider,
    onStatus: () => {},
    onRemoteChange: () => {},
    onWarn: (where, err) => warnings.push({ where, err }),
    random: () => 0,
    setTimeoutFn: () => 1,
    clearTimeoutFn: () => {}
  });
  return { store, warnings };
}

function why(t) {
  return JSON.stringify([t.store.reason, t.warnings.map((w) => [w.where, String(w.err && (w.err.message || w.err.code))])]);
}

function mockLocal() {
  const m = new Map();
  return { getItem: (k) => (m.has(k) ? m.get(k) : null), setItem: (k, v) => { m.set(k, v); } };
}

// A real store over the HTTP provider and the fake host API: the store must reach 'cloud', not fall back to local.
test('store with the HTTP provider reaches cloud status', async () => {
  const api = createFakeApi({ course: COURSE, apiBase: API_BASE, sessionUrl: '/api/v1/session' });
  const t = makeStore(api);
  await t.store.load();
  await new Promise((r) => setImmediate(r));
  assert.strictEqual(t.store.status, 'cloud', why(t));
});

// The store writes without a version; the provider must send the one it read, for the first and the next write.
test('store writes twice through the HTTP provider and a second store reads the result', async () => {
  const api = createFakeApi({ course: COURSE, apiBase: API_BASE, sessionUrl: '/api/v1/session' });
  const a = makeStore(api);
  await a.store.load();
  await new Promise((r) => setImmediate(r));
  a.store.update((d) => { d.items = { q1: { ok: true } }; });
  await a.store.flush();
  assert.strictEqual(a.store.status, 'cloud', why(a));
  a.store.update((d) => { d.items = { q1: { ok: true }, q2: { ok: true } }; });
  await a.store.flush();
  assert.strictEqual(a.store.status, 'cloud', why(a));
  const b = makeStore(api);
  await b.store.load();
  await new Promise((r) => setImmediate(r));
  assert.strictEqual(b.store.status, 'cloud', why(b));
  assert.deepStrictEqual(Object.keys(b.store.doc.items || {}).sort(), ['q1', 'q2']);
});
