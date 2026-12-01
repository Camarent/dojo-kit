// scripts/check-rustdoc.sh (rustdoc broken-link gate): a temp crate with a broken intra-doc link
// fails, a crate whose links all resolve passes. Each test copies the script into a temp crate,
// runs it there, and removes the temp dir (target dir included) when it ends.
const { test } = require('node:test');
const assert = require('node:assert');
const fs = require('node:fs');
const os = require('node:os');
const path = require('node:path');
const { spawnSync } = require('node:child_process');

const REPO = path.join(__dirname, '..');
const SCRIPT = fs.readFileSync(path.join(REPO, 'scripts', 'check-rustdoc.sh'));
const TIMEOUT_MS = 180000;

// runCheckRustdoc(libRs): writes a temp crate whose src/lib.rs is libRs, runs the script there.
function runCheckRustdoc(libRs) {
  const root = fs.mkdtempSync(path.join(os.tmpdir(), 'check-rustdoc-'));
  try {
    fs.mkdirSync(path.join(root, 'scripts'));
    fs.writeFileSync(path.join(root, 'scripts', 'check-rustdoc.sh'), SCRIPT);
    fs.mkdirSync(path.join(root, 'src'));
    fs.writeFileSync(
      path.join(root, 'Cargo.toml'),
      '[package]\nname = "rustdoc_probe"\nversion = "0.1.0"\nedition = "2021"\n\n[lib]\npath = "src/lib.rs"\n',
    );
    fs.writeFileSync(path.join(root, 'src', 'lib.rs'), libRs);
    const res = spawnSync('bash', [path.join(root, 'scripts', 'check-rustdoc.sh')], {
      cwd: root,
      env: { ...process.env, CARGO_TERM_COLOR: 'never' },
      encoding: 'utf8',
    });
    return { status: res.status, out: res.stdout + res.stderr };
  } finally {
    fs.rmSync(root, { recursive: true, force: true });
  }
}

test('a broken intra-doc link fails the script and names the link', { timeout: TIMEOUT_MS }, () => {
  const r = runCheckRustdoc('//! See [`missing_item`] for details.\n\npub fn present() {}\n');
  assert.notStrictEqual(r.status, 0, r.out);
  assert.match(r.out, /missing_item/);
});

test('a valid intra-doc link passes the script', { timeout: TIMEOUT_MS }, () => {
  const r = runCheckRustdoc('//! See [`present`] for details.\n\npub fn present() {}\n');
  assert.strictEqual(r.status, 0, r.out);
});
