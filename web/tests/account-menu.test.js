'use strict';
const test = require('node:test');
const assert = require('node:assert');
const fs = require('node:fs');
const path = require('node:path');
const H = require('./app-harness.js');

const web = path.join(__dirname, '..');
const read = (p) => fs.readFileSync(path.join(web, p), 'utf8');
const flush = () => new Promise((resolve) => setImmediate(resolve));
const key = (k) => k;

// Synthetic fake account; getUser and signOut are the only seam the menu uses.
function fakeAccount(over) {
  return Object.assign({
    getUser: async () => ({ displayName: 'Ada Lovelace', email: 'ada@example.test' }),
    signOut: async () => {},
  }, over || {});
}

// Fake document: records listeners so the test can fire them and check they are removed.
function fakeDoc() {
  const listeners = {};
  return {
    listeners,
    addEventListener(type, fn) { (listeners[type] = listeners[type] || []).push(fn); },
    removeEventListener(type, fn) { listeners[type] = (listeners[type] || []).filter((f) => f !== fn); },
    fire(type, ev) { (listeners[type] || []).slice().forEach((fn) => fn(ev)); },
  };
}

// Lifecycle driver: setState merges state synchronously; render output is expanded for H.find.
function mountMenu(sb, props) {
  const AccountMenu = sb.DojoAccountMenu.AccountMenu;
  const inst = new AccountMenu(Object.assign({ t: key }, props));
  inst.setState = function (update) {
    const patch = typeof update === 'function' ? update(this.state, this.props) : update;
    this.state = Object.assign({}, this.state, patch);
  };
  inst.view = () => H.expand(inst.render(inst.props, inst.state));
  return inst;
}

async function mountLoaded(props) {
  const sb = H.loadApp();
  const doc = fakeDoc();
  const inst = mountMenu(sb, Object.assign({ doc, account: fakeAccount() }, props));
  inst.componentDidMount();
  await flush();
  return { sb, doc, inst };
}

function findRole(tree, role) {
  let found = null;
  H.walk(tree, (n) => { if (!found && n.props.role === role) found = n; });
  return found;
}

test('renders nothing without a registered account and never calls getUser', async () => {
  const sb = H.loadApp();
  const inst = mountMenu(sb, { doc: fakeDoc(), account: undefined });
  inst.componentDidMount();
  await flush();
  assert.strictEqual(inst.render(inst.props, inst.state), null);
});

test('renders nothing when getUser resolves null', async () => {
  const { inst } = await mountLoaded({ account: fakeAccount({ getUser: async () => null }) });
  assert.strictEqual(inst.render(inst.props, inst.state), null);
});

test('renders nothing when getUser rejects, without throwing', async () => {
  const { inst } = await mountLoaded({ account: fakeAccount({ getUser: async () => { throw new Error('offline'); } }) });
  assert.strictEqual(inst.render(inst.props, inst.state), null);
});

test('renders nothing before getUser has resolved', () => {
  const sb = H.loadApp();
  const inst = mountMenu(sb, { doc: fakeDoc(), account: fakeAccount() });
  assert.strictEqual(inst.render(inst.props, inst.state), null);
});

test('round button shows the first letter of the display name', async () => {
  const { inst } = await mountLoaded({});
  const btn = H.find(inst.view(), 'account-menu-button');
  assert.strictEqual(H.text(btn), 'A');
  assert.strictEqual(btn.props['aria-haspopup'], 'true');
  assert.strictEqual(btn.props['aria-expanded'], 'false');
});

test('button falls back to the email initial when there is no display name', async () => {
  const { inst } = await mountLoaded({ account: fakeAccount({ getUser: async () => ({ email: 'grace@example.test' }) }) });
  assert.strictEqual(H.text(H.find(inst.view(), 'account-menu-button')), 'G');
});

test('clicking the button opens the dropdown with name, email and Sign out', async () => {
  const { inst } = await mountLoaded({});
  H.find(inst.view(), 'account-menu-button').props.onClick();
  const view = inst.view();
  assert.strictEqual(H.find(view, 'account-menu-button').props['aria-expanded'], 'true');
  assert.strictEqual(H.text(H.find(view, 'account-menu-name')), 'Ada Lovelace');
  assert.strictEqual(H.text(H.find(view, 'account-menu-email')), 'ada@example.test');
  assert.strictEqual(H.text(H.find(view, 'account-menu-signout')), 'account.signOut');
});

test('Escape closes the dropdown and returns focus to the button', async () => {
  const { doc, inst } = await mountLoaded({});
  let focused = 0;
  inst.buttonEl = { focus() { focused += 1; } };
  H.find(inst.view(), 'account-menu-button').props.onClick();
  doc.fire('keydown', { key: 'Escape' });
  assert.strictEqual(H.find(inst.view(), 'account-menu-dropdown'), null);
  assert.strictEqual(focused, 1);
});

test('a click outside the menu closes it, a click inside keeps it open', async () => {
  const { doc, inst } = await mountLoaded({});
  const inside = {};
  inst.rootEl = { contains: (node) => node === inside };
  H.find(inst.view(), 'account-menu-button').props.onClick();
  doc.fire('mousedown', { target: inside });
  assert.ok(H.find(inst.view(), 'account-menu-dropdown'), 'inside click keeps it open');
  doc.fire('mousedown', { target: {} });
  assert.strictEqual(H.find(inst.view(), 'account-menu-dropdown'), null);
});

test('a failed signOut shows the alert and does not throw', async () => {
  const { doc, inst } = await mountLoaded({ account: fakeAccount({ signOut: async () => { throw new Error('network'); } }) });
  H.find(inst.view(), 'account-menu-button').props.onClick();
  H.find(inst.view(), 'account-menu-signout').props.onClick();
  await flush();
  const alert = findRole(inst.view(), 'alert');
  assert.ok(alert, 'role=alert shown');
  assert.strictEqual(H.text(alert), 'account.signOutFailed');
  assert.ok(H.find(inst.view(), 'account-menu-dropdown'), 'menu stays open to retry');
  assert.ok(doc.listeners.keydown.length > 0);
});

test('a successful signOut closes the menu and clears the user', async () => {
  const signedOut = [];
  const { inst } = await mountLoaded({ account: fakeAccount({ signOut: async () => { signedOut.push(true); } }) });
  H.find(inst.view(), 'account-menu-button').props.onClick();
  H.find(inst.view(), 'account-menu-signout').props.onClick();
  await flush();
  assert.deepStrictEqual(signedOut, [true]);
  assert.strictEqual(inst.render(inst.props, inst.state), null);
});

test('unmount removes the document listeners it added', async () => {
  const { doc, inst } = await mountLoaded({});
  inst.componentWillUnmount();
  assert.deepStrictEqual(doc.listeners.mousedown, []);
  assert.deepStrictEqual(doc.listeners.keydown, []);
});

test('the account.* keys exist in every dictionary', () => {
  ['en', 'ru', 'fr', 'ja'].forEach((lang) => {
    const dict = JSON.parse(read('i18n/' + lang + '.json'));
    ['account.menu', 'account.signOut', 'account.signOutFailed'].forEach((k) => assert.ok(dict[k], lang + ' ' + k));
  });
});

test('the 44px button and viewport-bounded dropdown are in app.css', () => {
  const css = read('styles/app.css');
  assert.match(css, /\.account-menu-button \{[^}]*width: 44px/);
  assert.match(css, /\.account-menu-button \{[^}]*height: 44px/);
  assert.match(css, /\.account-menu-dropdown \{[^}]*max-width: calc\(100vw - 2 \* var\(--space-3\)\)/);
});

test('bundle lists ui/account-menu.js before ui/app.js', () => {
  const scripts = JSON.parse(read('bundle.json')).scripts;
  const menu = scripts.indexOf('ui/account-menu.js');
  assert.ok(menu >= 0, 'account-menu.js in bundle');
  assert.ok(menu < scripts.indexOf('ui/app.js'));
});
