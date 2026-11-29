'use strict';
/*
 * In-memory fake of the learn-platform progress API, for tests of the HTTP storage provider.
 * createFakeApi(opts) -> { fetch, inject(kind, n), calls, setSession(signedIn) }
 *   opts.course    course id in the URL (default 'course')
 *   opts.apiBase   API prefix (default '/api')
 *   opts.sessionUrl session URL (default '/api/session')
 *   opts.maxBytes  PUT body limit in characters, over it 413 (default 65536)
 * Routes:
 *   GET {apiBase}/{course}/docs/{key}  -> 200 + ETag "v<N>" (missing doc: v0, body null)
 *   PUT {apiBase}/{course}/docs/{key}  -> needs If-Match "v<N>" (428 missing, 400 malformed,
 *                                        412 {error:'conflict', current_version} when stale),
 *                                        and X-CSRF-Token (403 {error:'csrf'} missing/stale)
 *   GET sessionUrl                     -> 200 {signedIn, csrfToken}
 * Signed out: every doc request 401. Key must match [A-Za-z0-9][A-Za-z0-9._-]{0,127}, else 404.
 * inject(kind, n) fails the next n requests: 'conflict' (412), 'csrf' (403), 'rate' (429),
 * 'server' (503), 'too-large' (413), 'network' (fetch rejects). setSession(s) sets sign-in
 * state and rotates the CSRF token, so an old token becomes stale.
 */

const KEY_RE = /^[A-Za-z0-9][A-Za-z0-9._-]{0,127}$/;
const IF_MATCH_RE = /^"v(\d+)"$/;
const INJECT_KINDS = {
  conflict: { status: 412, body: { error: 'conflict', current_version: 0 } },
  csrf: { status: 403, body: { error: 'csrf' } },
  rate: { status: 429, body: { error: 'rate-limited' } },
  server: { status: 503, body: { error: 'unavailable' } },
  'too-large': { status: 413, body: { error: 'too-large' } },
  network: null
};

function lowerHeaders(h) {
  const out = {};
  if (!h) return out;
  for (const name of Object.keys(h)) out[name.toLowerCase()] = String(h[name]);
  return out;
}

function reply(status, body, headers) {
  const text = body === undefined ? '' : JSON.stringify(body);
  const hdrs = Object.assign({ 'content-type': 'application/json' }, lowerHeaders(headers));
  const res = {
    ok: status >= 200 && status < 300,
    status: status,
    headers: { get(name) { const k = String(name).toLowerCase(); return Object.prototype.hasOwnProperty.call(hdrs, k) ? hdrs[k] : null; } },
    json() { return Promise.resolve(JSON.parse(text)); },
    text() { return Promise.resolve(text); }
  };
  return Promise.resolve(res);
}

function createFakeApi(opts) {
  const o = opts || {};
  const course = o.course || 'course';
  const apiBase = o.apiBase || '/api';
  const sessionUrl = o.sessionUrl || '/api/session';
  const maxBytes = o.maxBytes || 65536;
  const docPrefix = apiBase + '/' + course + '/docs/';
  const docs = new Map();
  const pending = [];
  const session = { signedIn: true, csrf: 'csrf-0' };
  let rotations = 0;
  const api = { calls: [] };

  function doc(key) {
    if (!docs.has(key)) docs.set(key, { version: 0, body: null });
    return docs.get(key);
  }

  function route(method, path, headers, body) {
    if (path === sessionUrl) {
      if (method !== 'GET') return reply(405, { error: 'method' });
      return reply(200, { signedIn: session.signedIn, csrfToken: session.csrf });
    }
    if (path.indexOf(docPrefix) !== 0) return reply(404, { error: 'not-found' });
    const key = path.slice(docPrefix.length);
    if (!session.signedIn) return reply(401, { error: 'unauthorized' });
    if (!KEY_RE.test(key)) return reply(404, { error: 'not-found' });
    if (method === 'GET') {
      const d = doc(key);
      return reply(200, { body: d.body }, { etag: '"v' + d.version + '"' });
    }
    if (method !== 'PUT') return reply(405, { error: 'method' });
    if (headers['x-csrf-token'] !== session.csrf) return reply(403, { error: 'csrf' });
    if (body.length > maxBytes) return reply(413, { error: 'too-large' });
    const ifMatch = headers['if-match'];
    if (ifMatch === undefined) return reply(428, { error: 'precondition-required' });
    const m = IF_MATCH_RE.exec(ifMatch);
    if (!m) return reply(400, { error: 'bad-if-match' });
    const d = doc(key);
    if (Number(m[1]) !== d.version) return reply(412, { error: 'conflict', current_version: d.version });
    let parsed;
    try { parsed = JSON.parse(body); } catch { return reply(400, { error: 'bad-body' }); }
    d.body = parsed;
    d.version += 1;
    return reply(200, { version: d.version }, { etag: '"v' + d.version + '"' });
  }

  api.fetch = function fetch(url, init) {
    const req = init || {};
    const method = String(req.method || 'GET').toUpperCase();
    const headers = lowerHeaders(req.headers);
    const body = req.body === undefined ? '' : String(req.body);
    const u = new URL(String(url), 'https://fake.invalid');
    api.calls.push({ method: method, url: String(url), headers: headers, body: body });
    if (pending.length) {
      const kind = pending.shift();
      if (kind === 'network') return Promise.reject(new TypeError('fake network failure'));
      const spec = INJECT_KINDS[kind];
      return reply(spec.status, spec.body);
    }
    return route(method, u.pathname, headers, body);
  };

  api.inject = function inject(kind, n) {
    if (!Object.prototype.hasOwnProperty.call(INJECT_KINDS, kind)) throw new Error('unknown inject kind: ' + kind);
    for (let i = 0; i < (n || 1); i++) pending.push(kind);
  };

  api.setSession = function setSession(signedIn) {
    session.signedIn = !!signedIn;
    rotations += 1;
    session.csrf = 'csrf-' + rotations;
  };

  return api;
}

module.exports = { createFakeApi };
