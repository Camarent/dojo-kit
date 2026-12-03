'use strict';
const test = require('node:test');
const assert = require('node:assert');
const H = require('./app-harness.js');

const flush = () => new Promise((resolve) => setImmediate(resolve));

// Synthetic account; getUser and signOut are the only seam the menu uses.
function fakeAccount(getUser) {
  return {
    getUser: getUser || (async () => ({ displayName: 'Ada Lovelace', email: 'ada@example.test' })),
    signOut: async () => {},
  };
}

// Fake document: the menu only needs listener methods on mount.
function fakeDoc() {
  return { addEventListener() {}, removeEventListener() {} };
}

async function mountApp(account) {
  return H.mount({
    items: [],
    setup: (sb) => {
      sb.DojoExt = sb.DojoExt || {};
      if (account) sb.DojoExt.registerAccount(account);
    },
  });
}

// The AccountMenu vnode the App tree carries, or null.
function menuNode(m) {
  const Menu = m.sb.DojoAccountMenu.AccountMenu;
  let found = null;
  H.walk(m.tree(), (n) => { if (!found && n.type === Menu) found = n; });
  return found;
}

// Mount the menu component the way the App tree hands it over, then let getUser settle.
async function viewMenu(m) {
  const node = menuNode(m);
  const Menu = m.sb.DojoAccountMenu.AccountMenu;
  const inst = new Menu(Object.assign({}, node.props, { doc: fakeDoc() }));
  inst.setState = function (update) {
    const patch = typeof update === 'function' ? update(this.state, this.props) : update;
    this.state = Object.assign({}, this.state, patch);
  };
  inst.componentDidMount();
  await flush();
  return H.expand(inst.render(inst.props, inst.state));
}

test('App renders no AccountMenu when DojoExt has no account', async () => {
  const m = await mountApp(null);
  assert.strictEqual(menuNode(m), null);
});

test('App renders AccountMenu with the registered account and the translator', async () => {
  const account = fakeAccount();
  const m = await mountApp(account);
  const node = menuNode(m);
  assert.ok(node, 'AccountMenu rendered');
  assert.strictEqual(node.props.account, account);
  assert.strictEqual(node.props.t, m.t);
});

test('mounted menu shows the button with the user initial', async () => {
  const m = await mountApp(fakeAccount());
  const tree = await viewMenu(m);
  const button = H.find(tree, 'account-menu-button');
  assert.ok(button, 'button rendered');
  assert.strictEqual(H.text(button), 'A');
});

test('mounted menu renders nothing when getUser resolves null', async () => {
  const m = await mountApp(fakeAccount(async () => null));
  assert.strictEqual(await viewMenu(m), null);
});

test('mounted menu renders nothing when getUser rejects', async () => {
  const m = await mountApp(fakeAccount(async () => { throw new Error('signed out'); }));
  assert.strictEqual(await viewMenu(m), null);
});
