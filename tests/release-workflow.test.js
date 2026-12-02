// Checks .github/workflows/release.yml by line checks (no YAML parser): tag trigger, least-privilege
// permissions per job, SHA-pinned actions, no secrets or network steps, the smoke build of an unpacked
// archive, and the create-or-upload publish logic.
const { test } = require('node:test');
const assert = require('node:assert');
const fs = require('node:fs');
const path = require('node:path');

const REPO = path.join(__dirname, '..');
const RELEASE_YML = fs.readFileSync(path.join(REPO, '.github', 'workflows', 'release.yml'), 'utf8');
const PAGES_YML = fs.readFileSync(path.join(REPO, '.github', 'workflows', 'pages.yml'), 'utf8');
const PACK_SH = fs.readFileSync(path.join(REPO, 'scripts', 'package-release-pack.sh'), 'utf8');
const PACKAGE_SH = fs.readFileSync(path.join(REPO, 'scripts', 'package-release.sh'), 'utf8');

// Trimmed lines of the workflow, in order.
const lines = RELEASE_YML.split('\n').map((l) => l.trim());

// Text of one job: from its `  <name>:` header to the next job header (or end of file).
function jobText(name) {
  const start = RELEASE_YML.indexOf(`\n  ${name}:\n`);
  if (start < 0) return null;
  const rest = RELEASE_YML.slice(start + 1);
  const next = rest.slice(1).search(/\n {2}[a-z-]+:\n/);
  return next < 0 ? rest : rest.slice(0, next + 1);
}

const BUILD = jobText('build');
const PUBLISH = jobText('publish');

test('release.yml runs on version tag push only', () => {
  assert.ok(lines.includes("tags: ['v*']"));
  assert.ok(!lines.includes('branches: [master]'));
  assert.ok(!lines.includes('workflow_dispatch:'));
});

test('step names with a colon are quoted (unquoted ": " breaks YAML parsing)', () => {
  for (const l of lines.filter((x) => x.startsWith('- name: '))) {
    assert.doesNotMatch(l, /^- name: [^"'].*: /, l);
  }
});

test('top-level permissions are read-only', () => {
  assert.strictEqual(lines[lines.indexOf('permissions:') + 1], 'contents: read');
});

test('build job has read-only permissions; publish job alone gets contents: write', () => {
  assert.ok(BUILD && PUBLISH, 'build and publish jobs must exist');
  assert.match(BUILD, /permissions:\n {6}contents: read\n/);
  assert.doesNotMatch(BUILD, /contents: write/);
  assert.match(PUBLISH, /permissions:\n {6}contents: write/);
  assert.match(PUBLISH, /needs: build/);
  assert.strictEqual((RELEASE_YML.match(/contents: write/g) || []).length, 1);
});

test('every action is pinned to a 40-hex SHA with a version comment', () => {
  const uses = lines.filter((l) => l.includes('uses: '));
  assert.ok(uses.length >= 4);
  for (const u of uses) assert.match(u, /@[0-9a-f]{40} # \S+/, u);
});

test('checkout SHA matches the one pages.yml pins', () => {
  const pin = (text) => /actions\/checkout@([0-9a-f]{40})/.exec(text)[1];
  assert.strictEqual(pin(RELEASE_YML), pin(PAGES_YML));
});

test('no secrets beyond GITHUB_TOKEN and no network commands in run steps', () => {
  assert.doesNotMatch(RELEASE_YML, /secrets\./);
  assert.match(RELEASE_YML, /\$\{\{ github\.token \}\}/);
  for (const l of lines.filter((x) => x.startsWith('run:') || x.startsWith('- run:'))) {
    assert.doesNotMatch(l, /\b(curl|wget|Invoke-WebRequest)\b/, l);
  }
  assert.doesNotMatch(RELEASE_YML, /\b(curl|wget)\b/);
});

test('build packs the archive, then smoke-builds the showcase from an empty unpacked dir', () => {
  const at = (s) => lines.findIndex((l) => l.includes(s));
  const pack = at('scripts/package-release.sh "$GITHUB_REF_NAME" dist');
  const mk = at('mkdir "$smoke"');
  const unpack = at('tar -xzf "dist/dojo-${GITHUB_REF_NAME}-linux-x86_64.tar.gz" -C "$smoke"');
  const cd = at('cd "$smoke"');
  const build = at('./dojo build "$GITHUB_WORKSPACE/examples/showcase" --out "$smoke/out"');
  const check = at('if [ ! -f "$smoke/out/showcase/index.html" ]; then');
  assert.ok(pack >= 0 && mk > pack && unpack > mk && cd > unpack && build > cd && check > build);
  // wasm and web come only from the unpacked folder: no override flags.
  assert.doesNotMatch(BUILD, /--wasm|--web/);
});

test('publish waits for the release the pipeline creates, then uploads with --clobber and never creates it', () => {
  const view = PUBLISH.indexOf('gh release view "$TAG"');
  const upload = PUBLISH.indexOf('gh release upload "$TAG" dist/* --clobber');
  assert.ok(view >= 0 && upload > view);
  assert.doesNotMatch(PUBLISH, /gh release create/);
  assert.match(PUBLISH, /download-artifact@[0-9a-f]{40}/);
  assert.match(PUBLISH, /name: release\n {10}path: dist/);
});

test('rust toolchain targets come from rust-toolchain.toml, not a targets input in release.yml', () => {
  assert.doesNotMatch(RELEASE_YML, /^\s*targets:/m);
});

test('tag filter is exactly v*, the pattern the generic release step tags with', () => {
  const tagLines = lines.filter((l) => l.startsWith('tags:'));
  assert.deepStrictEqual(tagLines, ["tags: ['v*']"]);
});

test('publish uploads every file in dist/ with --clobber, and build uploads dist/ as the artifact', () => {
  assert.match(PUBLISH, /gh release upload "\$TAG" dist\/\* --clobber/);
  assert.match(BUILD, /path: dist\/\n/);
});

test('pack script names the archive dojo-<tag>-linux-x86_64.tar.gz with a .sha256 beside it in the out dir', () => {
  assert.match(PACK_SH, /NAME="dojo-\$\{TAG\}-linux-x86_64\.tar\.gz"/);
  assert.match(PACK_SH, /gzip -n > "\$OUT\/\$NAME"/);
  assert.match(PACK_SH, /sha256sum "\$NAME" > "\$NAME\.sha256"/);
});

test('package-release.sh hands the out dir from the build step to the pack script', () => {
  assert.match(PACKAGE_SH, /exec "\$REPO_ROOT\/scripts\/package-release-pack\.sh" "\$TAG" "\$OUT" \\/);
  assert.match(RELEASE_YML, /scripts\/package-release\.sh "\$GITHUB_REF_NAME" dist/);
  assert.match(RELEASE_YML, /tar -xzf "dist\/dojo-\$\{GITHUB_REF_NAME\}-linux-x86_64\.tar\.gz"/);
});

test('no version-bump script exists and no workflow names one', () => {
  const scripts = fs.readdirSync(path.join(REPO, 'scripts'));
  assert.deepStrictEqual(scripts.filter((f) => /bump/i.test(f)), []);
  const wfDir = path.join(REPO, '.github', 'workflows');
  for (const wf of fs.readdirSync(wfDir)) {
    assert.doesNotMatch(fs.readFileSync(path.join(wfDir, wf), 'utf8'), /bump/i, wf);
  }
});
