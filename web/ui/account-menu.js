/*
 * ui/account-menu.js — AccountMenu component: a round account button with a dropdown (name, email, Sign out).
 * Props: account (a DojoExt account: getUser, signOut), t, doc (optional, defaults to the global document).
 * Renders null without an account, when getUser() is null or rejects, or before it resolves.
 * Exposed as root.DojoAccountMenu, or module.exports under node.
 */
(function (root) {
  'use strict';

  var h = preact.h;
  var html = htm.bind(h);
  var Component = preact.Component;

  function initialOf(user) {
    var label = String(user.displayName || user.email || '').trim();
    return label ? Array.from(label)[0].toUpperCase() : '?';
  }

  function defaultDoc() {
    return typeof document !== 'undefined' ? document : null;
  }

  class AccountMenu extends Component {
    constructor(props) {
      super(props);
      this.state = { user: null, loaded: false, open: false, failed: false };
      this.alive = false;
      this.rootEl = null;
      this.buttonEl = null;
      this.onDocDown = this.onDocDown.bind(this);
      this.onKeyDown = this.onKeyDown.bind(this);
    }

    componentDidMount() {
      this.alive = true;
      var doc = this.props.doc || defaultDoc();
      this.doc = doc;
      if (doc) {
        doc.addEventListener('mousedown', this.onDocDown);
        doc.addEventListener('keydown', this.onKeyDown);
      }
      this.loadUser();
    }

    componentWillUnmount() {
      this.alive = false;
      if (this.doc) {
        this.doc.removeEventListener('mousedown', this.onDocDown);
        this.doc.removeEventListener('keydown', this.onKeyDown);
      }
    }

    loadUser() {
      var account = this.props.account;
      if (!account) return;
      new Promise(function (resolve) { resolve(account.getUser()); }).then(
        (user) => { if (this.alive) this.setState({ user: user || null, loaded: true }); },
        () => { if (this.alive) this.setState({ user: null, loaded: true }); }
      );
    }

    onDocDown(ev) {
      if (!this.state.open || !this.rootEl) return;
      if (this.rootEl.contains && this.rootEl.contains(ev.target)) return;
      this.setState({ open: false });
    }

    onKeyDown(ev) {
      if (ev.key !== 'Escape' || !this.state.open) return;
      this.setState({ open: false });
      if (this.buttonEl && this.buttonEl.focus) this.buttonEl.focus();
    }

    toggle() {
      this.setState({ open: !this.state.open, failed: false });
    }

    signOut() {
      var account = this.props.account;
      new Promise(function (resolve) { resolve(account.signOut()); }).then(
        () => { if (this.alive) this.setState({ open: false, user: null }); },
        () => { if (this.alive) this.setState({ failed: true }); }
      );
    }

    render() {
      var t = this.props.t;
      var user = this.state.user;
      if (!this.props.account || !this.state.loaded || !user) return null;
      var open = this.state.open;
      return html`<div class="account-menu" ref=${(el) => { this.rootEl = el; }}>
        <button type="button" class="account-menu-button" data-testid="account-menu-button"
          aria-label=${t('account.menu')} aria-haspopup="true" aria-expanded=${open ? 'true' : 'false'}
          ref=${(el) => { this.buttonEl = el; }}
          onClick=${() => this.toggle()}>${initialOf(user)}</button>
        ${open ? html`<div class="account-menu-dropdown" data-testid="account-menu-dropdown">
          <div class="account-menu-name" data-testid="account-menu-name">${user.displayName || ''}</div>
          <div class="account-menu-email" data-testid="account-menu-email">${user.email || ''}</div>
          <button type="button" class="btn small" data-testid="account-menu-signout"
            onClick=${() => this.signOut()}>${t('account.signOut')}</button>
          ${this.state.failed ? html`<p class="account-menu-error" role="alert">${t('account.signOutFailed')}</p>` : null}
        </div>` : null}
      </div>`;
    }
  }

  var api = { AccountMenu: AccountMenu };
  if (typeof module === 'object' && module.exports) module.exports = api;
  root.DojoAccountMenu = api;
})(typeof self !== 'undefined' ? self : this);
