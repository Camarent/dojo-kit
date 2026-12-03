'use strict';
const test = require('node:test');
const assert = require('node:assert');
const { loadBundle, bundleScripts } = require('./load-bundle.js');

// Vendor, ext and ui scripts only; the rest of the bundle needs a DOM.
const APP_FILES = bundleScripts().filter((f) => f.startsWith('ui/') || f.startsWith('ext') || f.startsWith('vendor/'));

function ext() {
  const warns = [];
  const sb = { console: { warn(...a) { warns.push(a); }, log() {} } };
  loadBundle(sb, { only: APP_FILES.filter((f) => f.startsWith('ext')) });
  return { E: sb.DojoExt, warns };
}

function account(name) {
  return { name, getUser() { return null; }, signOut() {} };
}

test('getAccount returns null before any registerAccount', () => {
  const { E } = ext();
  assert.strictEqual(E.getAccount(), null);
});

test('registerAccount stores the account and getAccount returns it', () => {
  const { E } = ext();
  const a = account('a');
  E.registerAccount(a);
  assert.strictEqual(E.getAccount(), a);
});

test('a second registerAccount replaces the account and warns', () => {
  const { E, warns } = ext();
  const a = account('a');
  const b = account('b');
  E.registerAccount(a);
  assert.strictEqual(warns.length, 0);
  E.registerAccount(b);
  assert.strictEqual(E.getAccount(), b);
  assert.strictEqual(warns.length, 1);
});

test('registerAccount rejects a value without getUser and signOut functions', () => {
  const { E } = ext();
  assert.throws(() => E.registerAccount(null), /DojoExt\.registerAccount:/);
  assert.throws(() => E.registerAccount({}), /DojoExt\.registerAccount:/);
  assert.throws(() => E.registerAccount({ getUser() { return null; } }), /DojoExt\.registerAccount:/);
  assert.throws(() => E.registerAccount({ getUser: 1, signOut() {} }), /DojoExt\.registerAccount:/);
  assert.strictEqual(E.getAccount(), null);
});
