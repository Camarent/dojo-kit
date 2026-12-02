/*
 * storage/http.js — HTTP progress storage provider for a host HTTP API.
 * DojoHttpStorage.create({apiBase, sessionUrl, fetch?, currentPath?}) -> {name, openRef, loginUrl}.
 * Bundled, not self-registering: the host calls create and passes the provider on.
 * Writes always send If-Match with the version the writer read (never a bare PUT).
 */
(function (root) {
  'use strict';

  var parts = root.DojoStorageParts || require('./parts.js');

  /** Session refetches allowed for one write after a 403 (stale CSRF token). */
  var CSRF_REFETCHES = 1;
  /** Per-request timeout: AbortSignal.timeout, so the provider starts no timer of its own. */
  var REQUEST_TIMEOUT_MS = 15000;
  /** Longest doc key the server accepts (host API DOC_KEY_PATTERN); part keys count too. */
  var KEY_MAX_LENGTH = 128;
  var LOGIN_PATH = '/auth/login';
  var RETURN_PARAM = 'return_to';
  /** Statuses that map to {code:'unavailable', detail}: the server rejected the request as malformed. `detail` is server text: show it as text only, never as HTML. */
  var DETAIL_STATUSES = [400, 404, 413, 428];

  function unavailable(detail) {
    return detail === undefined ? { code: 'unavailable' } : { code: 'unavailable', detail: detail };
  }

  function copy(v) { return JSON.parse(JSON.stringify(v)); }

  /** Parsed JSON body, or null when the body is empty or not JSON. */
  function readJson(res) {
    return Promise.resolve().then(function () { return res.json(); }).catch(function () { return null; });
  }

  /** Version from an ETag shaped "v<N>" (quoted, as If-Match needs). */
  function versionOf(tag) {
    var m = /^"v(\d+)"$/.exec(tag || '');
    if (!m) throw unavailable('bad-etag');
    return Number(m[1]);
  }

  function create(opts) {
    var o = opts || {};
    var csrf = null;

    function loginUrl() {
      var here = o.currentPath ? o.currentPath() : (globalThis.location ? globalThis.location.pathname : '');
      return LOGIN_PATH + '?' + RETURN_PARAM + '=' + encodeURIComponent(here);
    }

    /** Sends one request; a rejected fetch (network failure) maps to unavailable. */
    function request(url, init) {
      var req = Object.assign({ credentials: 'same-origin' }, init);
      if (typeof AbortSignal !== 'undefined' && AbortSignal.timeout) req.signal = AbortSignal.timeout(REQUEST_TIMEOUT_MS);
      return Promise.resolve().then(function () { return (o.fetch || globalThis.fetch)(url, req); }).then(
        function (res) { return readJson(res).then(function (body) { return { res: res, body: body }; }); },
        function () { throw unavailable(); });
    }

    /** Maps a non-2xx response to the provider error shape. */
    function httpError(r) {
      var s = r.res.status;
      if (s === 412) return { kind: 'refused', code: 'conflict' };
      if (s === 401) return { kind: 'absent', step: 'signed-out', loginUrl: loginUrl() };
      if (DETAIL_STATUSES.indexOf(s) !== -1) return unavailable(r.body && typeof r.body.error === 'string' ? r.body.error : undefined);
      return unavailable();
    }

    function session() {
      return request(o.sessionUrl, { method: 'GET' }).then(function (r) {
        if (!r.res.ok) throw httpError(r);
        /* learn-platform answers 200 {user, csrf_token} when signed in and 401 otherwise; the fake API uses
           {signedIn, csrfToken}. Accept both spellings. */
        var b = r.body;
        var tok = b ? (typeof b.csrf_token === 'string' ? b.csrf_token : b.csrfToken) : undefined;
        if (!b || (b.signedIn === false) || (b.signedIn !== true && !b.user)) throw { kind: 'absent', step: 'signed-out', loginUrl: loginUrl() };
        if (typeof tok !== 'string') throw unavailable();
        csrf = tok;
        return csrf;
      });
    }

    /** CSRF token, fetched before the first write and cached until a 403. */
    function token() { return csrf !== null ? Promise.resolve(csrf) : session(); }

    function docUrl(courseId, key) {
      return o.apiBase + '/' + encodeURIComponent(courseId) + '/docs/' + encodeURIComponent(key);
    }

    function snapOf(r) {
      var data = r.body ? r.body.body : null;
      return {
        exists: data !== null && data !== undefined,
        version: versionOf(r.res.headers.get('etag')),
        data: function () { return copy(data); }
      };
    }

    function getDoc(courseId, key) {
      return request(docUrl(courseId, key), { method: 'GET' }).then(function (r) {
        if (!r.res.ok) throw httpError(r);
        return snapOf(r);
      });
    }

    /** PUT with If-Match "v<expected>" (v0 creates). A 403 refetches the session once and retries that write. */
    function putDoc(courseId, key, body, expected) {
      if (!Number.isInteger(expected) || expected < 0) return Promise.reject({ code: 'invalid_argument' });
      var url = docUrl(courseId, key);
      var text = JSON.stringify(body);
      function attempt(refetchesLeft) {
        return token().then(function (tok) {
          return request(url, {
            method: 'PUT',
            headers: { 'Content-Type': 'application/json', 'If-Match': '"v' + expected + '"', 'X-CSRF-Token': tok },
            body: text
          }).then(function (r) {
            if (r.res.ok) return r.body && Number.isInteger(r.body.version) ? r.body.version : expected + 1;
            if (r.res.status === 403 && refetchesLeft > 0) { csrf = null; return attempt(refetchesLeft - 1); }
            throw httpError(r);
          });
        });
      }
      return attempt(CSRF_REFETCHES);
    }

    /* The store subscribes to every ref (the artifact database pushes changes). HTTP has no push: the
       subscription is a no-op that returns an unsubscribe function. A change made on another device is
       found on the next load, and a stale write is refused with 412 (conflict). */
    function noPush() { return function () {}; }

    function docRef(courseId, key) {
      // A key over the limit (a part key too, key.partN) is never sent: the server would answer 404.
      if (key.length > KEY_MAX_LENGTH) {
        var fail = function () { return Promise.reject(unavailable('key-too-long')); };
        return { get: fail, set: fail, onSnapshot: noPush };
      }
      // The store calls set(body) without a version, so the ref keeps the version it last read or wrote.
      // A doc never read through this ref is written as v0 (create): the server refuses with 412 if it exists.
      var known = 0;
      return {
        get: function () {
          return getDoc(courseId, key).then(function (snap) { known = snap.version; return snap; });
        },
        set: function (body, expected) {
          return putDoc(courseId, key, body, expected === undefined ? known : expected).then(function (version) {
            known = version;
          });
        },
        onSnapshot: noPush
      };
    }

    function openRef(args) {
      var courseId = args.courseId;
      var key = args.key;
      var partRefs = {};
      function partRef(k) {
        if (!partRefs[k]) partRefs[k] = docRef(courseId, parts.partPath(key, k));
        return partRefs[k];
      }
      var ref = docRef(courseId, key);
      return ref.get().then(function (snap) {
        var n = snap.exists ? parts.partCount(snap.data()) : 0;
        var reads = [];
        for (var k = 1; k <= n; k++) reads.push(partRef(k).get());
        return Promise.all(reads).then(function (partSnaps) {
          return { ref: ref, snap: snap, partRef: partRef, partSnaps: partSnaps };
        });
      });
    }

    return { name: 'http', openRef: openRef, loginUrl: loginUrl };
  }

  var api = { create: create };
  globalThis.DojoHttpStorage = api;
  if (typeof module !== 'undefined' && module.exports) module.exports = api;
})(typeof self !== 'undefined' ? self : this);
