// scripts/check-links.sh fallback path (node, used when lychee is not on PATH): a link to a missing
// file fails, an existing file and an existing anchor pass. Each test builds a temp repo, copies the
// script in, and runs it with a PATH that has node and bash only, so lychee is never found.
const { test } = require('node:test');
const assert = require('node:assert');
const fs = require('node:fs');
const os = require('node:os');
const path = require('node:path');
const { spawnSync } = require('node:child_process');

const REPO = path.join(__dirname, '..');
const SCRIPT = fs.readFileSync(path.join(REPO, 'scripts', 'check-links.sh'));

// runCheckLinks(files): writes files (rel path -> text) into a temp repo and runs the script there.
function runCheckLinks(files) {
  const root = fs.mkdtempSync(path.join(os.tmpdir(), 'check-links-'));
  try {
    const bin = path.join(root, 'bin');
    fs.mkdirSync(bin);
    fs.symlinkSync(process.execPath, path.join(bin, 'node'));
    fs.mkdirSync(path.join(root, 'scripts'));
    fs.writeFileSync(path.join(root, 'scripts', 'check-links.sh'), SCRIPT);
    for (const [rel, text] of Object.entries(files)) {
      fs.mkdirSync(path.dirname(path.join(root, rel)), { recursive: true });
      fs.writeFileSync(path.join(root, rel), text);
    }
    const res = spawnSync('/bin/bash', [path.join(root, 'scripts', 'check-links.sh')], {
      cwd: root,
      env: { PATH: `${bin}:/usr/bin:/bin` },
      encoding: 'utf8',
    });
    return { status: res.status, out: res.stdout + res.stderr };
  } finally {
    fs.rmSync(root, { recursive: true, force: true });
  }
}

test('a link to an existing file and an existing anchor passes', () => {
  const r = runCheckLinks({
    'README.md': '# Top\n\nSee [guide](docs/guide.md) and [its part](docs/guide.md#setup-steps).\n',
    'docs/guide.md': '# Guide\n\n## Setup steps\n\nText.\n',
  });
  assert.strictEqual(r.status, 0, r.out);
  assert.match(r.out, /2 file\(s\) ok/);
});

test('a link to a missing file fails and names the link', () => {
  const r = runCheckLinks({
    'README.md': '# Top\n\nSee [gone](docs/missing.md).\n',
    'docs/guide.md': '# Guide\n',
  });
  assert.strictEqual(r.status, 1, r.out);
  assert.match(r.out, /README\.md:3: missing file: docs\/missing\.md/);
});

test('a missing anchor in an existing file fails', () => {
  const r = runCheckLinks({
    'README.md': '# Top\n',
    'docs/guide.md': '# Guide\n\nSee [x](#nowhere) and [y](guide.md#absent).\n',
  });
  assert.strictEqual(r.status, 1, r.out);
  assert.match(r.out, /docs\/guide\.md:3: missing anchor: #nowhere/);
  assert.match(r.out, /missing anchor: guide\.md#absent/);
});

test('links inside fenced code blocks and external URLs are not checked', () => {
  const r = runCheckLinks({
    'README.md': '# Top\n\n```\n[fake](nope.md)\n```\n\n[web](https://example.com/x.md)\n',
  });
  assert.strictEqual(r.status, 0, r.out);
});
