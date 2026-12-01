#!/usr/bin/env bash
# Offline check of the relative links and anchors in README.md and docs/.
# Usage: scripts/check-links.sh [--print-version]
#   --print-version  print the pinned lychee version and exit (CI installs exactly that version).
# Runs lychee --offline --include-fragments when lychee is on PATH. Otherwise a node fallback
# checks the same links: target file exists, and a #fragment matches a heading of the target .md file.
# Exit: 0 every link resolves, 1 a link or anchor is broken.
set -euo pipefail

LYCHEE_VERSION="0.22.0"

FW_ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"

if [ "${1:-}" = "--print-version" ]; then
    echo "$LYCHEE_VERSION"
    exit 0
fi

cd "$FW_ROOT"

if command -v lychee >/dev/null 2>&1; then
    exec lychee --offline --include-fragments README.md docs/
fi

echo "check-links: lychee not on PATH, node fallback (pinned lychee $LYCHEE_VERSION)" >&2
FW_ROOT="$FW_ROOT" node - <<'JS'
'use strict';
const fs = require('node:fs');
const path = require('node:path');

const root = process.env.FW_ROOT;

// Markdown files to check: README.md plus every .md under docs/.
const files = ['README.md'];
(function walk(dir) {
  if (!fs.existsSync(dir)) return;
  for (const e of fs.readdirSync(dir, { withFileTypes: true })) {
    const p = path.join(dir, e.name);
    if (e.isDirectory()) walk(p);
    else if (e.name.endsWith('.md')) files.push(path.relative(root, p));
  }
})(path.join(root, 'docs'));

// Lines of a markdown file outside fenced code blocks, with their 1-based line numbers.
function proseLines(text) {
  const out = [];
  let fenced = false;
  text.split('\n').forEach((line, i) => {
    if (/^\s*(```|~~~)/.test(line)) fenced = !fenced;
    else if (!fenced) out.push([i + 1, line]);
  });
  return out;
}

// GitHub-style heading anchor: lower case, punctuation dropped, spaces become dashes.
function slug(heading) {
  return heading.trim().toLowerCase().replace(/[^\p{L}\p{N} _-]/gu, '').replace(/ /g, '-');
}

const anchorCache = new Map();
function anchorsOf(abs) {
  if (!anchorCache.has(abs)) {
    const set = new Set();
    for (const [, line] of proseLines(fs.readFileSync(abs, 'utf8'))) {
      const m = line.match(/^#{1,6}\s+(.*)$/);
      if (m) set.add(slug(m[1]));
    }
    anchorCache.set(abs, set);
  }
  return anchorCache.get(abs);
}

const LINK = /\[[^\]]*\]\(([^)\s]+)(?:\s+"[^"]*")?\)/g;
const SCHEME = /^[a-z][a-z0-9+.-]*:/i;
let broken = 0;

for (const rel of files) {
  const abs = path.join(root, rel);
  for (const [lineNo, line] of proseLines(fs.readFileSync(abs, 'utf8'))) {
    for (const m of line.matchAll(LINK)) {
      const link = m[1];
      if (SCHEME.test(link)) continue;
      const hash = link.indexOf('#');
      const filePart = hash < 0 ? link : link.slice(0, hash);
      const frag = hash < 0 ? '' : link.slice(hash + 1);
      const target = filePart === '' ? abs : path.resolve(path.dirname(abs), filePart);
      let problem = '';
      if (!fs.existsSync(target)) problem = 'missing file';
      else if (frag !== '' && target.endsWith('.md') && !anchorsOf(target).has(frag)) problem = 'missing anchor';
      if (problem) {
        broken += 1;
        console.log(`${rel}:${lineNo}: ${problem}: ${link}`);
      }
    }
  }
}

if (broken > 0) {
  console.log(`check-links: ${broken} broken link(s)`);
  process.exitCode = 1;
} else {
  console.log(`check-links: ${files.length} file(s) ok`);
}
JS
